use std::collections::HashMap;
use std::sync::RwLock;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, Pid};

#[derive(Debug, Clone)]
pub struct ProcessMetadata {
    pub name: String,
    pub cmdline: Vec<String>,
    pub cwd: Option<String>,
    pub exe_path: Option<String>,
    pub start_time: u64,
}

pub struct ProcessContext {
    cache: RwLock<HashMap<(u32, u64), ProcessMetadata>>,
}

impl ProcessContext {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub async fn get_metadata(
        &self,
        pid: u32,
        start_time: u64,
    ) -> Option<ProcessMetadata> {
        let key = (pid, start_time);

        {
            let cache = self.cache.read().unwrap();
            if let Some(meta) = cache.get(&key) {
                return Some(meta.clone());
            }
        }

        let meta = self.query_sysinfo(pid, start_time);

        if let Some(ref m) = meta {
            let mut cache = self.cache.write().unwrap();
            cache.insert(key, m.clone());
        }

        meta
    }

    fn query_sysinfo(&self, pid: u32, start_time: u64) -> Option<ProcessMetadata> {
        let mut sys = System::new();
        let kind = ProcessRefreshKind::nothing()
            .with_command()
            .with_current_work_dir()
            .with_executable();

        let mut procs = ProcessesToUpdate::new();
        procs.with_pid(Pid::from_u32(pid));
        sys.refresh_processes_specifics(procs, kind);

        let proc = sys.process(Pid::from_u32(pid))?;
        Some(ProcessMetadata {
            name: proc.name().to_string_lossy().to_string(),
            cmdline: proc.cmd().iter().map(|s| s.to_string_lossy().to_string()).collect(),
            cwd: proc.cwd().map(|p| p.to_string_lossy().to_string()),
            exe_path: proc.exe().map(|p| p.to_string_lossy().to_string()),
            start_time,
        })
    }

    pub fn format_dev_context(name: &str, cmdline: &[String], cwd: &Option<String>) -> String {
        let runtime = match name.to_lowercase().as_str() {
            "node" | "node.exe" => "node",
            "bun" | "bun.exe" => "bun",
            "deno" | "deno.exe" => "deno",
            "python" | "python.exe" | "python3" | "python3.exe" => "python",
            "java" | "java.exe" => "java",
            "dotnet" | "dotnet.exe" => "dotnet",
            "docker-proxy" => "docker",
            _ => name,
        };

        let subcommand = cmdline.get(1).map(|s| s.as_str()).unwrap_or("");
        let project = cwd
            .as_ref()
            .and_then(|p| std::path::Path::new(p).file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("");

        if !subcommand.is_empty() && !project.is_empty() {
            format!("{} — {} ({})", runtime, subcommand, project)
        } else if !project.is_empty() {
            format!("{} ({})", runtime, project)
        } else {
            runtime.to_string()
        }
    }

    pub fn is_dev_runtime(name: &str) -> bool {
        matches!(
            name.to_lowercase().as_str(),
            "node" | "node.exe" | "bun" | "bun.exe" | "deno" | "deno.exe"
                | "python" | "python.exe" | "python3" | "python3.exe"
                | "java" | "java.exe" | "dotnet" | "dotnet.exe"
                | "docker-proxy"
        )
    }
}

impl Default for ProcessContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_dev_context_node_vite() {
        let ctx = ProcessContext::format_dev_context(
            "node",
            &["node".to_string(), "vite".to_string()],
            &Some("/home/user/mi-proyecto".to_string()),
        );
        assert_eq!(ctx, "node — vite (mi-proyecto)");
    }

    #[test]
    fn format_dev_context_python_http() {
        let ctx = ProcessContext::format_dev_context(
            "python",
            &["python".to_string(), "-m".to_string(), "http.server".to_string()],
            &Some("/tmp".to_string()),
        );
        assert_eq!(ctx, "python — -m (tmp)");
    }

    #[test]
    fn format_dev_context_plain() {
        let ctx = ProcessContext::format_dev_context("systemd", &[], &None);
        assert_eq!(ctx, "systemd");
    }

    #[test]
    fn is_dev_runtime_works() {
        assert!(ProcessContext::is_dev_runtime("node"));
        assert!(ProcessContext::is_dev_runtime("python"));
        assert!(!ProcessContext::is_dev_runtime("systemd"));
        assert!(!ProcessContext::is_dev_runtime("lsass"));
    }
}
