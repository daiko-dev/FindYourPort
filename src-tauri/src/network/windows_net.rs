use crate::network::models::{Protocol, SocketEntry, SocketState};

#[cfg(windows)]
use windows::Win32::Networking::WinSock::AF_INET;
#[cfg(windows)]
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
};

fn ipv4_from_dword(ip: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        (ip >> 24) & 0xFF,
        (ip >> 16) & 0xFF,
        (ip >> 8) & 0xFF,
        ip & 0xFF,
    )
}

#[cfg(windows)]
fn scan_windows_tcp() -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    let mut size: u32 = 0;

    unsafe {
        let _ = GetExtendedTcpTable(
            None,
            &mut size,
            false,
            AF_INET.0.into(),
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
    }

    if size == 0 {
        return entries;
    }

    let mut buffer = vec![0u8; size as usize];

    unsafe {
        let result = GetExtendedTcpTable(
            Some(buffer.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET.0.into(),
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );

        if result != 0 {
            return entries;
        }
    }

    unsafe {
        let num_entries_ptr = buffer.as_ptr() as *const u32;
        let num_entries = *num_entries_ptr;
        let row_size = 24;
        let mut offset = 4;
        for _ in 0..num_entries {
            if offset + row_size > buffer.len() {
                break;
            }
            let row = &buffer[offset..offset + row_size];
            let local_addr = u32::from_le_bytes([row[0], row[1], row[2], row[3]]);
            let local_port = u16::from_le_bytes([row[4], row[5]]);
            let remote_addr = u32::from_le_bytes([row[6], row[7], row[8], row[9]]);
            let remote_port = u16::from_le_bytes([row[10], row[11]]);
            let state = u32::from_le_bytes([row[12], row[13], row[14], row[15]]);
            let owning_pid = u32::from_le_bytes([row[16], row[17], row[18], row[19]]);

            let local_ip_str = ipv4_from_dword(local_addr);
            let remote_ip_str = if remote_addr != 0 {
                Some(ipv4_from_dword(remote_addr))
            } else {
                None
            };

            let state_enum = match state {
                2 => SocketState::Listen,
                4 => SocketState::Established,
                _ => SocketState::Other(format!("{}", state)),
            };

            entries.push(SocketEntry {
                id: SocketEntry::new_id(
                    &Protocol::Tcp,
                    &local_ip_str,
                    local_port,
                    if owning_pid != 0 { Some(owning_pid) } else { None },
                ),
                protocol: Protocol::Tcp,
                local_addr: local_ip_str,
                local_port,
                remote_addr: remote_ip_str,
                remote_port: if remote_port != 0 { Some(remote_port) } else { None },
                state: state_enum,
                pid: if owning_pid != 0 { Some(owning_pid) } else { None },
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
            offset += row_size;
        }
    }

    entries
}

#[cfg(windows)]
fn scan_windows_udp() -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    let mut size: u32 = 0;

    unsafe {
        let _ = GetExtendedUdpTable(
            None,
            &mut size,
            false,
            AF_INET.0.into(),
            UDP_TABLE_OWNER_PID,
            0,
        );
    }

    if size == 0 {
        return entries;
    }

    let mut buffer = vec![0u8; size as usize];

    unsafe {
        let result = GetExtendedUdpTable(
            Some(buffer.as_mut_ptr() as *mut _),
            &mut size,
            false,
            AF_INET.0.into(),
            UDP_TABLE_OWNER_PID,
            0,
        );

        if result != 0 {
            return entries;
        }
    }

    unsafe {
        let num_entries_ptr = buffer.as_ptr() as *const u32;
        let num_entries = *num_entries_ptr;
        let row_size = 20;
        let mut offset = 4;
        for _ in 0..num_entries {
            if offset + row_size > buffer.len() {
                break;
            }
            let row = &buffer[offset..offset + row_size];
            let local_addr = u32::from_le_bytes([row[0], row[1], row[2], row[3]]);
            let local_port = u16::from_le_bytes([row[4], row[5]]);
            let owning_pid = u32::from_le_bytes([row[16], row[17], row[18], row[19]]);

            let local_ip_str = ipv4_from_dword(local_addr);

            entries.push(SocketEntry {
                id: SocketEntry::new_id(
                    &Protocol::Udp,
                    &local_ip_str,
                    local_port,
                    if owning_pid != 0 { Some(owning_pid) } else { None },
                ),
                protocol: Protocol::Udp,
                local_addr: local_ip_str,
                local_port,
                remote_addr: None,
                remote_port: None,
                state: SocketState::Bound,
                pid: if owning_pid != 0 { Some(owning_pid) } else { None },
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
            offset += row_size;
        }
    }

    entries
}

#[cfg(not(windows))]
fn scan_windows_tcp() -> Vec<SocketEntry> {
    Vec::new()
}

#[cfg(not(windows))]
fn scan_windows_udp() -> Vec<SocketEntry> {
    Vec::new()
}

pub async fn scan() -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    entries.extend(scan_windows_tcp());
    entries.extend(scan_windows_udp());
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_from_dword_test() {
        let ip = ipv4_from_dword(0x0100007F);
        assert_eq!(ip, "127.0.0.1");
    }

    #[test]
    fn ipv4_from_dword_zero() {
        let ip = ipv4_from_dword(0);
        assert_eq!(ip, "0.0.0.0");
    }
}
