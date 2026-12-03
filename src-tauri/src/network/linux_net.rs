use crate::network::models::SocketEntry;
use crate::network::proc_net_parser::{parse_tcp_line, parse_udp_line, Protocol};
use std::fs;
use std::path::Path;

fn read_proc_net_file(filename: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(format!("/proc/net/{}", filename))
}

fn parse_proc_net(content: &str, protocol: Protocol, is_tcp: bool) -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    for line in content.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.is_empty() {
            continue;
        }
        if is_tcp {
            if let Some(entry) = parse_tcp_line(&fields, protocol) {
                entries.push(entry);
            }
        } else {
            if let Some(entry) = parse_udp_line(&fields, protocol) {
                entries.push(entry);
            }
        }
    }
    entries
}

pub async fn scan() -> Vec<SocketEntry> {
    let mut entries = Vec::new();

    // TCP v4
    if let Ok(content) = read_proc_net_file("tcp") {
        entries.extend(parse_proc_net(&content, Protocol::Tcp, true));
    }
    // TCP v6
    if let Ok(content) = read_proc_net_file("tcp6") {
        entries.extend(parse_proc_net(&content, Protocol::Tcp, true));
    }
    // UDP v4
    if let Ok(content) = read_proc_net_file("udp") {
        entries.extend(parse_proc_net(&content, Protocol::Udp, false));
    }
    // UDP v6
    if let Ok(content) = read_proc_net_file("udp6") {
        entries.extend(parse_proc_net(&content, Protocol::Udp, false));
    }

    // Enrich with process info from /proc/<pid>
    for entry in entries.iter_mut() {
        if let Some(pid) = entry.pid {
            if let Ok(cmdline) = fs::read_to_string(format!("/proc/{}/cmdline", pid)) {
                let context: String = cmdline
                    .split('\0')
                    .filter(|s| !s.is_empty())
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" ");
                if !context.is_empty() {
                    entry.process_name = context.split_whitespace().next().unwrap_or("unknown").to_string();
                    entry.display_context = context;
                }
                entry.exe_path = Some(format!("/proc/{}/exe", pid));
            }
            // Check inode mapping for protected processes
            if fs::read_dir(format!("/proc/{}/fd", pid)).is_err() {
                entry.is_protected_unknown = true;
            }
        }
    }

    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_proc_net_tcp_v4() {
        let content = "sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n  0: 00000000:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 12345 1\n";
        let entries = parse_proc_net(content, Protocol::Tcp, true);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].local_port, 8080);
    }

    #[test]
    fn inode_zero_means_no_pid() {
        let content = "sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n  0: 00000000:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 0 1\n";
        let entries = parse_proc_net(content, Protocol::Tcp, true);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].pid, None);
    }
}
