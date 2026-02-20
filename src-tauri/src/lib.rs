pub mod clipboard;
pub mod commands;
pub mod db;

use clipboard::{get_frontmost_app_name, ClipboardMonitor};
use commands::{
    clear_history, delete_entry, get_clipboard_history, paste_entry, search_history, AppState,
};
use db::Database;
use std::sync::Arc;
use tauri::{
    image::Image,
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    Manager,
};

fn get_db_path() -> String {
    let support_dir = dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("copon");
    std::fs::create_dir_all(&support_dir).expect("Failed to create data directory");
    support_dir
        .join("history.db")
        .to_string_lossy()
        .to_string()
}

fn toggle_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

fn start_clipboard_monitor(db: Arc<Database>, monitor: Arc<ClipboardMonitor>) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));

            match monitor.check_for_new_content() {
                Ok(Some(content)) => {
                    let timestamp = chrono::Utc::now().to_rfc3339();
                    let app_name = get_frontmost_app_name();
                    if let Err(e) =
                        db.insert_entry(&content, &timestamp, app_name.as_deref())
                    {
                        eprintln!("Failed to save clipboard entry: {}", e);
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    eprintln!("Clipboard monitor error: {}", e);
                }
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db_path = get_db_path();
    let db = Arc::new(Database::new(&db_path).expect("Failed to initialize database"));
    let clipboard_monitor =
        Arc::new(ClipboardMonitor::new().expect("Failed to initialize clipboard monitor"));

    // Initialize last content to avoid re-saving existing clipboard content
    let _ = clipboard_monitor.init_last_content();

    // Start the clipboard monitoring background thread
    start_clipboard_monitor(Arc::clone(&db), Arc::clone(&clipboard_monitor));

    let state = AppState {
        db,
        clipboard: clipboard_monitor,
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_clipboard_history,
            search_history,
            paste_entry,
            delete_entry,
            clear_history,
        ])
        .setup(|app| {
            // --- System tray ---
            let clear_item =
                MenuItemBuilder::with_id("clear", "履歴をクリア").build(app)?;
            let quit_item =
                MenuItemBuilder::with_id("quit", "終了").build(app)?;
            let tray_menu = MenuBuilder::new(app)
                .item(&clear_item)
                .separator()
                .item(&quit_item)
                .build()?;

            let tray_icon = Image::from_bytes(include_bytes!("../icons/32x32.png"))
                .expect("Failed to load tray icon");

            let _tray = TrayIconBuilder::new()
                .icon(tray_icon)
                .menu(&tray_menu)
                .tooltip("Copon")
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        ..
                    } = event
                    {
                        toggle_window(tray.app_handle());
                    }
                })
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "clear" => {
                        if let Some(state) = app.try_state::<AppState>() {
                            let _ = state.db.clear_all();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // --- Global shortcut: Cmd+Shift+V ---
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            let app_handle = app.handle().clone();
            app.global_shortcut().on_shortcut("CmdOrCtrl+Shift+V", move |_app, _shortcut, event| {
                if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                    toggle_window(&app_handle);
                }
            })?;

            // --- Handle window close: hide instead of exit ---
            if let Some(window) = app.get_webview_window("main") {
                let window_clone = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window_clone.hide();
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
