pub mod models;
pub mod scanner;
pub mod proc_net_parser;
pub mod linux_net;
pub mod windows_net;
pub mod linux_adapter;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_entry_id_format() {
        use crate::network::models::{SocketEntry, Protocol};
        let id = SocketEntry::new_id(&Protocol::Tcp, "0.0.0.0", 8080, Some(1234));
        assert_eq!(id, "tcp:0.0.0.0:8080:Some(1234)");
    }
}
