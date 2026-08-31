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

/// Sends SIGTERM to one tool subprocess. Callers must remove the PID from the
/// registry first, so a PID is only ever signalled once.
fn terminate_pid(pid: u32) {
    #[cfg(unix)]
    {
        // SAFETY: pid comes from a child we spawned ourselves via tokio::process::Command,
        // and is removed from the map before this call so we never signal a stale/reused PID
        // we don't own.
        unsafe {
            libc::kill(pid as i32, libc::SIGTERM);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
    }
}

#[tauri::command]
pub fn kill_panel_process(
    panel_id: String,
    registry: tauri::State<'_, PanelProcessRegistry>,
) -> Result<(), String> {
    let mut map = registry.0.lock().map_err(|e| e.to_string())?;
    if let Some(pid) = map.remove(&panel_id) {
        terminate_pid(pid);
    }
    Ok(())
}

/// Drains the registry and SIGTERMs every subprocess still running. Called once
/// as the app's event loop exits, so tools that run until killed (ping has no
/// `-c`, mtr streams forever) are not orphaned when the user quits the app with
/// panels still open.
pub fn kill_all_panel_processes(registry: &PanelProcessRegistry) {
    let drained: Vec<u32> = match registry.0.lock() {
        Ok(mut map) => map.drain().map(|(_, pid)| pid).collect(),
        // A poisoned mutex still holds PIDs worth killing; recover rather than skip.
        Err(poisoned) => poisoned.into_inner().drain().map(|(_, pid)| pid).collect(),
    };
    for pid in drained {
        terminate_pid(pid);
    }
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

    #[cfg(unix)]
    #[test]
    fn kill_all_panel_processes_drains_registry_and_signals_children() {
        use std::os::unix::process::ExitStatusExt;

        let mut child = Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("should spawn sleep");

        let registry = PanelProcessRegistry::default();
        registry
            .0
            .lock()
            .unwrap()
            .insert("panel-1".to_string(), child.id());

        kill_all_panel_processes(&registry);

        assert!(registry.0.lock().unwrap().is_empty());
        let status = child.wait().expect("should reap sleep");
        assert_eq!(status.signal(), Some(libc::SIGTERM));
    }
}
