use thiserror::Error;
use serde::Serialize;

#[derive(Error, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AppError {
    #[error("Access denied")]
    AccessDenied,
    #[error("Process exited")]
    ProcessExited,
    #[error("PID reused")]
    PidReused,
    #[error("Elevation cancelled by user")]
    ElevationCancelled,
    #[error("Polkit missing")]
    PolkitMissing,
    #[error("Protected system PID")]
    ProtectedSystemPid,
    #[error("IO error: {0}")]
    Io(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Io(err.to_string())
    }
}
