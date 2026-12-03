use crate::network::models::SocketEntry;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Notify, RwLock};
use tokio::time::{interval, Duration};

static SCANNER: std::sync::OnceLock<Arc<ScannerState>> = std::sync::OnceLock::new();

struct ScannerState {
    notify: Notify,
    last_snapshot: RwLock<Option<Vec<SocketEntry>>>,
    running: std::sync::atomic::AtomicBool,
}

impl ScannerState {
    fn new() -> Self {
        Self {
            notify: Notify::new(),
            last_snapshot: RwLock::new(None),
            running: std::sync::atomic::AtomicBool::new(false),
        }
    }

    fn instance() -> &'static Self {
        SCANNER.get_or_init(Self::new)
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
        Self::instance()
            .last_snapshot
            .read()
            .await
            .clone()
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
        Self::instance().running.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn set_running(value: bool) {
        Self::instance()
            .running
            .store(value, std::sync::atomic::Ordering::SeqCst);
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

pub async fn start_scanner_loop() {
    if Self::is_running() {
        return;
    }
    Self::set_running(true);

    let mut interval = interval(Duration::from_millis(1500));

    loop {
        tokio::select! {
            _ = interval.tick() => {
                let snapshot = Self::scan_once().await;
                let previous = Self::get_last_snapshot().await.unwrap_or_default();
                let (added, removed, changed) = Self::diff(&previous, &snapshot);
                Self::set_last_snapshot(snapshot.clone()).await;

                // Emit events via Tauri event system would happen here
                let _ = (added, removed, changed);
            }
            _ = Self::wait_for_wakeup() => {
                // Immediate wakeup when a window opens
                let snapshot = Self::scan_once().await;
                Self::set_last_snapshot(snapshot.clone()).await;
            }
        }
    }
}
