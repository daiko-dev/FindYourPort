pub mod models;
pub mod scanner;

#[cfg(target_os = "linux")]
pub mod proc_net_parser;
#[cfg(target_os = "linux")]
pub mod linux_net;
#[cfg(windows)]
pub mod windows_net;
