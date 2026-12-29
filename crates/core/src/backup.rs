use crate::error::Result;
use crate::models::{BackupSnapshot, PackageEntry};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

/// Saves a backup snapshot of all packages for a device before changes are made.
pub fn save_snapshot(
    base_dir: &Path,
    serial: &str,
    model: &str,
    packages: &[PackageEntry],
) -> Result<PathBuf> {
    fs::create_dir_all(base_dir)?;

    let mut system_packages = Vec::new();
    let mut user_packages = Vec::new();
    let mut disabled_packages = Vec::new();

    for pkg in packages {
        if pkg.is_system {
            system_packages.push(pkg.id.clone());
        } else {
            user_packages.push(pkg.id.clone());
        }
        if !pkg.is_enabled {
            disabled_packages.push(pkg.id.clone());
        }
    }

    system_packages.sort();
    user_packages.sort();
    disabled_packages.sort();

    let now = Utc::now();
    let snapshot = BackupSnapshot {
        created_at: now,
        serial: serial.to_string(),
        model: model.to_string(),
        system_packages,
        user_packages,
        disabled_packages,
    };

    let safe_model = model
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    let filename = format!(
        "{}_{}_{}.json",
        safe_model,
        serial,
        now.format("%Y%m%d_%H%M%S")
    );
    let path = base_dir.join(filename);
    let json = serde_json::to_string_pretty(&snapshot)?;
    fs::write(&path, json)?;
    Ok(path)
}

/// Loads a previously saved backup snapshot JSON file.
pub fn load_snapshot(path: &Path) -> Result<BackupSnapshot> {
    let raw = fs::read_to_string(path)?;
    let snapshot: BackupSnapshot = serde_json::from_str(&raw)?;
    Ok(snapshot)
}
