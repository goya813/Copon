use arboard::Clipboard;
use std::sync::Mutex;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ClipboardError {
    #[error("Clipboard access error: {0}")]
    Access(String),
    #[error("Lock error")]
    Lock,
}

pub struct ClipboardMonitor {
    clipboard: Mutex<Clipboard>,
    last_content: Mutex<Option<String>>,
}

impl ClipboardMonitor {
    pub fn new() -> Result<Self, ClipboardError> {
        let clipboard =
            Clipboard::new().map_err(|e| ClipboardError::Access(e.to_string()))?;
        Ok(Self {
            clipboard: Mutex::new(clipboard),
            last_content: Mutex::new(None),
        })
    }

    /// Initialize the last content with the current clipboard content
    /// to avoid immediately saving whatever is already in the clipboard.
    pub fn init_last_content(&self) -> Result<(), ClipboardError> {
        let current = self.get_current_text()?;
        let mut last = self.last_content.lock().map_err(|_| ClipboardError::Lock)?;
        *last = current;
        Ok(())
    }

    pub fn get_current_text(&self) -> Result<Option<String>, ClipboardError> {
        let mut clipboard = self.clipboard.lock().map_err(|_| ClipboardError::Lock)?;
        match clipboard.get_text() {
            Ok(text) if !text.is_empty() => Ok(Some(text)),
            _ => Ok(None),
        }
    }

    /// Check if the clipboard has new content. Returns Some(text) if new, None otherwise.
    pub fn check_for_new_content(&self) -> Result<Option<String>, ClipboardError> {
        let current = self.get_current_text()?;
        let mut last = self.last_content.lock().map_err(|_| ClipboardError::Lock)?;

        match (&current, &*last) {
            (Some(curr), Some(prev)) if curr == prev => Ok(None),
            (Some(_), _) => {
                *last = current.clone();
                Ok(current)
            }
            (None, _) => Ok(None),
        }
    }

    pub fn set_text(&self, text: &str) -> Result<(), ClipboardError> {
        let mut clipboard = self.clipboard.lock().map_err(|_| ClipboardError::Lock)?;
        clipboard
            .set_text(text.to_string())
            .map_err(|e| ClipboardError::Access(e.to_string()))?;
        // Update last_content so the monitor doesn't re-detect this as new
        let mut last = self.last_content.lock().map_err(|_| ClipboardError::Lock)?;
        *last = Some(text.to_string());
        Ok(())
    }
}

/// Try to get the name of the frontmost application on macOS.
#[cfg(target_os = "macos")]
pub fn get_frontmost_app_name() -> Option<String> {
    use std::process::Command;
    let output = Command::new("osascript")
        .args(["-e", "tell application \"System Events\" to get name of first application process whose frontmost is true"])
        .output()
        .ok()?;
    if output.status.success() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if name.is_empty() {
            None
        } else {
            Some(name)
        }
    } else {
        None
    }
}

#[cfg(not(target_os = "macos"))]
pub fn get_frontmost_app_name() -> Option<String> {
    None
}
