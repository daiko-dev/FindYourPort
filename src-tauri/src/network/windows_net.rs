use crate::network::models::{Protocol, SocketEntry, SocketState};
use crate::process::context::ProcessContext;
use crate::security::heuristics::SecurityAnalyzer;
use std::sync::OnceLock;
use sysinfo::{Pid, ProcessesToUpdate, System};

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

/// MIB_TCPROW_OWNER_PID
/// DWORD dwState; DWORD dwLocalAddr; DWORD dwLocalPort; DWORD dwRemoteAddr;
/// DWORD dwRemotePort; DWORD dwOwningPid;  -> 24 bytes
#[cfg(windows)]
fn scan_windows_tcp() -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    let mut size: u32 = 0;

    unsafe {
        let _ = GetExtendedTcpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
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
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );

        if result != 0 {
            return entries;
        }
    }

    const ROW: usize = 24;
    unsafe {
        let num_entries = *(buffer.as_ptr() as *const u32) as usize;
        let mut offset = 4;
        for _ in 0..num_entries {
            if offset + ROW > buffer.len() {
                break;
            }
            let row = &buffer[offset..offset + ROW];

            let state = u32::from_le_bytes([row[0], row[1], row[2], row[3]]);
            let local_addr = u32::from_be_bytes([row[4], row[5], row[6], row[7]]);
            let local_port = u16::from_be_bytes([row[8], row[9]]);
            let remote_addr = u32::from_be_bytes([row[12], row[13], row[14], row[15]]);
            let remote_port = u16::from_be_bytes([row[16], row[17]]);
            let owning_pid = u32::from_le_bytes([row[20], row[21], row[22], row[23]]);

            let local_ip_str = ipv4_from_dword(local_addr);
            let remote_ip_str = if remote_addr != 0 {
                Some(ipv4_from_dword(remote_addr))
            } else {
                None
            };

            let state_enum = match state {
                2 => SocketState::Listen,
                5 => SocketState::Established,
                1 => SocketState::Other("closed".into()),
                3 => SocketState::Other("synSent".into()),
                4 => SocketState::Other("synReceived".into()),
                6 => SocketState::Other("finWait1".into()),
                7 => SocketState::Other("finWait2".into()),
                8 => SocketState::Other("closeWait".into()),
                9 => SocketState::Other("closing".into()),
                10 => SocketState::Other("lastAck".into()),
                11 => SocketState::Other("timeWait".into()),
                12 => SocketState::Other("deleteTcb".into()),
                other => SocketState::Other(format!("state{}", other)),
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
            offset += ROW;
        }
    }

    entries
}

/// MIB_UDPROW_OWNER_PID
/// DWORD dwLocalAddr; DWORD dwLocalPort; DWORD dwOwningPid; -> 12 bytes
#[cfg(windows)]
fn scan_windows_udp() -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    let mut size: u32 = 0;

    unsafe {
        let _ = GetExtendedUdpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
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
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );

        if result != 0 {
            return entries;
        }
    }

    const ROW: usize = 12;
    unsafe {
        let num_entries = *(buffer.as_ptr() as *const u32) as usize;
        let mut offset = 4;
        for _ in 0..num_entries {
            if offset + ROW > buffer.len() {
                break;
            }
            let row = &buffer[offset..offset + ROW];

            let local_addr = u32::from_be_bytes([row[0], row[1], row[2], row[3]]);
            let local_port = u16::from_be_bytes([row[4], row[5]]);
            let owning_pid = u32::from_le_bytes([row[8], row[9], row[10], row[11]]);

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
            offset += ROW;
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

fn analyzer() -> &'static SecurityAnalyzer {
    static A: OnceLock<SecurityAnalyzer> = OnceLock::new();
    A.get_or_init(SecurityAnalyzer::new)
}

async fn enrich(entries: &mut [SocketEntry]) {
    let sec = analyzer();

    // Un único refresco de la tabla de procesos para todos los sockets.
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, false);

    for entry in entries.iter_mut() {
        if let Some(pid) = entry.pid {
            if let Some(proc_) = sys.process(Pid::from_u32(pid)) {
                let name = proc_.name().to_string_lossy().to_string();
                let cmdline: Vec<String> = proc_
                    .cmd()
                    .iter()
                    .map(|s| s.to_string_lossy().to_string())
                    .collect();
                let cwd = proc_.cwd().map(|p| p.to_string_lossy().to_string());
                let exe = proc_.exe().map(|p| p.to_string_lossy().to_string());

                entry.process_start_time = Some(proc_.start_time());
                entry.display_context =
                    ProcessContext::format_dev_context(&name, &cmdline, &cwd);
                entry.process_name = name;
                entry.exe_path = exe.clone();
                entry.icon_key = exe;
            } else {
                entry.process_name = format!("PID {}", pid);
                entry.display_context = "Unknown process".to_string();
            }
        } else {
            entry.process_name = "System".to_string();
            entry.display_context = "Kernel / idle".to_string();
        }

        sec.analyze(entry);
    }
}

pub async fn scan() -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    entries.extend(scan_windows_tcp());
    entries.extend(scan_windows_udp());

    // GetExtendedUdpTable can report the same socket twice (WS-Discovery binds
    // 0.0.0.0:3702 twice). Keep one row per unique socket id.
    let mut seen = std::collections::HashSet::new();
    entries.retain(|entry| seen.insert(entry.id.clone()));

    enrich(&mut entries).await;
    entries
}
