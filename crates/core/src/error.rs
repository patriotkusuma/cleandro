use thiserror::Error;

/// Errors returned by `cleandro-core`.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error(
        "ADB binary not found. Place Android platform-tools in ./platform-tools or install adb in PATH."
    )]
    AdbNotFound,

    #[error("ADB command failed (exit {code:?}): {message}")]
    AdbCommandFailed { code: Option<i32>, message: String },

    #[error("No authorized Android device found for serial '{0}'")]
    DeviceNotReady(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, CoreError>;
