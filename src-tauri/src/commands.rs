use crate::error::AppError;
use crate::config::AppConfig;
use crate::network::models::{SocketEntry, PinnedTarget};
use tauri::State;

pub struct AppState {
    pub config: std::sync::RwLock<AppConfig>,
}

#[tauri::command]
pub async fn get_ports(state: State<'_, AppState>) -> Result<Vec<SocketEntry>, AppError> {
    let _config = state.config.read().map_err(|_| AppError::Internal("config lock".into()))?;
    crate::network::scanner::scan_once().await
}

#[tauri::command]
pub async fn kill_process(
    pid: u32,
    expected_start_time: Option<u64>,
    force: bool,
    elevated: bool,
) -> Result<(), AppError> {
    crate::killer::ProcessKiller::new().kill(pid, expected_start_time, force, elevated).await
}

#[tauri::command]
pub async fn get_process_icon(icon_key: String) -> Result<Option<String>, AppError> {
    crate::process::icons::IconCache::new().get_icon(&icon_key).await
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<AppConfig, AppError> {
    let config = state.config.read().map_err(|_| AppError::Internal("config lock".into()))?;
    Ok(config.clone())
}

#[tauri::command]
pub async fn toggle_pin(
    state: State<'_, AppState>,
    target: PinnedTarget,
) -> Result<AppConfig, AppError> {
    let mut config = state.config.write().map_err(|_| AppError::Internal("config lock".into()))?;
    if config.pinned_targets.iter().any(|t| t == &target) {
        config.pinned_targets.retain(|t| t != &target);
    } else {
        config.pinned_targets.push(target);
    }
    config.save().map_err(|e| AppError::Io(e.to_string()))?;
    Ok(config.clone())
}

#[tauri::command]
pub async fn allowlist_exe(
    state: State<'_, AppState>,
    exe_path: String,
    trusted: bool,
) -> Result<AppConfig, AppError> {
    let mut config = state.config.write().map_err(|_| AppError::Internal("config lock".into()))?;
    if trusted {
        if !config.allowlisted_exes.contains(&exe_path) {
            config.allowlisted_exes.push(exe_path);
        }
    } else {
        config.allowlisted_exes.retain(|p| p != &exe_path);
    }
    config.save().map_err(|e| AppError::Io(e.to_string()))?;
    Ok(config.clone())
}

#[tauri::command]
pub fn open_compact_mode(_app: tauri::AppHandle) -> Result<(), AppError> {
    // Compact window creation handled by tray module
    Ok(())
}

#[tauri::command]
pub fn close_compact_mode(_app: tauri::AppHandle) -> Result<(), AppError> {
    Ok(())
}
