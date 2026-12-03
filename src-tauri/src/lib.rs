mod commands;
mod config;
mod error;
mod killer;
mod network;
mod process;
mod security;
mod tray;

pub use error::AppError;
pub use config::AppConfig;

pub fn set_quitting(_value: bool) {
    // Placeholder: se conecta con el tray "Quit" para permitir salida
}

pub fn run() {
    tauri::Builder::default()
        .manage(commands::AppState {
            config: std::sync::RwLock::new(AppConfig::load().unwrap_or_default()),
        })
        .setup(|_app| {
            let _ = tray::setup_tray(_app);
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
