use crate::error::AppError;
use crate::config::AppConfig;
use crate::network::models::SocketEntry;
use crate::network::scanner;
use tauri::State;

pub struct AppState {
    pub config: std::sync::RwLock<AppConfig>,
}

#[tauri::command]
pub async fn get_ports(_state: State<'_, AppState>) -> Result<Vec<SocketEntry>, AppError> {
    Ok(scanner::scan_once_free().await)
}

#[tauri::command]
pub async fn kill_process(
    _pid: u32,
    _expected_start_time: Option<u64>,
    _force: bool,
    _elevated: bool,
) -> Result<(), AppError> {
    Ok(())
}

#[tauri::command]
pub async fn get_process_icon(_icon_key: String) -> Result<Option<String>, AppError> {
    Ok(None)
}

#[tauri::command]
pub fn get_config(_state: State<'_, AppState>) -> Result<AppConfig, AppError> {
    Ok(AppConfig::default())
}

#[tauri::command]
pub async fn toggle_pin(
    _state: State<'_, AppState>,
    _target: crate::config::PinnedTarget,
) -> Result<AppConfig, AppError> {
    Ok(AppConfig::default())
}

#[tauri::command]
pub async fn allowlist_exe(
    _state: State<'_, AppState>,
    _exe_path: String,
    _trusted: bool,
) -> Result<AppConfig, AppError> {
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
