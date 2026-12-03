pub mod models;
pub mod scanner;

#[cfg(target_os = "linux")]
pub mod proc_net_parser;
#[cfg(target_os = "linux")]
pub mod linux_net;
#[cfg(windows)]
pub mod windows_net;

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
