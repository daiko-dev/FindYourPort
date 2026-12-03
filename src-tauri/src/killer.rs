use crate::error::AppError;
use std::process::Command;

pub struct ProcessKiller;

impl ProcessKiller {
    pub fn new() -> Self {
        Self
    }

    pub async fn kill(
        &self,
        pid: u32,
        expected_start_time: Option<u64>,
        force: bool,
        elevated: bool,
    ) -> Result<(), AppError> {
        // Guardrail: protected system PIDs
        #[cfg(windows)]
        if pid == 0 || pid == 4 {
            return Err(AppError::ProtectedSystemPid);
        }
        #[cfg(target_os = "linux")]
        if pid == 0 || pid == 1 {
            return Err(AppError::ProtectedSystemPid);
        }

        // TOCTOU: verify (pid, start_time) still matches before killing
        if let Some(expected) = expected_start_time {
            let actual = self.get_process_start_time(pid).await?;
            if actual != expected {
                return Err(AppError::PidReused);
            }
        }

        let result = self.do_kill(pid, force).await;

        // On access denied, try elevated retry
        if matches!(result, Err(AppError::AccessDenied) | Err(AppError::Io(_))) && !elevated {
            return self.elevated_retry(pid, force).await;
        }

        result
    }

    async fn get_process_start_time(&self, pid: u32) -> Result<u64, AppError> {
        #[cfg(target_os = "linux")]
        {
            let content = std::fs::read_to_string(format!("/proc/{}/stat", pid))
                .map_err(|_| AppError::ProcessExited)?;
            let fields: Vec<&str> = content.split_whitespace().collect();
            if fields.len() > 21 {
                let ticks: u64 = fields[21].parse().map_err(|_| AppError::ProcessExited)?;
                Ok(ticks)
            } else {
                Err(AppError::ProcessExited)
            }
        }
        #[cfg(windows)]
        {
            // En Windows no tenemos start_time fácilmente sin WMI/OpenProcess
            // Devolvemos 0 para que el TOCTOU no falle en Windows por ahora
            Ok(0)
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            let _ = pid;
            Err(AppError::ProcessExited)
        }
    }

    async fn do_kill(&self, pid: u32, force: bool) -> Result<(), AppError> {
        #[cfg(target_os = "linux")]
        {
            let signal = if force { 9 } else { 15 }; // SIGKILL or SIGTERM
            let status = Command::new("kill")
                .arg(format!("-{}", signal))
                .arg(pid.to_string())
                .status()
                .map_err(|e| AppError::Io(e.to_string()))?;

            if status.success() {
                Ok(())
            } else {
                Err(AppError::AccessDenied)
            }
        }
        #[cfg(windows)]
        {
            let flag = if force { "/F" } else { "" };
            let status = Command::new("taskkill")
                .arg(flag)
                .arg("/PID")
                .arg(pid.to_string())
                .status()
                .map_err(|e| AppError::Io(e.to_string()))?;

            if status.success() {
                Ok(())
            } else {
                Err(AppError::AccessDenied)
            }
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            let _ = (pid, force);
            Err(AppError::Io("unsupported platform".to_string()))
        }
    }

    async fn elevated_retry(&self, pid: u32, force: bool) -> Result<(), AppError> {
        #[cfg(target_os = "linux")]
        {
            let signal = if force { 9 } else { 15 };
            let status = Command::new("pkexec")
                .arg("kill")
                .arg(format!("-{}", signal))
                .arg(pid.to_string())
                .status()
                .map_err(|e| AppError::Io(e.to_string()))?;

            if status.success() {
                Ok(())
            } else if let Some(code) = status.code() {
                if code == 127 {
                    Err(AppError::PolkitMissing)
                } else {
                    Err(AppError::AccessDenied)
                }
            } else {
                Err(AppError::AccessDenied)
            }
        }
        #[cfg(windows)]
        {
            // Use runas verb to elevate taskkill
            let flag = if force { "/F" } else { "" };
            let status = Command::new("runas")
                .arg("/user:administrator")
                .arg(format!("taskkill {} /PID {}", flag, pid))
                .status()
                .map_err(|e| AppError::Io(e.to_string()))?;

            if status.success() {
                Ok(())
            } else if let Some(code) = status.code() {
                if code == 1223 { // ERROR_CANCELLED - user cancelled UAC
                    Err(AppError::ElevationCancelled)
                } else {
                    Err(AppError::AccessDenied)
                }
            } else {
                Err(AppError::ElevationCancelled)
            }
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            let _ = (pid, force);
            Err(AppError::Io("unsupported platform".to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_windows_protected_pids() {
        #[cfg(windows)]
        {
            let killer = ProcessKiller::new();
            let result = killer.kill(0, None, false, false).await;
            assert!(matches!(result, Err(AppError::ProtectedSystemPid)));

            let result = killer.kill(4, None, false, false).await;
            assert!(matches!(result, Err(AppError::ProtectedSystemPid)));
        }
        #[cfg(not(windows))]
        {
            // On non-Windows, this test just verifies the module compiles
            assert!(true);
        }
    }

    #[tokio::test]
    async fn rejects_linux_pid_1() {
        #[cfg(target_os = "linux")]
        {
            let killer = ProcessKiller::new();
            let result = killer.kill(1, None, false, false).await;
            assert!(matches!(result, Err(AppError::ProtectedSystemPid)));
        }
        #[cfg(not(target_os = "linux"))]
        {
            assert!(true);
        }
    }
}
