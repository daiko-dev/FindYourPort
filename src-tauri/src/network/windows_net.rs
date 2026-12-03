use crate::network::models::SocketEntry;
use crate::network::models::{Protocol, SocketState};

#[cfg(windows)]
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
};
#[cfg(windows)]
use windows::Win32::Networking::WinSock::AF_INET;
#[cfg(windows)]
use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;

#[cfg(windows)]
fn scan_windows_tcp() -> Vec<SocketEntry> {
    let mut entries = Vec::new();
    let mut size: u32 = 0;

    // First call to get required buffer size
    unsafe {
        let _ = GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut size,
            false,
            AF_INET,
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
            buffer.as_mut_ptr() as *mut _,
            &mut size,
            false,
            AF_INET,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );

        if result.is_err() {
            return entries;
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
            std::ptr::null_mut(),
            &mut size,
            false,
            AF_INET,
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
            buffer.as_mut_ptr() as *mut _,
            &mut size,
            false,
            AF_INET,
            UDP_TABLE_OWNER_PID,
            0,
        );

        if result.is_err() {
            return entries;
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
    fn windows_scan_returns_empty_on_non_windows() {
        let entries = scan_windows_tcp();
        assert!(entries.is_empty());
    }
}
