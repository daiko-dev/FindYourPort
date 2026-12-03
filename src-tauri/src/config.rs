use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PinnedTarget {
    pub protocol: String,
    pub local_port: u16,
    pub process_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub pinned_targets: Vec<PinnedTarget>,
    pub allowlisted_exes: Vec<String>,
    pub global_shortcut: String,
    pub security_mode_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            pinned_targets: Vec::new(),
            allowlisted_exes: Vec::new(),
            global_shortcut: "CommandOrControl+Shift+P".to_string(),
            security_mode_enabled: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("find-your-port").join("config.json"))
    }

    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::config_path().ok_or("No config dir")?;
        if path.exists() {
            let data = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&data)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path().ok_or("No config dir")?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, data)?;
        Ok(())
    }
}
