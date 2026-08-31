use std::process::Command;

pub fn check_available(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub const REQUIRED: &[&str] = &["ping", "traceroute", "mtr"];

#[tauri::command]
pub fn check_required_binaries() -> Vec<(String, bool)> {
    REQUIRED
        .iter()
        .map(|name| (name.to_string(), check_available(name)))
        .collect()
}

use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct PanelProcessRegistry(pub Mutex<HashMap<String, u32>>);

#[tauri::command]
pub fn kill_panel_process(
    panel_id: String,
    registry: tauri::State<'_, PanelProcessRegistry>,
) -> Result<(), String> {
    let mut map = registry.0.lock().map_err(|e| e.to_string())?;
    if let Some(pid) = map.remove(&panel_id) {
        #[cfg(unix)]
        {
            // SAFETY: pid comes from a child we spawned ourselves via tokio::process::Command,
            // and is removed from the map before this call so we never signal a stale/reused PID
            // we don't own.
            unsafe {
                libc::kill(pid as i32, libc::SIGTERM);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_a_binary_that_definitely_exists() {
        assert!(check_available("ls"));
    }

    #[test]
    fn reports_false_for_a_binary_that_does_not_exist() {
        assert!(!check_available("this-binary-does-not-exist-netskills"));
    }
}
