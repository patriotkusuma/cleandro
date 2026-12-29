use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Connection state reported by `adb devices -l`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceState {
    Device,
    Unauthorized,
    Offline,
    Authorizing,
    Recovery,
    Unknown,
}

/// Basic entry returned by `adb devices -l`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectedDevice {
    pub serial: String,
    pub state: DeviceState,
    pub model: Option<String>,
    pub product: Option<String>,
    pub device: Option<String>,
}

/// Static device identity properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub serial: String,
    pub manufacturer: String,
    pub model: String,
    pub device: String,
    pub android_version: String,
    pub sdk: u32,
    pub one_ui_version: Option<String>,
    pub sales_code: Option<String>,
    pub build_id: String,
}

/// Memory & swap metrics parsed from `/proc/meminfo` (in KiB).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_kb: u64,
    pub free_kb: u64,
    pub available_kb: u64,
    pub cached_kb: u64,
    pub swap_total_kb: u64,
    pub swap_free_kb: u64,
}

impl MemoryInfo {
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }

    pub fn swap_used_kb(&self) -> u64 {
        self.swap_total_kb.saturating_sub(self.swap_free_kb)
    }

    pub fn available_pct(&self) -> f32 {
        if self.total_kb == 0 {
            0.0
        } else {
            (self.available_kb as f64 / self.total_kb as f64 * 100.0) as f32
        }
    }
}

/// Parsed CPU load average from `/proc/loadavg`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CpuLoad {
    pub load_1m: f32,
    pub load_5m: f32,
    pub load_15m: f32,
}

/// High-level storage summary parsed from `df -k /data` or `df -h /data`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageInfo {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub used_pct: u8,
}

/// Category breakdown parsed from `dumpsys diskstats` (in bytes).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskBreakdown {
    pub data_free_bytes: u64,
    pub data_total_bytes: u64,
    pub photos_bytes: u64,
    pub videos_bytes: u64,
    pub audio_bytes: u64,
    pub downloads_bytes: u64,
    pub system_bytes: u64,
    pub other_bytes: u64,
}

/// Battery health snapshot parsed from `dumpsys battery`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub level_pct: u8,
    /// Temperature in Celsius (converted from tenths of a degree).
    pub temperature_c: f32,
    pub voltage_mv: u32,
    pub health_code: u8,
    pub status_code: u8,
    pub ac_powered: bool,
    pub usb_powered: bool,
}

impl BatteryInfo {
    pub fn health_label(&self) -> &'static str {
        match self.health_code {
            2 => "good",
            3 => "overheat",
            4 => "dead",
            5 => "over_voltage",
            6 => "unspecified_failure",
            7 => "cold",
            _ => "unknown",
        }
    }
}

/// Thermal summary parsed from `dumpsys thermalservice`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ThermalInfo {
    pub status_code: u8,
    pub ap_c: Option<f32>,
    pub battery_c: Option<f32>,
    pub skin_c: Option<f32>,
}

/// Combined real-time device health snapshot.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HealthSnapshot {
    pub uptime_raw: String,
    pub uptime_days: Option<u32>,
    pub cpu_load: CpuLoad,
    pub memory: MemoryInfo,
    pub storage: StorageInfo,
    pub disk_breakdown: DiskBreakdown,
    pub battery: BatteryInfo,
    pub thermal: ThermalInfo,
}

/// Installation details parsed from `dumpsys package <id>`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageMeta {
    pub id: String,
    pub version_name: Option<String>,
    pub installer: Option<String>,
    pub code_path: Option<String>,
    pub first_install_time: Option<String>,
}

impl PackageMeta {
    pub fn is_sideloaded(&self) -> bool {
        matches!(
            self.installer.as_deref(),
            Some("com.google.android.packageinstaller")
                | Some("com.android.packageinstaller")
                | Some("com.miui.packageinstaller")
        )
    }

    pub fn is_regional_preload(&self) -> bool {
        let path = self.code_path.as_deref().unwrap_or_default();
        path.starts_with("/prism/")
            || path.starts_with("/preload/")
            || path.starts_with("/cust/")
            || matches!(
                self.installer.as_deref(),
                Some("com.samsung.android.app.omcagent")
                    | Some("com.aura.oobe.samsung.gl")
                    | Some("com.android.autoinstalls.config.samsung")
            )
    }
}

/// Combined state for a single installed Android package (user 0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageEntry {
    pub id: String,
    pub is_system: bool,
    pub is_enabled: bool,
    pub has_overlay_permission: bool,
    pub meta: Option<PackageMeta>,
}

/// Result of executing a package state change over ADB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageActionResult {
    pub package_id: String,
    pub action: String,
    pub success: bool,
    pub message: String,
}

/// Backup snapshot saved automatically before modifying packages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub created_at: DateTime<Utc>,
    pub serial: String,
    pub model: String,
    pub system_packages: Vec<String>,
    pub user_packages: Vec<String>,
    pub disabled_packages: Vec<String>,
}

/// Deep banking-oriented security audit collected via ADB settings & dumpsys.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityAudit {
    /// Apps granted `SYSTEM_ALERT_WINDOW` (draw over other apps).
    pub overlay_apps: Vec<String>,
    /// Enabled Accessibility services (high-risk vector for banking trojans).
    pub accessibility_services: Vec<String>,
    /// Enabled Notification Listeners (can read incoming OTP messages).
    pub notification_listeners: Vec<String>,
    /// Active Device Admin receivers (`dumpsys device_policy`).
    pub device_admins: Vec<String>,
}

/// Directory size entry returned by scanning `/sdcard/` folders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderSize {
    pub path: String,
    pub size_bytes: u64,
}
