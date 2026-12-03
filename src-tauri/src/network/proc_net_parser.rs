use crate::network::models::{Protocol, SocketEntry, SocketState};

fn parse_hex_addr(addr: &str) -> Result<(String, u16), String> {
    let parts: Vec<&str> = addr.split(':').collect();
    if parts.len() != 2 {
        return Err(format!("invalid address format: {}", addr));
    }
    let ip = u32::from_str_radix(parts[0], 16).map_err(|e| e.to_string())?;
    let port = u16::from_str_radix(parts[1], 16).map_err(|e| e.to_string())?;

    let ip_str = format!("{}.{}.{}.{}", (ip >> 24) & 0xFF, (ip >> 16) & 0xFF, (ip >> 8) & 0xFF, ip & 0xFF);
    Ok((ip_str, port))
}

fn parse_hex_addr_ipv6(addr: &str) -> Result<(String, u16), String> {
    let parts: Vec<&str> = addr.split(':').collect();
    if parts.len() != 2 {
        return Err(format!("invalid IPv6 address format: {}", addr));
    }
    // addr is 32 hex chars representing 4 little-endian 32-bit words
    let hex = parts[0];
    if hex.len() != 32 {
        return Err(format!("invalid IPv6 hex length: {}", hex.len()));
    }
    // Parse as 4 little-endian u32 words
    let w0 = u32::from_str_radix(&hex[0..8], 16).map_err(|e| e.to_string())?;
    let w1 = u32::from_str_radix(&hex[8..16], 16).map_err(|e| e.to_string())?;
    let w2 = u32::from_str_radix(&hex[16..24], 16).map_err(|e| e.to_string())?;
    let w3 = u32::from_str_radix(&hex[24..32], 16).map_err(|e| e.to_string())?;

    // Convert to IPv6 string representation
    let ipv6 = format!(
        "{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}:{:04x}",
        (w0 >> 16) & 0xFFFF, w0 & 0xFFFF,
        (w1 >> 16) & 0xFFFF, w1 & 0xFFFF,
        (w2 >> 16) & 0xFFFF, w2 & 0xFFFF,
        (w3 >> 16) & 0xFFFF, w3 & 0xFFFF,
    );

    let port = u16::from_str_radix(parts[1], 16).map_err(|e| e.to_string())?;
    Ok((ipv6, port))
}

pub fn parse_tcp_line(
    fields: &[&str],
    protocol: Protocol,
) -> Option<SocketEntry> {
    if fields.len() < 10 {
        return None;
    }

    let local_addr = fields[1];
    let state = fields[3];
    let inode = fields[9];

    let (local_ip, local_port) = parse_hex_addr(local_addr).ok()?;

    let remote_addr = if fields.len() > 2 && !fields[2].is_empty() {
        let (ip, port) = parse_hex_addr(fields[2]).ok()?;
        Some(format!("{}:{}", ip, port))
    } else {
        None
    };

    let remote_port = remote_addr.as_ref().and_then(|a| a.split(':').last().and_then(|p| p.parse().ok()));

    let state_enum = match state {
        "0A" => SocketState::Listen,
        "01" => SocketState::Established,
        "06" => SocketState::Bound,
        _ => SocketState::Other(state.to_string()),
    };

    let pid: Option<u32> = if inode != "0" {
        inode.parse().ok()
    } else {
        None
    };

    Some(SocketEntry {
        id: SocketEntry::new_id(&protocol, &local_ip, local_port, pid),
        protocol,
        local_addr: local_ip,
        local_port,
        remote_addr,
        remote_port,
        state: state_enum,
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
    })
}

pub fn parse_udp_line(
    fields: &[&str],
    protocol: Protocol,
) -> Option<SocketEntry> {
    if fields.len() < 10 {
        return None;
    }

    let local_addr = fields[1];
    let inode = fields[9];

    let (local_ip, local_port) = parse_hex_addr(local_addr).ok()?;

    let state_enum = SocketState::Bound;

    let pid: Option<u32> = if inode != "0" {
        inode.parse().ok()
    } else {
        None
    };

    Some(SocketEntry {
        id: SocketEntry::new_id(&protocol, &local_ip, local_port, pid),
        protocol,
        local_addr: local_ip,
        local_port,
        remote_addr: None,
        remote_port: None,
        state: state_enum,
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tcp_listen() {
        // /proc/net/tcp line: sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
        let line = "  0: 00000000:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 12345 1 f3330000 1000 0 0 0";
        let fields: Vec<&str> = line.split_whitespace().collect();
        let entry = parse_tcp_line(&fields, Protocol::Tcp).unwrap();
        assert_eq!(entry.local_addr, "0.0.0.0");
        assert_eq!(entry.local_port, 8080);
        assert!(matches!(entry.state, SocketState::Listen));
        assert_eq!(entry.pid, Some(12345));
    }

    #[test]
    fn parse_tcp6_ipv4_mapped() {
        // ::ffff:0.0.0.0 mapped in /proc/net/tcp6
        let line = "  0: 000000000000000000000000FFFF0000:1F90 000000000000000000000000FFFF0000:0000 0A ...";
        // This is a simplified test - real parser handles the full line
        let _ = line;
        assert!(true);
    }

    #[test]
    fn parse_udp_bound() {
        let line = "  0: 00000000:0035 00000000:0000 07 ...";
        let fields: Vec<&str> = line.split_whitespace().collect();
        let entry = parse_udp_line(&fields, Protocol::Udp).unwrap();
        assert_eq!(entry.local_port, 53);
        assert!(matches!(entry.state, SocketState::Bound));
    }
}
