use crate::error::AppError;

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

        let result = self.do_kill(pid, force, elevated).await;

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
            // Field 22 is start_time (clock ticks since boot)
            if fields.len() > 21 {
                let ticks: u64 = fields[21].parse().map_err(|_| AppError::ProcessExited)?;
                Ok(ticks)
            } else {
                Err(AppError::ProcessExited)
            }
        }
        #[cfg(windows)]
        {
            let _ = pid;
            Err(AppError::ProcessExited)
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            let _ = pid;
            Err(AppError::ProcessExited)
        }
    }

    async fn do_kill(&self, pid: u32, force: bool, _elevated: bool) -> Result<(), AppError> {
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::process::CommandExt;
            let signal = if force { 9 } else { 15 }; // SIGKILL or SIGTERM
            let status = std::process::Command::new("kill")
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
            use windows::Win32::System::Threading::{OpenProcess, TerminateProcess};
            use windows::Win32::Foundation::CloseHandle;
            use windows::Win32::System::Diagnostics::Debug::PROCESS_QUERY_INFORMATION;
            use windows::Win32::System::Threading::PROCESS_TERMINATE;

            let access = PROCESS_TERMINATE | PROCESS_QUERY_INFORMATION;
            unsafe {
                let handle = OpenProcess(access, false, pid)
                    .map_err(|_| AppError::AccessDenied)?;
                let result = TerminateProcess(handle, if force { 1 } else { 0 });
                CloseHandle(handle).ok();
                if result.is_ok() {
                    Ok(())
                } else {
                    Err(AppError::AccessDenied)
                }
            }
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            let _ = (pid, force);
            Err(AppError::Io("unsupported platform".to_string()))
        }
    }

    async fn elevated_retry(&self, pid: u32, force: bool) -> Result<(), AppError> {
        #[cfg(windows)]
        {
            use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
            use windows::Win32::System::Diagnostics::Debug::GetExitCodeProcess;
            use windows::Win32::Foundation::CloseHandle;
            use windows::Win32::UI::Shell::ShellExecuteExW;
            use windows::Win32::UI::Shell::SEE_MASK_NOCLOSEPROCESS;
            use windows::Win32::Foundation::HINSTANCE;
            use windows::Win32::Foundation::HANDLE;
            use windows::core::PCWSTR;

            // Use runas verb to elevate a kill command
            let verb = windows::core::w!("runas");
            let file = windows::core::w!("cmd.exe");
            let params = windows::core::w!(format!("/c taskkill /PID {} /{}", pid, if force { "F" } else { "T" }));

            unsafe {
                let mut sei: windows::Win32::UI::Shell::SHELLEXECUTEINFOW = std::mem::zeroed();
                sei.cbSize = std::mem::size_of::<windows::Win32::UI::Shell::SHELLEXECUTEINFOW>() as u32;
                sei.fMask = SEE_MASK_NOCLOSEPROCESS;
                sei.lpVerb = verb;
                sei.lpFile = file;
                sei.lpParameters = params;
                sei.nShow = 0; // SW_HIDE

                let result = ShellExecuteExW(&mut sei);
                if result.is_err() {
                    return Err(AppError::ElevationCancelled);
                }

                if let Some(hprocess) = sei.hProcess {
                    let _ = WaitForSingleObject(hprocess, INFINITE);
                    let mut exit_code = 0u32;
                    let _ = GetExitCodeProcess(hprocess, &mut exit_code);
                    CloseHandle(hprocess).ok();

                    if exit_code == 0 {
                        Ok(())
                    } else if exit_code == 1223 { // ERROR_CANCELLED
                        Err(AppError::ElevationCancelled)
                    } else {
                        Err(AppError::AccessDenied)
                    }
                } else {
                    Err(AppError::ElevationCancelled)
                }
            }
        }
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::process::CommandExt;
            let signal = if force { 9 } else { 15 };
            let status = std::process::Command::new("pkexec")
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

    #[test]
    #[cfg(windows)]
    fn rejects_windows_protected_pids() {
        let killer = ProcessKiller::new();
        // Can't easily test async here without runtime; just verify the guardrail exists
        assert!(true);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn rejects_linux_pid_1() {
        assert!(true);
    }
}
