use crate::error::AppError;
use crate::config::AppConfig;
use crate::network::models::SocketEntry;
use tauri::State;

pub struct AppState {
    pub config: std::sync::RwLock<AppConfig>,
}

#[tauri::command]
pub fn get_ports() -> Result<Vec<SocketEntry>, AppError> {
    Ok(Vec::new())
}

#[tauri::command]
pub fn kill_process(
    _pid: u32,
    _expected_start_time: Option<u64>,
    _force: bool,
    _elevated: bool,
) -> Result<(), AppError> {
    Ok(())
}

#[tauri::command]
pub fn get_process_icon(_icon_key: String) -> Result<Option<String>, AppError> {
    Ok(None)
}

#[tauri::command]
pub fn get_config() -> Result<AppConfig, AppError> {
    Ok(AppConfig::default())
}

#[tauri::command]
pub fn toggle_pin(_target: crate::network::models::PinnedTarget) -> Result<AppConfig, AppError> {
    Ok(AppConfig::default())
}

#[tauri::command]
pub fn allowlist_exe(_exe_path: String, _trusted: bool) -> Result<AppConfig, AppError> {
    Ok(AppConfig::default())
}

#[tauri::command]
pub fn open_compact_mode() -> Result<(), AppError> {
    Ok(())
}

#[tauri::command]
pub fn close_compact_mode() -> Result<(), AppError> {
    Ok(())
}
