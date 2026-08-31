mod binaries;
mod events;
mod history;
mod oui;
mod tools;

use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(binaries::PanelProcessRegistry::default())
        .invoke_handler(tauri::generate_handler![
            greet,
            history::load_recent_targets,
            history::save_recent_targets,
            binaries::check_required_binaries,
            binaries::kill_panel_process,
            tools::ping::run_ping,
            tools::traceroute::run_traceroute,
            tools::mtr::run_mtr,
            tools::dns::run_dns,
            tools::whois::run_whois,
            tools::portscan::run_portscan,
            tools::arp::run_arp
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            // Panel-scoped cleanup happens in kill_panel_process when a panel closes;
            // this covers quitting the app outright while panels are still streaming.
            if matches!(event, tauri::RunEvent::Exit) {
                binaries::kill_all_panel_processes(
                    &app_handle.state::<binaries::PanelProcessRegistry>(),
                );
            }
        });
}
