use std::path::{Path, PathBuf};

pub fn recent_targets_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("recent_targets.json")
}

pub fn load(path: &Path) -> Vec<String> {
    let Ok(contents) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&contents).unwrap_or_default()
}

pub fn save(path: &Path, targets: &[String]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(targets)?;
    std::fs::write(path, json)
}

#[tauri::command]
pub fn load_recent_targets(app: tauri::AppHandle) -> Vec<String> {
    use tauri::Manager;
    let Ok(dir) = app.path().app_data_dir() else {
        return Vec::new();
    };
    load(&recent_targets_path(&dir))
}

#[tauri::command]
pub fn save_recent_targets(app: tauri::AppHandle, targets: Vec<String>) -> Result<(), String> {
    use tauri::Manager;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("could not resolve app data dir: {e}"))?;
    save(&recent_targets_path(&dir), &targets).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_missing_file_returns_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = recent_targets_path(dir.path());
        assert_eq!(load(&path), Vec::<String>::new());
    }

    #[test]
    fn save_then_load_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = recent_targets_path(dir.path());
        let targets = vec!["1.1.1.1".to_string(), "example.com".to_string()];

        save(&path, &targets).unwrap();
        let loaded = load(&path);

        assert_eq!(loaded, targets);
    }
}
