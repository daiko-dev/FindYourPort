mod commands;
mod config;
mod error;
mod killer;
mod network;
mod process;
mod security;
mod tray;

pub use config::AppConfig;
pub use error::AppError;

use std::time::Duration;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .manage(commands::AppState {
            config: std::sync::RwLock::new(AppConfig::load().unwrap_or_default()),
        })
        .setup(|app| {
            let _ = tray::setup_tray(app);

            let handle = app.handle();
            tauri::async_runtime::spawn(async move {
                loop {
                    let entries = network::scanner::scan_once_free().await;
                    let _ = handle.emit_all("ports-updated", &entries);
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_ports,
            commands::kill_process,
            commands::get_process_icon,
            commands::get_config,
            commands::toggle_pin,
            commands::allowlist_exe,
            commands::open_compact_mode,
            commands::close_compact_mode,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
