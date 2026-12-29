//! Core ADB runner, device health parsers, security auditing, and backup/restore.

pub mod adb;
pub mod backup;
pub mod error;
pub mod models;
pub mod parsers;

pub use adb::{AdbClient, AdbLocator, AdbSource};
pub use error::{CoreError, Result};
pub use models::*;

/// Returns the crate name for basic workspace verification.
pub fn crate_name() -> &'static str {
    "cleandro-core"
}
