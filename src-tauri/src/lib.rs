use tauri::Manager;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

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

static IS_QUITTING: AtomicBool = AtomicBool::new(false);

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::init())
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {
            if let Some(window) = _app.get_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .manage(commands::AppState {
            config: std::sync::RwLock::new(AppConfig::load().unwrap_or_default()),
        })
        .setup(|app| {
            let app_handle = app.handle().clone();

            tray::setup_tray(app)?;

            app.on_window_event(|event| {
                if let tauri::WindowEvent::ExitRequested { api, .. } = event.event {
                    if !IS_QUITTING.load(Ordering::SeqCst) {
                        let _ = api.prevent_exit();
                    }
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

pub fn set_quitting(value: bool) {
    IS_QUITTING.store(value, Ordering::SeqCst);
}

pub fn is_quitting() -> bool {
    IS_QUITTING.load(Ordering::SeqCst)
}
