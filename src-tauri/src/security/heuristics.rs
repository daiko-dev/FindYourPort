use crate::network::models::{SocketEntry, SecurityLevel};

#[derive(Debug, Clone)]
pub struct SecurityAnalyzer {
    pub allowlisted_exes: Vec<String>,
}

impl SecurityAnalyzer {
    pub fn new() -> Self {
        Self {
            allowlisted_exes: Vec::new(),
        }
    }

    pub fn analyze(&self, entry: &mut SocketEntry) {
        let mut reasons: Vec<String> = Vec::new();
        let mut level = SecurityLevel::Safe;

        // 1. Path Anomaly: binario en rutas sospechosas
        if let Some(exe) = &entry.exe_path {
            if self.is_suspicious_path(exe) {
                reasons.push(format!("Suspicious binary path: {}", exe));
                level = SecurityLevel::Warning;
            }
        }

        // 2. Network Exposure: escuchando en 0.0.0.0 o :: (LAN-exposed)
        if entry.local_addr == "0.0.0.0" || entry.local_addr == "::" {
            reasons.push("LAN-exposed listener (0.0.0.0 or ::)".to_string());
            if level == SecurityLevel::Safe {
                level = SecurityLevel::Warning;
            }
        }

        // 3. Deleted Binary (Linux): /proc/<pid>/exe ends with (deleted)
        if let Some(exe) = &entry.exe_path {
            if exe.contains(" (deleted)") {
                reasons.push("Deleted binary executable".to_string());
                level = SecurityLevel::Danger;
            }
        }

        // 4. Elevated + suspicious path = Danger escalation
        if entry.is_elevated && level == SecurityLevel::Warning {
            level = SecurityLevel::Danger;
            reasons.push("Elevated process in suspicious location".to_string());
        }

        // 5. Protected unknown (EACCES on /proc/<pid>/fd)
        if entry.is_protected_unknown {
            reasons.push("Access denied to process file descriptors (protected/unknown)".to_string());
            if level == SecurityLevel::Safe {
                level = SecurityLevel::Warning;
            }
        }

        // 6. Allowlist suppression: si el exe está en la allowlist, limpiar advertencias de path
        if let Some(exe) = &entry.exe_path {
            if self.allowlisted_exes.iter().any(|a| exe.contains(a)) {
                reasons.retain(|r| !r.contains("Suspicious binary path"));
                if reasons.is_empty() || reasons.iter().all(|r| r.contains("LAN-exposed") || r.contains("Deleted")) {
                    // Si solo quedan razones de red o binario borrado, mantener nivel pero sin path warning
                }
                if !reasons.iter().any(|r| r.contains("Suspicious binary path") || r.contains("Elevated process")) {
                    // Si no hay reasons críticas, bajar a Safe a menos que haya LAN-exposed
                    let has_lan = reasons.iter().any(|r| r.contains("LAN-exposed"));
                    let has_deleted = reasons.iter().any(|r| r.contains("Deleted"));
                    if !has_lan && !has_deleted {
                        level = SecurityLevel::Safe;
                        reasons.clear();
                    }
                }
            }
        }

        entry.security_level = level;
        entry.security_reasons = reasons;
    }

    fn is_suspicious_path(&self, path: &str) -> bool {
        let lower = path.to_lowercase();
        let suspicious_dirs = [
            "/tmp/",
            "/var/tmp/",
            "/dev/shm/",
            "%temp%",
            "%appdata%",
            "downloads",
            "\\temp\\",
            "\\appdata\\",
        ];
        suspicious_dirs.iter().any(|d| lower.contains(&d.to_lowercase()))
    }

    pub fn set_allowlist(&mut self, exes: Vec<String>) {
        self.allowlisted_exes = exes;
    }

    #[cfg(target_os = "windows")]
    pub fn verify_authenticode_offline(&self, _exe_path: &str) -> bool {
        // WinVerifyTrust with WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL
        // 100% offline, cached by (exe_path, file_size, mtime)
        // Implementación real requiere unsafe + Win32 API
        false // stub para evitar dependencias complejas de windows-rs
    }

    #[cfg(not(target_os = "windows"))]
    pub fn verify_authenticode_offline(&self, _exe_path: &str) -> bool {
        false
    }
}

impl Default for SecurityAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_path_triggers_warning() {
        let mut analyzer = SecurityAnalyzer::new();
        let mut entry = SocketEntry {
            id: "test:1".to_string(),
            protocol: Default::default(),
            local_addr: "127.0.0.1".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1234),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: Some("/tmp/malicious.bin".to_string()),
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: SecurityLevel::Safe,
            security_reasons: Vec::new(),
        };

        analyzer.analyze(&mut entry);
        assert!(entry.security_level != SecurityLevel::Safe);
        assert!(entry.security_reasons.iter().any(|r| r.contains("Suspicious binary path")));
    }

    #[test]
    fn zero_dot_zero_dot_zero_is_warning() {
        let mut analyzer = SecurityAnalyzer::new();
        let mut entry = SocketEntry {
            id: "test:2".to_string(),
            protocol: Default::default(),
            local_addr: "0.0.0.0".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1234),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: Some("/usr/bin/test".to_string()),
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: SecurityLevel::Safe,
            security_reasons: Vec::new(),
        };

        analyzer.analyze(&mut entry);
        assert!(entry.security_level != SecurityLevel::Safe);
        assert!(entry.security_reasons.iter().any(|r| r.contains("LAN-exposed")));
    }

    #[test]
    fn deleted_binary_is_danger() {
        let mut analyzer = SecurityAnalyzer::new();
        let mut entry = SocketEntry {
            id: "test:3".to_string(),
            protocol: Default::default(),
            local_addr: "127.0.0.1".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1234),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: Some("/proc/1234/exe (deleted)".to_string()),
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: SecurityLevel::Safe,
            security_reasons: Vec::new(),
        };

        analyzer.analyze(&mut entry);
        assert_eq!(entry.security_level, SecurityLevel::Danger);
    }

    #[test]
    fn allowlist_suppresses_path_warning() {
        let mut analyzer = SecurityAnalyzer::new();
        analyzer.set_allowlist(vec!["/tmp/".to_string()]);
        let mut entry = SocketEntry {
            id: "test:4".to_string(),
            protocol: Default::default(),
            local_addr: "127.0.0.1".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1234),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: Some("/tmp/allowed.bin".to_string()),
            user: None,
            is_elevated: false,
            is_protected_unknown: false,
            icon_key: None,
            security_level: SecurityLevel::Safe,
            security_reasons: Vec::new(),
        };

        analyzer.analyze(&mut entry);
        // Allowlisted path suppresses path warning
        assert!(!entry.security_reasons.iter().any(|r| r.contains("Suspicious binary path")));
    }

    #[test]
    fn elevated_plus_temp_is_danger() {
        let mut analyzer = SecurityAnalyzer::new();
        let mut entry = SocketEntry {
            id: "test:5".to_string(),
            protocol: Default::default(),
            local_addr: "/tmp/svc".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1234),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: Some("/tmp/elevated.bin".to_string()),
            user: None,
            is_elevated: true,
            is_protected_unknown: false,
            icon_key: None,
            security_level: SecurityLevel::Safe,
            security_reasons: Vec::new(),
        };

        analyzer.analyze(&mut entry);
        assert_eq!(entry.security_level, SecurityLevel::Danger);
        assert!(entry.security_reasons.iter().any(|r| r.contains("Elevated process")));
    }

    #[test]
    fn protected_unknown_is_warning() {
        let mut analyzer = SecurityAnalyzer::new();
        let mut entry = SocketEntry {
            id: "test:6".to_string(),
            protocol: Default::default(),
            local_addr: "127.0.0.1".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: Some(1234),
            process_start_time: None,
            process_name: "test".to_string(),
            display_context: "test".to_string(),
            exe_path: Some("/usr/bin/test".to_string()),
            user: None,
            is_elevated: false,
            is_protected_unknown: true,
            icon_key: None,
            security_level: SecurityLevel::Safe,
            security_reasons: Vec::new(),
        };

        analyzer.analyze(&mut entry);
        assert!(entry.security_level != SecurityLevel::Safe);
        assert!(entry.security_reasons.iter().any(|r| r.contains("Access denied")));
    }
}
