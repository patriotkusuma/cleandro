//! Application controller connecting `AppState`, `AdbClient`, `RuleEngine`, and backups.

#![allow(dead_code)]

use crate::state::AppState;
use cleandro_core::backup::save_snapshot;
use cleandro_core::models::{DeviceState, PackageActionResult};
use cleandro_core::{AdbClient, AdbLocator};
use cleandro_rules::RuleEngine;
use std::path::Path;

pub struct Controller {
    pub state: AppState,
    pub rules: RuleEngine,
    pub adb: Option<AdbClient>,
}

impl Controller {
    pub fn new(rules_dir: &Path) -> Self {
        let mut state = AppState::new();
        let rules = match RuleEngine::load_from_dir(rules_dir) {
            Ok(engine) => {
                state.push_log(format!("Loaded {} bloatware rules", engine.len()));
                engine
            }
            Err(err) => {
                state.push_log(format!("Rule database warning: {err}"));
                RuleEngine::new()
            }
        };

        let adb = match AdbLocator::resolve(None) {
            Ok(src) => {
                state.adb_source_label = src.path().display().to_string();
                state.push_log(format!("ADB resolved: {}", state.adb_source_label));
                Some(AdbClient::new(src.path().to_path_buf()))
            }
            Err(err) => {
                state.adb_source_label = "missing".to_string();
                state.push_log(format!("{err}"));
                None
            }
        };

        Self { state, rules, adb }
    }

    pub fn refresh_devices(&mut self) {
        let Some(client) = &self.adb else {
            self.state.devices.clear();
            self.state.selected_serial = None;
            return;
        };

        match client.list_devices() {
            Ok(devices) => {
                let first_ready = devices
                    .iter()
                    .find(|d| d.state == DeviceState::Device)
                    .map(|d| d.serial.clone());
                self.state.selected_serial =
                    first_ready.or_else(|| devices.first().map(|d| d.serial.clone()));
                self.state
                    .push_log(format!("Detected {} connected device(s)", devices.len()));
                self.state.devices = devices;
            }
            Err(err) => {
                self.state
                    .push_log(format!("Failed to list devices: {err}"));
            }
        }
    }

    pub fn scan_selected_device(&mut self) -> Result<(), String> {
        let serial = self
            .state
            .selected_serial
            .clone()
            .ok_or_else(|| self.state.t("device.none").to_string())?;

        let is_ready = self
            .state
            .devices
            .iter()
            .any(|d| d.serial == serial && d.state == DeviceState::Device);
        if !is_ready {
            return Err(self.state.t("device.unauthorized").to_string());
        }

        let client = self
            .adb
            .as_ref()
            .ok_or_else(|| "ADB binary not available".to_string())?;

        let profile = client.device_profile(&serial).map_err(|e| e.to_string())?;
        let health = client.health_snapshot(&serial).map_err(|e| e.to_string())?;
        let packages = client.list_packages(&serial).map_err(|e| e.to_string())?;
        let security_audit = client.security_audit(&serial);

        self.state.push_log(format!(
            "Scanned {} ({}) — {} packages, {} a11y, {} notif listeners, {} admins",
            profile.model,
            profile.serial,
            packages.len(),
            security_audit.accessibility_services.len(),
            security_audit.notification_listeners.len(),
            security_audit.device_admins.len()
        ));
        self.state.device_profile = Some(profile);
        self.state.health = Some(health);
        self.state.packages = packages;
        self.state.security_audit = security_audit;
        self.state.reclassify(&self.rules);
        Ok(())
    }

    pub fn select_device(&mut self, serial: String) -> Result<(), String> {
        self.state.selected_serial = Some(serial);
        self.scan_selected_device()
    }

    pub fn disable_all_safe(
        &mut self,
        backup_dir: &Path,
    ) -> Result<Vec<PackageActionResult>, String> {
        let targets: Vec<String> = self
            .state
            .classifications
            .iter()
            .zip(self.state.packages.iter())
            .filter(|(c, p)| p.is_enabled && c.risk == cleandro_rules::RiskLevel::Safe && !c.locked)
            .map(|(c, _)| c.package_id.clone())
            .collect();
        if targets.is_empty() {
            return Ok(Vec::new());
        }
        self.disable_packages(&targets, backup_dir)
    }

    pub fn trim_caches(&mut self) -> Result<String, String> {
        let serial = self
            .state
            .selected_serial
            .clone()
            .ok_or_else(|| self.state.t("device.none").to_string())?;
        let client = self
            .adb
            .as_ref()
            .ok_or_else(|| "ADB binary not available".to_string())?;
        let out = client.trim_caches(&serial).map_err(|e| e.to_string())?;
        self.state
            .push_log(format!("Trimmed caches on {serial}: {}", out.trim()));
        Ok("Cache sementara berhasil dibersihkan.".to_string())
    }

    pub fn reboot_selected_device(&mut self) -> Result<String, String> {
        let serial = self
            .state
            .selected_serial
            .clone()
            .ok_or_else(|| self.state.t("device.none").to_string())?;
        let client = self
            .adb
            .as_ref()
            .ok_or_else(|| "ADB binary not available".to_string())?;
        client.reboot_device(&serial).map_err(|e| e.to_string())?;
        self.state
            .push_log(format!("Reboot command sent to {serial}"));
        Ok(format!("Perintah restart dikirim ke {serial}."))
    }

    pub fn scan_storage_folders(&mut self) -> Result<usize, String> {
        let serial = self
            .state
            .selected_serial
            .clone()
            .ok_or_else(|| self.state.t("device.none").to_string())?;
        let client = self
            .adb
            .as_ref()
            .ok_or_else(|| "ADB binary not available".to_string())?;
        let folders = client.scan_storage_folders(&serial);
        let count = folders.len();
        self.state
            .push_log(format!("Scanned {count} /sdcard/ folders on {serial}"));
        self.state.storage_folders = folders;
        Ok(count)
    }

    pub fn create_backup(&mut self, backup_dir: &Path) -> Result<String, String> {
        let profile = self
            .state
            .device_profile
            .as_ref()
            .ok_or_else(|| "Scan a device before creating a backup".to_string())?;
        let path = save_snapshot(
            backup_dir,
            &profile.serial,
            &profile.model,
            &self.state.packages,
        )
        .map_err(|e| e.to_string())?;
        let display = path.display().to_string();
        self.state.push_log(format!("Backup saved: {display}"));
        Ok(display)
    }

    /// Safely disables the given package IDs after creating an automatic backup.
    /// Hard-blocked or profile-locked packages are always skipped.
    pub fn disable_packages(
        &mut self,
        package_ids: &[String],
        backup_dir: &Path,
    ) -> Result<Vec<PackageActionResult>, String> {
        let serial = self
            .state
            .selected_serial
            .clone()
            .ok_or_else(|| self.state.t("device.none").to_string())?;
        let backup_path = self.create_backup(backup_dir)?;
        self.state
            .push_log(format!("Auto-backup verified at {backup_path}"));

        let client = self
            .adb
            .as_ref()
            .ok_or_else(|| "ADB binary not available".to_string())?;

        let mut results = Vec::new();
        for id in package_ids {
            let is_locked = self
                .state
                .classifications
                .iter()
                .find(|c| c.package_id == *id)
                .is_some_and(|c| c.locked);

            if is_locked {
                let res = PackageActionResult {
                    package_id: id.clone(),
                    action: "disable".to_string(),
                    success: false,
                    message: "Skipped: locked by safety profile or hard-block guardrail"
                        .to_string(),
                };
                self.state
                    .push_log(format!("BLOCKED {}: {}", res.package_id, res.message));
                results.push(res);
                continue;
            }

            let res = client.disable_user(&serial, id);
            self.state.push_log(format!(
                "{} {} => {}",
                if res.success { "OK" } else { "ERR" },
                res.package_id,
                res.message
            ));
            results.push(res);
        }

        Ok(results)
    }

    pub fn enable_packages(
        &mut self,
        package_ids: &[String],
    ) -> Result<Vec<PackageActionResult>, String> {
        let serial = self
            .state
            .selected_serial
            .clone()
            .ok_or_else(|| self.state.t("device.none").to_string())?;
        let client = self
            .adb
            .as_ref()
            .ok_or_else(|| "ADB binary not available".to_string())?;

        let mut results = Vec::new();
        for id in package_ids {
            let res = client.enable_user(&serial, id);
            self.state.push_log(format!(
                "{} enable {} => {}",
                if res.success { "OK" } else { "ERR" },
                res.package_id,
                res.message
            ));
            results.push(res);
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cleandro_core::models::PackageEntry;
    use cleandro_rules::SafetyProfile;

    #[test]
    fn reclassify_drops_locked_selections_when_switching_to_elderly_profile() {
        let mut state = AppState::new();
        state.packages = vec![PackageEntry {
            id: "com.hiya.star".to_string(),
            is_system: true,
            is_enabled: true,
            has_overlay_permission: false,
            meta: None,
        }];
        let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("data")
            .join("bloatware");
        let engine = RuleEngine::load_from_dir(&rules_dir).unwrap();

        state.profile = SafetyProfile::Balanced;
        state.reclassify(&engine);
        state.selected_packages.insert("com.hiya.star".to_string());
        assert!(state.selected_packages.contains("com.hiya.star"));

        state.profile = SafetyProfile::ElderlyBanking;
        state.reclassify(&engine);
        assert!(
            !state.selected_packages.contains("com.hiya.star"),
            "elderly profile must auto-drop locked safety packages"
        );
    }
}
