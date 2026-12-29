//! Command-line interface exposing the full MVP workflow on any supported Rust toolchain.

#![allow(dead_code)]

use crate::controller::Controller;
use cleandro_core::models::DeviceState;
use cleandro_i18n::Language;
use cleandro_rules::{RiskLevel, SafetyProfile};
use std::path::Path;

fn parse_profile(s: &str) -> SafetyProfile {
    match s {
        "balanced" => SafetyProfile::Balanced,
        "aggressive" => SafetyProfile::Aggressive,
        _ => SafetyProfile::ElderlyBanking,
    }
}

fn parse_lang(s: &str) -> Language {
    match s {
        "en" => Language::En,
        "ms" => Language::Ms,
        "zh" => Language::Zh,
        "es" => Language::Es,
        _ => Language::Id,
    }
}

fn format_gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
}

pub fn run_cli(args: &[String]) {
    let rules_dir = Path::new("data/bloatware");
    let backup_dir = Path::new("backups");
    let mut ctrl = Controller::new(rules_dir);

    let mut idx = 1;
    let cmd = args.get(idx).map(String::as_str).unwrap_or("status");
    idx += 1;

    let mut pkg_args = Vec::new();
    while idx < args.len() {
        match args[idx].as_str() {
            "--profile" if idx + 1 < args.len() => {
                ctrl.state.profile = parse_profile(&args[idx + 1]);
                idx += 2;
            }
            "--lang" if idx + 1 < args.len() => {
                ctrl.state.language = parse_lang(&args[idx + 1]);
                idx += 2;
            }
            other => {
                pkg_args.push(other.to_string());
                idx += 1;
            }
        }
    }

    println!(
        "{} v{} — {}",
        ctrl.state.t("app.name"),
        env!("CARGO_PKG_VERSION"),
        ctrl.state.t("app.tagline")
    );
    println!(
        "{}: {}",
        ctrl.state.t("settings.adb_source"),
        ctrl.state.adb_source_label
    );
    println!("Loaded rules: {}", ctrl.rules.len());

    ctrl.refresh_devices();
    if ctrl.state.devices.is_empty() {
        println!("{}", ctrl.state.t("device.none"));
        return;
    }

    for d in &ctrl.state.devices {
        let state_str = match d.state {
            DeviceState::Device => "ready",
            DeviceState::Unauthorized => ctrl.state.t("device.unauthorized"),
            _ => "other",
        };
        println!(
            "Device: {} ({}) [{}]",
            d.serial,
            d.model.as_deref().unwrap_or("unknown"),
            state_str
        );
    }

    match cmd {
        "status" => {}
        "scan" => match ctrl.scan_selected_device() {
            Ok(()) => print_scan_report(&ctrl),
            Err(err) => eprintln!("Scan error: {err}"),
        },
        "backup" => match ctrl
            .scan_selected_device()
            .and_then(|()| ctrl.create_backup(backup_dir))
        {
            Ok(path) => println!("Backup saved to: {path}"),
            Err(err) => eprintln!("Backup error: {err}"),
        },
        "disable" => {
            if pkg_args.is_empty() {
                eprintln!(
                    "Usage: cleandro disable <package_id...> [--profile elderly_banking|balanced|aggressive]"
                );
                return;
            }
            match ctrl
                .scan_selected_device()
                .and_then(|()| ctrl.disable_packages(&pkg_args, backup_dir))
            {
                Ok(results) => {
                    for r in results {
                        println!(
                            "  [{}] {} — {}",
                            if r.success { "OK" } else { "SKIP/ERR" },
                            r.package_id,
                            r.message
                        );
                    }
                }
                Err(err) => eprintln!("Disable error: {err}"),
            }
        }
        "enable" => {
            if pkg_args.is_empty() {
                eprintln!("Usage: cleandro enable <package_id...>");
                return;
            }
            match ctrl.enable_packages(&pkg_args) {
                Ok(results) => {
                    for r in results {
                        println!(
                            "  [{}] {} — {}",
                            if r.success { "OK" } else { "ERR" },
                            r.package_id,
                            r.message
                        );
                    }
                }
                Err(err) => eprintln!("Enable error: {err}"),
            }
        }
        other => {
            eprintln!(
                "Unknown command '{other}'. Available: status, scan, backup, disable, enable"
            );
        }
    }
}

fn print_scan_report(ctrl: &Controller) {
    if let Some(p) = &ctrl.state.device_profile {
        println!(
            "\n=== {} {} (Android {}, One UI {}, CSC {}) ===",
            p.manufacturer,
            p.model,
            p.android_version,
            p.one_ui_version.as_deref().unwrap_or("-"),
            p.sales_code.as_deref().unwrap_or("-")
        );
    }

    if let Some(h) = &ctrl.state.health {
        println!(
            "RAM      : {:.2} GB available / {:.2} GB total (Swap used {:.2} GB / {:.2} GB)",
            h.memory.available_kb as f64 / 1_048_576.0,
            h.memory.total_kb as f64 / 1_048_576.0,
            h.memory.swap_used_kb() as f64 / 1_048_576.0,
            h.memory.swap_total_kb as f64 / 1_048_576.0
        );
        println!(
            "CPU Load : {:.2} / {:.2} / {:.2} | Uptime: {}",
            h.cpu_load.load_1m, h.cpu_load.load_5m, h.cpu_load.load_15m, h.uptime_raw
        );
        println!(
            "Storage  : {} used / {} total ({}%)",
            format_gb(h.storage.used_bytes),
            format_gb(h.storage.total_bytes),
            h.storage.used_pct
        );
        println!(
            "Disk Mix : Video {} | Foto {} | Sistem {} | Other {}",
            format_gb(h.disk_breakdown.videos_bytes),
            format_gb(h.disk_breakdown.photos_bytes),
            format_gb(h.disk_breakdown.system_bytes),
            format_gb(h.disk_breakdown.other_bytes)
        );
        println!(
            "Battery  : {}% ({}, {:.1} °C) | Thermal status: {}",
            h.battery.level_pct,
            h.battery.health_label(),
            h.battery.temperature_c,
            h.thermal.status_code
        );
    }

    let warnings = ctrl.state.health_warnings();
    if !warnings.is_empty() {
        println!("\nWarnings:");
        for w in warnings {
            println!("  ! {w}");
        }
    }

    let (safe, opt, caution, critical) = ctrl.state.risk_counts();
    println!(
        "\nPackages : {} total | Safe: {} | Optional: {} | Caution: {} | Critical/Locked: {}",
        ctrl.state.classifications.len(),
        safe,
        opt,
        caution,
        critical
    );

    let safe_enabled: Vec<_> = ctrl
        .state
        .classifications
        .iter()
        .zip(ctrl.state.packages.iter())
        .filter(|(c, p)| p.is_enabled && c.risk == RiskLevel::Safe && !c.locked)
        .map(|(c, _)| c)
        .collect();
    println!("Safe bloatware currently ENABLED ({}):", safe_enabled.len());
    for c in safe_enabled.iter().take(15) {
        println!("  - {} ({})", c.package_id, c.label);
    }
    if safe_enabled.len() > 15 {
        println!("  ... and {} more", safe_enabled.len() - 15);
    }

    let overlays: Vec<_> = ctrl
        .state
        .packages
        .iter()
        .filter(|p| !p.is_system && p.has_overlay_permission)
        .collect();
    println!(
        "User apps with SYSTEM_ALERT_WINDOW overlay: {}",
        overlays.len()
    );
}
