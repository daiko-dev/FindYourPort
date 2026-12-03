use crate::network::models::SocketEntry;

pub async fn scan_once() -> Vec<SocketEntry> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn scan_once_returns_empty() {
        let entries = scan_once().await;
        assert!(entries.is_empty());
    }
}
