use crate::network::models::SocketEntry;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tokio::sync::{Notify, RwLock};
use tokio::time::{interval, Duration};

struct ScannerState {
    notify: Notify,
    last_snapshot: RwLock<Option<Vec<SocketEntry>>>,
    running: AtomicBool,
}

impl ScannerState {
    fn new() -> Self {
        Self {
            notify: Notify::new(),
            last_snapshot: RwLock::new(None),
            running: AtomicBool::new(false),
        }
    }

    fn instance() -> &'static Self {
        static INSTANCE: OnceLock<ScannerState> = OnceLock::new();
        INSTANCE.get_or_init(Self::new)
    }

    pub async fn scan_once() -> Vec<SocketEntry> {
        #[cfg(target_os = "linux")]
        {
            crate::network::linux_net::scan().await
        }
        #[cfg(windows)]
        {
            crate::network::windows_net::scan().await
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            Vec::new()
        }
    }

    pub async fn get_last_snapshot() -> Option<Vec<SocketEntry>> {
        Self::instance().last_snapshot.read().await.clone()
    }

    pub async fn set_last_snapshot(entries: Vec<SocketEntry>) {
        *Self::instance().last_snapshot.write().await = Some(entries);
    }

    pub fn wakeup() {
        Self::instance().notify.notify_waiters();
    }

    pub async fn wait_for_wakeup() {
        Self::instance().notify.notified().await;
    }

    pub fn is_running() -> bool {
        Self::instance().running.load(Ordering::SeqCst)
    }

    pub fn set_running(value: bool) {
        Self::instance().running.store(value, Ordering::SeqCst);
    }

    pub fn diff(
        previous: &[SocketEntry],
        current: &[SocketEntry],
    ) -> (Vec<SocketEntry>, Vec<SocketEntry>, Vec<SocketEntry>) {
        let prev_map: HashMap<&str, &SocketEntry> =
            previous.iter().map(|e| (e.id.as_str(), e)).collect();
        let curr_map: HashMap<&str, &SocketEntry> =
            current.iter().map(|e| (e.id.as_str(), e)).collect();

        let added: Vec<SocketEntry> = current
            .iter()
            .filter(|e| !prev_map.contains_key(e.id.as_str()))
            .cloned()
            .collect();

        let removed: Vec<SocketEntry> = previous
            .iter()
            .filter(|e| !curr_map.contains_key(e.id.as_str()))
            .cloned()
            .collect();

        let changed: Vec<SocketEntry> = current
            .iter()
            .filter(|e| {
                prev_map
                    .get(e.id.as_str())
                    .map_or(false, |prev| prev.security_level != e.security_level
                        || prev.state != e.state
                        || prev.process_name != e.process_name)
            })
            .cloned()
            .collect();

        (added, removed, changed)
    }
}

/// Función libre del módulo para que los comandos de Tauri la llamen directamente.
pub async fn scan_once_free() -> Vec<SocketEntry> {
    ScannerState::scan_once().await
}

pub async fn start_scanner_loop() {
    if ScannerState::is_running() {
        return;
    }
    ScannerState::set_running(true);

    let mut interval = interval(Duration::from_millis(1500));

    loop {
        tokio::select! {
            _ = interval.tick() => {
                let snapshot = ScannerState::scan_once().await;
                let previous = ScannerState::get_last_snapshot().await.unwrap_or_default();
                let (added, removed, changed) = ScannerState::diff(&previous, &snapshot);
                ScannerState::set_last_snapshot(snapshot.clone()).await;

                let _ = (added, removed, changed);
            }
            _ = ScannerState::wait_for_wakeup() => {
                let snapshot = ScannerState::scan_once().await;
                ScannerState::set_last_snapshot(snapshot.clone()).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanner_diff_detects_added() {
        let prev: Vec<SocketEntry> = vec![];
        let curr: Vec<SocketEntry> = vec![crate::network::models::SocketEntry {
            id: "tcp:0.0.0.0:8080:Some(1)".to_string(),
            protocol: Default::default(),
            local_addr: "0.0.0.0".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: None,
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: Default::default(),
            security_reasons: Vec::new(),
        }];
        let (added, removed, changed) = ScannerState::diff(&prev, &curr);
        assert_eq!(added.len(), 1);
        assert_eq!(removed.len(), 0);
        assert_eq!(changed.len(), 0);
    }

    #[test]
    fn scanner_diff_detects_removed() {
        let prev: Vec<SocketEntry> = vec![crate::network::models::SocketEntry {
            id: "tcp:0.0.0.0:8080:Some(1)".to_string(),
            protocol: Default::default(),
            local_addr: "0.0.0.0".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: None,
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: Default::default(),
            security_reasons: Vec::new(),
        }];
        let curr: Vec<SocketEntry> = vec![];
        let (added, removed, changed) = ScannerState::diff(&prev, &curr);
        assert_eq!(added.len(), 0);
        assert_eq!(removed.len(), 1);
        assert_eq!(changed.len(), 0);
    }
}
