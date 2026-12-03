#[cfg(windows)]
fn scan_windows_tcp() -> Vec<crate::network::models::SocketEntry> {
    Vec::new()
}

#[cfg(windows)]
fn scan_windows_udp() -> Vec<crate::network::models::SocketEntry> {
    Vec::new()
}

#[cfg(not(windows))]
fn scan_windows_tcp() -> Vec<crate::network::models::SocketEntry> {
    Vec::new()
}

#[cfg(not(windows))]
fn scan_windows_udp() -> Vec<crate::network::models::SocketEntry> {
    Vec::new()
}

pub async fn scan() -> Vec<crate::network::models::SocketEntry> {
    let mut entries = Vec::new();
    entries.extend(scan_windows_tcp());
    entries.extend(scan_windows_udp());
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_scan_returns_empty_on_non_windows() {
        let entries = scan_windows_tcp();
        assert!(entries.is_empty());
    }
}
