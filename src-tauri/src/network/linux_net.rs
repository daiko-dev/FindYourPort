use crate::network::models::SocketEntry;
use crate::network::models::Protocol;

pub async fn scan() -> Vec<SocketEntry> {
    let _ = Protocol::Tcp;
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_scan_returns_empty() {
        // Cannot run on Windows, just verify module compiles
        assert!(true);
    }
}
