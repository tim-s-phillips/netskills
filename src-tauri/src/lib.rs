mod binaries;
mod events;
mod history;
mod oui;
mod tools;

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
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
