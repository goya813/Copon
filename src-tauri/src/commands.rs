use crate::clipboard::ClipboardMonitor;
use crate::db::Database;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{command, AppHandle, Manager, State};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: i64,
    pub content: String,
    pub timestamp: String,
    pub source_app: Option<String>,
}

pub struct AppState {
    pub db: Arc<Database>,
    pub clipboard: Arc<ClipboardMonitor>,
}

#[command]
pub fn get_clipboard_history(state: State<'_, AppState>) -> Result<Vec<ClipboardEntry>, String> {
    state
        .db
        .get_recent_entries(100)
        .map_err(|e| e.to_string())
}

#[command]
pub fn search_history(state: State<'_, AppState>, query: String) -> Result<Vec<ClipboardEntry>, String> {
    state
        .db
        .search_entries(&query)
        .map_err(|e| e.to_string())
}

#[command]
pub fn paste_entry(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> Result<(), String> {
    let entry = state
        .db
        .get_entry_by_id(id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Entry not found".to_string())?;

    // Set the clipboard content
    state
        .clipboard
        .set_text(&entry.content)
        .map_err(|e| e.to_string())?;

    // Hide the window first, then simulate Cmd+V after a short delay
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }

    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(150));
        simulate_paste();
    });

    Ok(())
}

#[command]
pub fn delete_entry(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state
        .db
        .delete_entry(id)
        .map_err(|e| e.to_string())
}

#[command]
pub fn clear_history(state: State<'_, AppState>) -> Result<(), String> {
    state
        .db
        .clear_all()
        .map_err(|e| e.to_string())
}

/// Simulate Cmd+V keypress on macOS using osascript
#[cfg(target_os = "macos")]
fn simulate_paste() {
    use std::process::Command;
    let _ = Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to keystroke \"v\" using command down",
        ])
        .output();
}

#[cfg(not(target_os = "macos"))]
fn simulate_paste() {
    // No-op on non-macOS platforms
}
