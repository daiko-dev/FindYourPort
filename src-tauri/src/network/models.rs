use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SocketEntry {
    pub id: String,
    pub protocol: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: Option<String>,
    pub remote_port: Option<u16>,
    pub state: String,
    pub pid: Option<u32>,
    pub process_start_time: Option<u64>,
    pub process_name: String,
    pub display_context: String,
    pub exe_path: Option<String>,
    pub user: Option<String>,
    pub is_elevated: bool,
    pub is_protected_unknown: bool,
    pub icon_key: Option<String>,
    pub security_level: String,
    pub security_reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PinnedTarget {
    pub protocol: String,
    pub local_port: u16,
    pub process_name: String,
}

impl SocketEntry {
    pub fn new_id(protocol: &str, local_addr: &str, local_port: u16, pid: Option<u32>) -> String {
        format!("{}:{}:{}:{:?}", protocol, local_addr, local_port, pid)
    }
}
