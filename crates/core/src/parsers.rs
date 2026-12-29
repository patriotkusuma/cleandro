use crate::models::{
    BatteryInfo, ConnectedDevice, CpuLoad, DeviceProfile, DeviceState, DiskBreakdown, MemoryInfo,
    PackageMeta, StorageInfo, ThermalInfo,
};

/// Parses output of `adb devices -l`.
pub fn parse_adb_devices(raw: &str) -> Vec<ConnectedDevice> {
    let mut devices = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("List of devices") || trimmed.starts_with('*')
        {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(state_str) = parts.next() else {
            continue;
        };

        let state = match state_str {
            "device" => DeviceState::Device,
            "unauthorized" => DeviceState::Unauthorized,
            "offline" => DeviceState::Offline,
            "authorizing" => DeviceState::Authorizing,
            "recovery" => DeviceState::Recovery,
            _ => DeviceState::Unknown,
        };

        let mut model = None;
        let mut product = None;
        let mut device = None;
        for kv in parts {
            if let Some(v) = kv.strip_prefix("model:") {
                model = Some(v.to_string());
            } else if let Some(v) = kv.strip_prefix("product:") {
                product = Some(v.to_string());
            } else if let Some(v) = kv.strip_prefix("device:") {
                device = Some(v.to_string());
            }
        }

        devices.push(ConnectedDevice {
            serial: serial.to_string(),
            state,
            model,
            product,
            device,
        });
    }
    devices
}

/// Parses key=value device identity output.
pub fn parse_device_profile(serial: &str, raw: &str) -> DeviceProfile {
    let mut p = DeviceProfile {
        serial: serial.to_string(),
        ..Default::default()
    };
    for line in raw.lines() {
        if let Some((k, v)) = line.trim().split_once('=') {
            let val = v.trim();
            match k.trim() {
                "manufacturer" => p.manufacturer = val.to_string(),
                "model" => p.model = val.to_string(),
                "device" => p.device = val.to_string(),
                "release" => p.android_version = val.to_string(),
                "sdk" => p.sdk = val.parse().unwrap_or(0),
                "oneui" if !val.is_empty() => p.one_ui_version = Some(val.to_string()),
                "sales_code" if !val.is_empty() => p.sales_code = Some(val.to_string()),
                "build_id" => p.build_id = val.to_string(),
                _ => {}
            }
        }
    }
    p
}

/// Extracts number of uptime days from `uptime` output (e.g. `up 9 days, 19:00`).
pub fn parse_uptime_days(raw: &str) -> Option<u32> {
    let lower = raw.to_lowercase();
    let idx = lower.find("up ")?;
    let rest = &lower[idx + 3..];
    let mut tokens = rest.split_whitespace();
    let first = tokens.next()?;
    let second = tokens.next().unwrap_or_default();
    if second.starts_with("day") {
        first.parse().ok()
    } else {
        Some(0)
    }
}

/// Parses `/proc/loadavg` (first 3 floats).
pub fn parse_loadavg(raw: &str) -> CpuLoad {
    let mut parts = raw.split_whitespace();
    CpuLoad {
        load_1m: parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
        load_5m: parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
        load_15m: parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
    }
}

/// Parses `/proc/meminfo` (values in KiB).
pub fn parse_meminfo(raw: &str) -> MemoryInfo {
    let mut info = MemoryInfo::default();
    for line in raw.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let kb: u64 = rest
            .split_whitespace()
            .next()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        match key.trim() {
            "MemTotal" => info.total_kb = kb,
            "MemFree" => info.free_kb = kb,
            "MemAvailable" => info.available_kb = kb,
            "Cached" => info.cached_kb = kb,
            "SwapTotal" => info.swap_total_kb = kb,
            "SwapFree" => info.swap_free_kb = kb,
            _ => {}
        }
    }
    info
}

/// Parses `df -k /data` into byte counts.
pub fn parse_df_k(raw: &str) -> StorageInfo {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Filesystem") {
            continue;
        }
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        if cols.len() >= 5 {
            let total_kb: u64 = cols[1].parse().unwrap_or(0);
            let used_kb: u64 = cols[2].parse().unwrap_or(0);
            let free_kb: u64 = cols[3].parse().unwrap_or(0);
            let pct_str = cols[4].trim_end_matches('%');
            let used_pct: u8 = pct_str.parse().unwrap_or(0);
            return StorageInfo {
                total_bytes: total_kb.saturating_mul(1024),
                used_bytes: used_kb.saturating_mul(1024),
                free_bytes: free_kb.saturating_mul(1024),
                used_pct,
            };
        }
    }
    StorageInfo::default()
}

/// Parses category byte totals from `dumpsys diskstats`.
pub fn parse_diskstats(raw: &str) -> DiskBreakdown {
    let mut out = DiskBreakdown::default();
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Data-Free:") {
            // Format: Data-Free: 12708240K / 235415532K total = 5% free
            let nums: Vec<u64> = rest
                .split_whitespace()
                .filter_map(|t| t.strip_suffix('K').and_then(|n| n.parse::<u64>().ok()))
                .collect();
            if nums.len() >= 2 {
                out.data_free_bytes = nums[0].saturating_mul(1024);
                out.data_total_bytes = nums[1].saturating_mul(1024);
            }
        } else if let Some(v) = parse_bytes_line(trimmed, "Photos Size:") {
            out.photos_bytes = v;
        } else if let Some(v) = parse_bytes_line(trimmed, "Videos Size:") {
            out.videos_bytes = v;
        } else if let Some(v) = parse_bytes_line(trimmed, "Audio Size:") {
            out.audio_bytes = v;
        } else if let Some(v) = parse_bytes_line(trimmed, "Downloads Size:") {
            out.downloads_bytes = v;
        } else if let Some(v) = parse_bytes_line(trimmed, "System Size:") {
            out.system_bytes = v;
        } else if let Some(v) = parse_bytes_line(trimmed, "Other Size:") {
            out.other_bytes = v;
        }
    }
    out
}

fn parse_bytes_line(line: &str, prefix: &str) -> Option<u64> {
    line.strip_prefix(prefix)?.trim().parse::<u64>().ok()
}

/// Parses `dumpsys battery` (stops before historical log lines).
pub fn parse_battery(raw: &str) -> BatteryInfo {
    let mut info = BatteryInfo::default();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.contains("ACTION_BATTERY_CHANGED") {
            break;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let val = v.trim();
        match k.trim() {
            "level" => info.level_pct = val.parse().unwrap_or(0),
            "temperature" => {
                let raw_t: f32 = val.parse().unwrap_or(0.0);
                info.temperature_c = raw_t / 10.0;
            }
            "voltage" => info.voltage_mv = val.parse().unwrap_or(0),
            "health" => info.health_code = val.parse().unwrap_or(0),
            "status" => info.status_code = val.parse().unwrap_or(0),
            "AC powered" => info.ac_powered = val.eq_ignore_ascii_case("true"),
            "USB powered" => info.usb_powered = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }
    info
}

/// Parses `dumpsys thermalservice` status & latest AP/BAT/SKIN temperatures.
pub fn parse_thermal(raw: &str) -> ThermalInfo {
    let mut info = ThermalInfo::default();
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Thermal Status:") {
            info.status_code = rest.trim().parse().unwrap_or(0);
        } else if trimmed.starts_with("Temperature{") {
            let val = extract_brace_field(trimmed, "mValue=").and_then(|s| s.parse::<f32>().ok());
            let name = extract_brace_field(trimmed, "mName=");
            if let (Some(v), Some(n)) = (val, name) {
                match n {
                    "AP" => info.ap_c = Some(v),
                    "BAT" => info.battery_c = Some(v),
                    "SKIN" => info.skin_c = Some(v),
                    _ => {}
                }
            }
        }
    }
    info
}

fn extract_brace_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let start = line.find(key)? + key.len();
    let rest = &line[start..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    Some(rest[..end].trim())
}

/// Parses `pm list packages` output lines (`package:com.example`).
pub fn parse_package_list(raw: &str) -> Vec<String> {
    raw.lines()
        .filter_map(|line| line.trim().strip_prefix("package:").map(str::to_string))
        .collect()
}

/// Parses `cmd appops query-op SYSTEM_ALERT_WINDOW allow`.
pub fn parse_overlay_ops(raw: &str) -> Vec<String> {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.contains('.'))
        .map(str::to_string)
        .collect()
}

/// Parses colon-separated component lists returned by
/// `settings get secure enabled_accessibility_services` or
/// `settings get secure enabled_notification_listeners`.
pub fn parse_component_list(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        return Vec::new();
    }
    trimmed
        .split(':')
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.contains('.'))
        .map(str::to_string)
        .collect()
}

/// Parses `du -sk` output lines (`<kb>\t<path>`) sorted descending by size.
pub fn parse_du_sk(raw: &str) -> Vec<crate::models::FolderSize> {
    let mut items = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(kb_str) = parts.next() else {
            continue;
        };
        let Some(path) = parts.next() else {
            continue;
        };
        if let Ok(kb) = kb_str.parse::<u64>() {
            items.push(crate::models::FolderSize {
                path: path.to_string(),
                size_bytes: kb.saturating_mul(1024),
            });
        }
    }
    items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    items
}

/// Parses active Device Admin package/component entries from `dumpsys device_policy`.
pub fn parse_device_admins(raw: &str) -> Vec<String> {
    let mut admins = Vec::new();
    let mut in_admin_section = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Enabled Device Admins") {
            in_admin_section = true;
            continue;
        }
        if in_admin_section {
            if trimmed.is_empty() {
                break;
            }
            if let Some(pkg) = trimmed
                .split_whitespace()
                .next()
                .filter(|s| s.contains('.') && s.contains('/'))
            {
                admins.push(pkg.trim_end_matches(':').to_string());
            }
        }
    }
    admins
}

/// Parses key metadata from `dumpsys package <id>`.
pub fn parse_package_dump(package_id: &str, raw: &str) -> PackageMeta {
    let mut meta = PackageMeta {
        id: package_id.to_string(),
        ..Default::default()
    };
    for line in raw.lines() {
        let trimmed = line.trim();
        if meta.version_name.is_none()
            && let Some(v) = trimmed.strip_prefix("versionName=")
        {
            meta.version_name = Some(v.to_string());
        } else if meta.installer.is_none()
            && let Some(v) = trimmed.strip_prefix("installerPackageName=")
        {
            if v != "null" && !v.is_empty() {
                meta.installer = Some(v.to_string());
            }
        } else if meta.code_path.is_none()
            && let Some(v) = trimmed.strip_prefix("codePath=")
        {
            meta.code_path = Some(v.to_string());
        } else if meta.first_install_time.is_none()
            && let Some(v) = trimmed.strip_prefix("firstInstallTime=")
            && !v.starts_with("1970-01-01")
        {
            meta.first_install_time = Some(v.to_string());
        }
    }
    meta
}
