use crate::error::{CoreError, Result};
use crate::models::{
    ConnectedDevice, DeviceProfile, FolderSize, HealthSnapshot, PackageActionResult, PackageEntry,
    PackageMeta, SecurityAudit,
};
use crate::parsers;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where the resolved `adb` executable came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdbSource {
    Custom(PathBuf),
    Bundled(PathBuf),
    SystemPath(PathBuf),
}

impl AdbSource {
    pub fn path(&self) -> &Path {
        match self {
            AdbSource::Custom(p) | AdbSource::Bundled(p) | AdbSource::SystemPath(p) => p,
        }
    }
}

/// Resolves an `adb` binary using the documented fallback order:
/// 1. User-specified custom path
/// 2. Bundled `./platform-tools/adb(.exe)` next to the executable or working directory
/// 3. `adb` available in the system `PATH`
pub struct AdbLocator;

impl AdbLocator {
    #[cfg(windows)]
    const BIN_NAME: &'static str = "adb.exe";
    #[cfg(not(windows))]
    const BIN_NAME: &'static str = "adb";

    pub fn resolve(custom_path: Option<&Path>) -> Result<AdbSource> {
        if let Some(p) = custom_path
            && p.is_file()
        {
            return Ok(AdbSource::Custom(p.to_path_buf()));
        }

        for candidate in Self::bundled_candidates() {
            if candidate.is_file() {
                return Ok(AdbSource::Bundled(candidate));
            }
        }

        if let Some(found) = Self::find_in_path() {
            return Ok(AdbSource::SystemPath(found));
        }

        Err(CoreError::AdbNotFound)
    }

    pub fn bundled_candidates() -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            out.push(dir.join("platform-tools").join(Self::BIN_NAME));
        }
        if let Ok(cwd) = std::env::current_dir() {
            let p = cwd.join("platform-tools").join(Self::BIN_NAME);
            if !out.contains(&p) {
                out.push(p);
            }
        }
        out
    }

    fn find_in_path() -> Option<PathBuf> {
        let path_var = std::env::var_os("PATH")?;
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(Self::BIN_NAME);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }
}

/// Thin wrapper around the `adb` CLI.
#[derive(Debug, Clone)]
pub struct AdbClient {
    bin_path: PathBuf,
}

impl AdbClient {
    pub fn new(bin_path: PathBuf) -> Self {
        Self { bin_path }
    }

    pub fn from_locator(custom_path: Option<&Path>) -> Result<Self> {
        let source = AdbLocator::resolve(custom_path)?;
        Ok(Self::new(source.path().to_path_buf()))
    }

    pub fn bin_path(&self) -> &Path {
        &self.bin_path
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        let output = Command::new(&self.bin_path).args(args).output()?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if output.status.success() {
            Ok(stdout)
        } else {
            let msg = if stderr.trim().is_empty() {
                stdout.trim().to_string()
            } else {
                stderr.trim().to_string()
            };
            Err(CoreError::AdbCommandFailed {
                code: output.status.code(),
                message: msg,
            })
        }
    }

    pub fn shell(&self, serial: &str, cmd: &str) -> Result<String> {
        self.run(&["-s", serial, "shell", cmd])
    }

    pub fn list_devices(&self) -> Result<Vec<ConnectedDevice>> {
        let raw = self.run(&["devices", "-l"])?;
        Ok(parsers::parse_adb_devices(&raw))
    }

    pub fn device_profile(&self, serial: &str) -> Result<DeviceProfile> {
        let script = concat!(
            "echo manufacturer=$(getprop ro.product.manufacturer);",
            "echo model=$(getprop ro.product.model);",
            "echo device=$(getprop ro.product.device);",
            "echo release=$(getprop ro.build.version.release);",
            "echo sdk=$(getprop ro.build.version.sdk);",
            "echo oneui=$(getprop ro.build.version.oneui);",
            "echo sales_code=$(getprop ro.csc.sales_code);",
            "echo build_id=$(getprop ro.build.display.id)"
        );
        let raw = self.shell(serial, script)?;
        Ok(parsers::parse_device_profile(serial, &raw))
    }

    pub fn health_snapshot(&self, serial: &str) -> Result<HealthSnapshot> {
        let uptime_raw = self.shell(serial, "uptime").unwrap_or_default();
        let loadavg_raw = self.shell(serial, "cat /proc/loadavg").unwrap_or_default();
        let mem_raw = self.shell(serial, "cat /proc/meminfo").unwrap_or_default();
        let df_raw = self.shell(serial, "df -k /data").unwrap_or_default();
        let disk_raw = self.shell(serial, "dumpsys diskstats").unwrap_or_default();
        let bat_raw = self.shell(serial, "dumpsys battery").unwrap_or_default();
        let therm_raw = self
            .shell(serial, "dumpsys thermalservice")
            .unwrap_or_default();

        Ok(HealthSnapshot {
            uptime_raw: uptime_raw.trim().to_string(),
            uptime_days: parsers::parse_uptime_days(&uptime_raw),
            cpu_load: parsers::parse_loadavg(&loadavg_raw),
            memory: parsers::parse_meminfo(&mem_raw),
            storage: parsers::parse_df_k(&df_raw),
            disk_breakdown: parsers::parse_diskstats(&disk_raw),
            battery: parsers::parse_battery(&bat_raw),
            thermal: parsers::parse_thermal(&therm_raw),
        })
    }

    pub fn list_packages(&self, serial: &str) -> Result<Vec<PackageEntry>> {
        let sys_raw = self.shell(serial, "pm list packages --user 0 -s")?;
        let user_raw = self.shell(serial, "pm list packages --user 0 -3")?;
        let disabled_raw = self.shell(serial, "pm list packages --user 0 -d")?;
        let overlay_raw = self
            .shell(serial, "cmd appops query-op SYSTEM_ALERT_WINDOW allow")
            .unwrap_or_default();

        let sys_pkgs: HashSet<String> = parsers::parse_package_list(&sys_raw).into_iter().collect();
        let user_pkgs: HashSet<String> =
            parsers::parse_package_list(&user_raw).into_iter().collect();
        let disabled_pkgs: HashSet<String> = parsers::parse_package_list(&disabled_raw)
            .into_iter()
            .collect();
        let overlay_pkgs: HashSet<String> = parsers::parse_overlay_ops(&overlay_raw)
            .into_iter()
            .collect();

        let mut all_ids: Vec<String> = sys_pkgs.union(&user_pkgs).cloned().collect();
        all_ids.sort();

        Ok(all_ids
            .into_iter()
            .map(|id| PackageEntry {
                is_system: sys_pkgs.contains(&id),
                is_enabled: !disabled_pkgs.contains(&id),
                has_overlay_permission: overlay_pkgs.contains(&id),
                meta: None,
                id,
            })
            .collect())
    }

    pub fn package_meta(&self, serial: &str, package_id: &str) -> Result<PackageMeta> {
        let raw = self.shell(serial, &format!("dumpsys package {package_id}"))?;
        Ok(parsers::parse_package_dump(package_id, &raw))
    }

    pub fn disable_user(&self, serial: &str, package_id: &str) -> PackageActionResult {
        match self.shell(serial, &format!("pm disable-user --user 0 {package_id}")) {
            Ok(out) if out.contains("disabled-user") => PackageActionResult {
                package_id: package_id.to_string(),
                action: "disable".to_string(),
                success: true,
                message: out.trim().to_string(),
            },
            Ok(out) => PackageActionResult {
                package_id: package_id.to_string(),
                action: "disable".to_string(),
                success: false,
                message: out.trim().to_string(),
            },
            Err(err) => PackageActionResult {
                package_id: package_id.to_string(),
                action: "disable".to_string(),
                success: false,
                message: err.to_string(),
            },
        }
    }

    pub fn enable_user(&self, serial: &str, package_id: &str) -> PackageActionResult {
        match self.shell(serial, &format!("pm enable --user 0 {package_id}")) {
            Ok(out) if out.contains("enabled") => PackageActionResult {
                package_id: package_id.to_string(),
                action: "enable".to_string(),
                success: true,
                message: out.trim().to_string(),
            },
            Ok(out) => PackageActionResult {
                package_id: package_id.to_string(),
                action: "enable".to_string(),
                success: false,
                message: out.trim().to_string(),
            },
            Err(err) => PackageActionResult {
                package_id: package_id.to_string(),
                action: "enable".to_string(),
                success: false,
                message: err.to_string(),
            },
        }
    }

    pub fn uninstall_user(&self, serial: &str, package_id: &str) -> PackageActionResult {
        match self.shell(serial, &format!("pm uninstall --user 0 {package_id}")) {
            Ok(out) if out.contains("Success") => PackageActionResult {
                package_id: package_id.to_string(),
                action: "uninstall".to_string(),
                success: true,
                message: out.trim().to_string(),
            },
            Ok(out) => PackageActionResult {
                package_id: package_id.to_string(),
                action: "uninstall".to_string(),
                success: false,
                message: out.trim().to_string(),
            },
            Err(err) => PackageActionResult {
                package_id: package_id.to_string(),
                action: "uninstall".to_string(),
                success: false,
                message: err.to_string(),
            },
        }
    }

    /// Collects a banking-oriented security audit (overlay, accessibility, notification listeners, device admins).
    pub fn security_audit(&self, serial: &str) -> SecurityAudit {
        let overlay_raw = self
            .shell(serial, "cmd appops query-op SYSTEM_ALERT_WINDOW allow")
            .unwrap_or_default();
        let a11y_raw = self
            .shell(serial, "settings get secure enabled_accessibility_services")
            .unwrap_or_default();
        let notif_raw = self
            .shell(serial, "settings get secure enabled_notification_listeners")
            .unwrap_or_default();
        let admin_raw = self
            .shell(serial, "dumpsys device_policy")
            .unwrap_or_default();

        SecurityAudit {
            overlay_apps: parsers::parse_overlay_ops(&overlay_raw),
            accessibility_services: parsers::parse_component_list(&a11y_raw),
            notification_listeners: parsers::parse_component_list(&notif_raw),
            device_admins: parsers::parse_device_admins(&admin_raw),
        }
    }

    /// Safely trims disposable app caches via `pm trim-caches`.
    pub fn trim_caches(&self, serial: &str) -> Result<String> {
        self.shell(serial, "pm trim-caches 999999999999")
    }

    /// Reboots the connected device cleanly via `adb reboot`.
    pub fn reboot_device(&self, serial: &str) -> Result<String> {
        self.run(&["-s", serial, "reboot"])
    }

    /// Scans common top-level user media directories under `/sdcard/` using `du -sk`.
    pub fn scan_storage_folders(&self, serial: &str) -> Vec<FolderSize> {
        let cmd = concat!(
            "du -sk ",
            "/sdcard/DCIM /sdcard/Download /sdcard/Pictures /sdcard/Movies ",
            "/sdcard/Documents /sdcard/Music /sdcard/Android/media/com.whatsapp ",
            "2>/dev/null"
        );
        let raw = self.shell(serial, cmd).unwrap_or_default();
        parsers::parse_du_sk(&raw)
    }

    /// Connects to an Android device over Wireless Debugging / TCP ADB (`ip:port`).
    pub fn connect_wireless(&self, addr: &str) -> Result<String> {
        self.run(&["connect", addr])
    }

    /// Pairs with an Android device using a Wireless Debugging pairing code (`ip:port`).
    pub fn pair_wireless(&self, addr: &str, code: &str) -> Result<String> {
        self.run(&["pair", addr, code])
    }
}
