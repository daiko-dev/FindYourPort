use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Protocol {
    Tcp,
    Udp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SocketState {
    Listen,
    Established,
    Bound,
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SecurityLevel {
    Safe,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SocketEntry {
    pub id: String,
    pub protocol: Protocol,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: Option<String>,
    pub remote_port: Option<u16>,
    pub state: SocketState,
    pub pid: Option<u32>,
    pub process_start_time: Option<u64>,
    pub process_name: String,
    pub display_context: String,
    pub exe_path: Option<String>,
    pub user: Option<String>,
    pub is_elevated: bool,
    pub is_protected_unknown: bool,
    pub icon_key: Option<String>,
    pub security_level: SecurityLevel,
    pub security_reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PinnedTarget {
    pub protocol: String,
    pub local_port: u16,
    pub process_name: String,
}

impl SocketEntry {
    pub fn new_id(protocol: &Protocol, local_addr: &str, local_port: u16, pid: Option<u32>) -> String {
        let proto = match protocol {
            Protocol::Tcp => "tcp",
            Protocol::Udp => "udp",
        };
        format!("{}:{}:{}:{:?}", proto, local_addr, local_port, pid)
    }
}

impl Default for SecurityLevel {
    fn default() -> Self {
        SecurityLevel::Safe
    }
}

impl Default for SocketState {
    fn default() -> Self {
        SocketState::Other("unknown".to_string())
    }
}
