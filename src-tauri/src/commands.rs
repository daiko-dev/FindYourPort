use crate::config::{AppConfig, PinnedTarget};
use crate::error::AppError;
use crate::killer::ProcessKiller;
use crate::network::models::SocketEntry;
use crate::network::scanner;
use crate::process::icons::IconCache;
use crate::security::heuristics::SecurityAnalyzer;
use std::sync::{OnceLock, RwLock};
use tauri::State;

pub struct AppState {
    pub config: RwLock<AppConfig>,
}

fn icons() -> &'static IconCache {
    static CACHE: OnceLock<IconCache> = OnceLock::new();
    CACHE.get_or_init(IconCache::new)
}

fn analyzer() -> &'static std::sync::Mutex<SecurityAnalyzer> {
    static A: OnceLock<std::sync::Mutex<SecurityAnalyzer>> = OnceLock::new();
    A.get_or_init(|| std::sync::Mutex::new(SecurityAnalyzer::new()))
}

#[tauri::command]
pub async fn get_ports() -> Result<Vec<SocketEntry>, AppError> {
    Ok(scanner::scan_once_free().await)
}

#[tauri::command]
pub async fn kill_process(
    pid: u32,
    expected_start_time: Option<u64>,
    force: bool,
    elevated: bool,
) -> Result<(), AppError> {
    ProcessKiller::new()
        .kill(pid, expected_start_time, force, elevated)
        .await
}

#[tauri::command]
pub async fn get_process_icon(icon_key: String) -> Result<Option<String>, AppError> {
    icons().get_icon(&icon_key).await
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<AppConfig, AppError> {
    Ok(state.config.read().unwrap().clone())
}

#[tauri::command]
pub fn toggle_pin(
    state: State<'_, AppState>,
    target: PinnedTarget,
) -> Result<AppConfig, AppError> {
    let mut config = state.config.write().unwrap();
    if let Some(pos) = config
        .pinned_targets
        .iter()
        .position(|t| t.protocol == target.protocol && t.local_port == target.local_port)
    {
        config.pinned_targets.remove(pos);
    } else {
        config.pinned_targets.push(target);
    }
    let snapshot = config.clone();
    drop(config);
    let _ = snapshot.save();
    Ok(snapshot)
}

#[tauri::command]
pub fn allowlist_exe(
    state: State<'_, AppState>,
    exe_path: String,
    trusted: bool,
) -> Result<AppConfig, AppError> {
    let mut config = state.config.write().unwrap();
    if trusted {
        if !config.allowlisted_exes.contains(&exe_path) {
            config.allowlisted_exes.push(exe_path);
        }
    } else {
        config.allowlisted_exes.retain(|p| p != &exe_path);
    }
    let snapshot = config.clone();
    drop(config);
    if let Ok(mut a) = analyzer().lock() {
        a.set_allowlist(snapshot.allowlisted_exes.clone());
    }
    let _ = snapshot.save();
    Ok(snapshot)
}

#[tauri::command]
pub fn open_compact_mode(app: tauri::AppHandle) -> Result<(), AppError> {
    crate::tray::open_compact_window(app).map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub fn close_compact_mode(app: tauri::AppHandle) -> Result<(), AppError> {
    crate::tray::close_compact_window(&app).map_err(|e| AppError::Internal(e.to_string()))
}
