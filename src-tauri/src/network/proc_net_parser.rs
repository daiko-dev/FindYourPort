use crate::network::models::{Protocol, SocketEntry, SocketState};

const STATE_LISTEN: &str = "0A";
const STATE_ESTABLISHED: &str = "01";
const STATE_BOUND: &str = "06";

fn hex_to_u32(hex: &str) -> Option<u32> {
    u32::from_str_radix(hex, 16).ok()
}

fn hex_to_u16(hex: &str) -> Option<u16> {
    u16::from_str_radix(hex, 16).ok()
}

/// Parsea una dirección IPv4 en formato hex de /proc/net: "00000000:1F90"
fn parse_ipv4(addr_hex: &str) -> Option<(String, u16)> {
    let parts: Vec<&str> = addr_hex.split(':').collect();
    if parts.len() != 2 {
        return None;
    }
    let ip = hex_to_u32(parts[0])?;
    let port = hex_to_u16(parts[1])?;
    let ip_str = format!(
        "{}.{}.{}.{}",
        (ip >> 24) & 0xFF,
        (ip >> 16) & 0xFF,
        (ip >> 8) & 0xFF,
        ip & 0xFF,
    );
    Some((ip_str, port))
}

/// Parsea una dirección IPv6 en formato hex de /proc/net (4 palabras little-endian de 32 bits)
fn parse_ipv6(addr_hex: &str) -> Option<(String, u16)> {
    let parts: Vec<&str> = addr_hex.split(':').collect();
    if parts.len() != 2 {
        return None;
    }
    let hex = parts[0];
    if hex.len() != 32 {
        return None;
    }
    // /proc/net/tcp6 almacena las 4 palabras en little-endian
    let w0 = u32::from_str_radix(&hex[0..8], 16).ok()?;
    let w1 = u32::from_str_radix(&hex[8..16], 16).ok()?;
    let w2 = u32::from_str_radix(&hex[16..24], 16).ok()?;
    let w3 = u32::from_str_radix(&hex[24..32], 16).ok()?;

    // Convertir a representación IPv6 estándar (big-endian por palabra)
    let ipv6 = format!(
        "{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}",
        w0 >> 16,
        w0 & 0xFFFF,
        w1 >> 16,
        w1 & 0xFFFF,
        w2 >> 16,
        w2 & 0xFFFF,
        w3 >> 16,
        w3 & 0xFFFF,
    );
    let port = hex_to_u16(parts[1])?;
    Some((ipv6, port))
}

/// Detecta si una dirección IPv6 es un IPv4 mapeado (::ffff:x.x.x.x)
fn is_ipv4_mapped(ipv6: &str) -> Option<String> {
    if ipv6.starts_with("0000:0000:0000:0000:0000:ffff:") {
        let rest = &ipv6["0000:0000:0000:0000:0000:ffff:".len()..];
        // rest tiene forma "XXXX:XXXX" -> convertir a IPv4
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() == 2 {
            let hi = u16::from_str_radix(parts[0], 16).ok()?;
            let lo = u16::from_str_radix(parts[1], 16).ok()?;
            let ip = ((hi as u32) << 16) | (lo as u32);
            let ip_str = format!(
                "{}.{}.{}.{}",
                (ip >> 24) & 0xFF,
                (ip >> 16) & 0xFF,
                (ip >> 8) & 0xFF,
                ip & 0xFF,
            );
            return Some(ip_str);
        }
    }
    None
}

fn state_to_enum(st: &str) -> SocketState {
    match st {
        STATE_LISTEN => SocketState::Listen,
        STATE_ESTABLISHED => SocketState::Established,
        STATE_BOUND => SocketState::Bound,
        _ => SocketState::Other(st.to_string()),
    }
}

pub fn parse_proc_net_tcp(content: &str, protocol: Protocol) -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    for line in content.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 10 {
            continue;
        }
        let local_addr = fields[1];
        let remote_addr = fields[2];
        let state = fields[3];
        let inode = fields[9];

        let (local_ip, local_port) = match parse_ipv6(local_addr) {
            Some((ip, port)) => {
                // Si es IPv4 mapeado, usar IPv4
                if let Some(mapped) = is_ipv4_mapped(&ip) {
                    (mapped, port)
                } else {
                    (ip, port)
                }
            }
            None => match parse_ipv4(local_addr) {
                Some(v) => v,
                None => continue,
            },
        };

        let (remote_ip, remote_port) = if !remote_addr.is_empty() && remote_addr != "00000000:0000" {
            match parse_ipv6(remote_addr) {
                Some((ip, port)) => {
                    if let Some(mapped) = is_ipv4_mapped(&ip) {
                        (Some(mapped), Some(port))
                    } else {
                        (Some(ip), Some(port))
                    }
                }
                None => match parse_ipv4(remote_addr) {
                    Some((ip, port)) => (Some(ip), Some(port)),
                    None => (None, None),
                },
            }
        } else {
            (None, None)
        };

        let pid: Option<u32> = if inode != "0" {
            inode.parse().ok()
        } else {
            None
        };

        entries.push(SocketEntry {
            id: SocketEntry::new_id(&protocol, &local_ip, local_port, pid),
            protocol: protocol.clone(),
            local_addr: local_ip,
            local_port,
            remote_addr: remote_ip,
            remote_port,
            state: state_to_enum(state),
            pid,
            process_start_time: None,
            process_name: String::new(),
            display_context: String::new(),
            exe_path: None,
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: Default::default(),
            security_reasons: Vec::new(),
        });
    }
    entries
}

pub fn parse_proc_net_udp(content: &str, protocol: Protocol) -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    for line in content.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 10 {
            continue;
        }
        let local_addr = fields[1];
        let inode = fields[9];

        let (local_ip, local_port) = match parse_ipv6(local_addr) {
            Some((ip, port)) => {
                if let Some(mapped) = is_ipv4_mapped(&ip) {
                    (mapped, port)
                } else {
                    (ip, port)
                }
            }
            None => match parse_ipv4(local_addr) {
                Some(v) => v,
                None => continue,
            },
        };

        let pid: Option<u32> = if inode != "0" {
            inode.parse().ok()
        } else {
            None
        };

        entries.push(SocketEntry {
            id: SocketEntry::new_id(&protocol, &local_ip, local_port, pid),
            protocol: protocol.clone(),
            local_addr: local_ip,
            local_port,
            remote_addr: None,
            remote_port: None,
            state: SocketState::Bound,
            pid,
            process_start_time: None,
            process_name: String::new(),
            display_context: String::new(),
            exe_path: None,
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: Default::default(),
            security_reasons: Vec::new(),
        });
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ipv4_test() {
        let (ip, port) = parse_ipv4("00000000:1F90").unwrap();
        assert_eq!(ip, "0.0.0.0");
        assert_eq!(port, 8080);
    }

    #[test]
    fn parse_ipv4_loopback() {
        let (ip, port) = parse_ipv4("7F000001:0050").unwrap();
        assert_eq!(ip, "127.0.0.1");
        assert_eq!(port, 80);
    }

    #[test]
    fn parse_tcp_listen() {
        let content = "sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n  0: 00000000:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 12345 1\n";
        let entries = parse_proc_net_tcp(content, Protocol::Tcp);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].local_port, 8080);
        assert!(matches!(entries[0].state, SocketState::Listen));
        assert_eq!(entries[0].pid, Some(12345));
    }

    #[test]
    fn parse_tcp_established() {
        let content = "sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n  0: 00000000:1F90 7F000001:0050 01 00000000:00000000 00:00000000 00000000     0        0 12345 1\n";
        let entries = parse_proc_net_tcp(content, Protocol::Tcp);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].remote_addr, Some("127.0.0.1".to_string()));
        assert_eq!(entries[0].remote_port, Some(80));
        assert!(matches!(entries[0].state, SocketState::Established));
    }

    #[test]
    fn parse_udp_bound() {
        let content = "sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n  0: 00000000:0035 00000000:0000 07 00000000:00000000 00:00000000 00000000     0        0 12345 1\n";
        let entries = parse_proc_net_udp(content, Protocol::Udp);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].local_port, 53);
        assert!(matches!(entries[0].state, SocketState::Bound));
    }
}
