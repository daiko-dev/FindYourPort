// Linux-specific adapter for /proc filesystem access
use crate::network::models::SocketEntry;

pub fn read_proc_stat(pid: u32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{}/stat", pid)).ok()
}

pub fn read_proc_exe(pid: u32) -> Option<String> {
    std::fs::read_link(format!("/proc/{}/exe", pid)).ok().and_then(|p| p.to_str().map(|s| s.to_string()))
}

pub fn is_kernel_process(pid: u32) -> bool {
    pid == 0
}

pub fn enrich_entry(entry: &mut SocketEntry) {
    if let Some(pid) = entry.pid {
        if pid == 0 || pid == 1 {
            entry.is_protected_unknown = true;
            return;
        }
        if let Ok(cmdline) = std::fs::read_to_string(format!("/proc/{}/cmdline", pid)) {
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
        }
    }
}
