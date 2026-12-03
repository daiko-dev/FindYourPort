use crate::network::models::SocketEntry;

pub fn enrich_entry(entry: &mut SocketEntry) {
    if let Some(pid) = entry.pid {
        // Leer /proc/<pid>/stat para obtener start_time (campo 22, índice 21)
        if let Ok(stat) = std::fs::read_to_string(format!("/proc/{}/stat", pid)) {
            let fields: Vec<&str> = stat.split_whitespace().collect();
            if fields.len() > 21 {
                if let Ok(start_time) = fields[21].parse::<u64>() {
                    entry.process_start_time = Some(start_time);
                }
            }
        }

        // Leer /proc/<pid>/cmdline para contexto
        if let Ok(cmdline) = std::fs::read_to_string(format!("/proc/{}/cmdline", pid)) {
            let args: Vec<&str> = cmdline.split('\0').filter(|s| !s.is_empty()).collect();
            if !args.is_empty() {
                let process_name = args[0]
                    .split('/')
                    .last()
                    .unwrap_or(args[0])
                    .to_string();
                entry.process_name = process_name.clone();

                if args.len() > 1 {
                    entry.display_context = args[1..].join(" ");
                } else {
                    entry.display_context = process_name;
                }
            }
        }

        // Detectar binario eliminado
        if let Ok(exe_link) = std::fs::read_link(format!("/proc/{}/exe", pid)) {
            if let Some(exe_str) = exe_link.to_str() {
                entry.exe_path = Some(exe_str.to_string());
                if exe_str.contains(" (deleted)") {
                    // Se marca en heurísticas, pero lo anotamos aquí
                }
            }
        }

        // Detectar proceso protegido
        if std::fs::read_dir(format!("/proc/{}/fd", pid)).is_err() {
            entry.is_protected_unknown = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enrich_entry_no_pid() {
        let mut entry = crate::network::models::SocketEntry {
            id: "test:1".to_string(),
            protocol: Default::default(),
            local_addr: "127.0.0.1".to_string(),
            local_port: 8080,
            remote_addr: None,
            remote_port: None,
            state: Default::default(),
            pid: None,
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
        };
        enrich_entry(&mut entry);
        assert!(entry.process_name.is_empty());
    }
}
