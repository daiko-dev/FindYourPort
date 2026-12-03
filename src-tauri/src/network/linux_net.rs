use crate::network::models::SocketEntry;
use crate::network::models::Protocol;
use crate::network::proc_net_parser::{parse_proc_net_tcp, parse_proc_net_udp};
use crate::network::linux_adapter::enrich_entry;
use std::fs;

fn read_proc_net_file(filename: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(format!("/proc/net/{}", filename))
}

pub async fn scan() -> Vec<SocketEntry> {
    let mut entries = Vec::new();

    if let Ok(content) = read_proc_net_file("tcp") {
        entries.extend(parse_proc_net_tcp(&content, Protocol::Tcp));
    }
    if let Ok(content) = read_proc_net_file("tcp6") {
        entries.extend(parse_proc_net_tcp(&content, Protocol::Tcp));
    }
    if let Ok(content) = read_proc_net_file("udp") {
        entries.extend(parse_proc_net_udp(&content, Protocol::Udp));
    }
    if let Ok(content) = read_proc_net_file("udp6") {
        entries.extend(parse_proc_net_udp(&content, Protocol::Udp));
    }

    // Enriquecer con información de proceso desde /proc/<pid>
    for entry in entries.iter_mut() {
        if let Some(pid) = entry.pid {
            enrich_entry(entry);
        }
    }

    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_scan_compiles() {
        // Verifica que el módulo compile en cualquier plataforma
        assert!(true);
    }
}
