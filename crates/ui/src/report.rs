//! Generates shareable Markdown and JSON health & security reports.

#![allow(dead_code)]

use crate::controller::Controller;
use cleandro_rules::RiskLevel;
use std::fs;
use std::path::{Path, PathBuf};

fn fmt_gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
}

/// Renders a Markdown health, bloatware, and security summary for the active device.
pub fn render_markdown(ctrl: &Controller) -> String {
    let mut out = String::new();
    let title = match &ctrl.state.device_profile {
        Some(p) => format!("{} {} ({})", p.manufacturer, p.model, p.serial),
        None => "Unknown Android Device".to_string(),
    };
    out.push_str(&format!("# Cleandro Report — {title}\n\n"));

    if let Some(p) = &ctrl.state.device_profile {
        out.push_str(&format!(
            "- **Android:** {} (SDK {})\n- **One UI:** {}\n- **Region / CSC:** {}\n- **Build:** `{}`\n\n",
            p.android_version,
            p.sdk,
            p.one_ui_version.as_deref().unwrap_or("-"),
            p.sales_code.as_deref().unwrap_or("-"),
            p.build_id
        ));
    }

    if let Some(h) = &ctrl.state.health {
        out.push_str("## Health Snapshot\n\n");
        out.push_str("| Metric | Value |\n| --- | --- |\n");
        out.push_str(&format!(
            "| RAM Available | {:.2} GB / {:.2} GB |\n",
            h.memory.available_kb as f64 / 1_048_576.0,
            h.memory.total_kb as f64 / 1_048_576.0
        ));
        out.push_str(&format!(
            "| Swap Used | {:.2} GB / {:.2} GB |\n",
            h.memory.swap_used_kb() as f64 / 1_048_576.0,
            h.memory.swap_total_kb as f64 / 1_048_576.0
        ));
        out.push_str(&format!(
            "| CPU Load | {:.2} / {:.2} / {:.2} |\n",
            h.cpu_load.load_1m, h.cpu_load.load_5m, h.cpu_load.load_15m
        ));
        out.push_str(&format!("| Uptime | `{}` |\n", h.uptime_raw));
        out.push_str(&format!(
            "| Storage | {} / {} ({}%) |\n",
            fmt_gb(h.storage.used_bytes),
            fmt_gb(h.storage.total_bytes),
            h.storage.used_pct
        ));
        out.push_str(&format!(
            "| Disk Breakdown | Video {} · Photos {} · System {} · Other {} |\n",
            fmt_gb(h.disk_breakdown.videos_bytes),
            fmt_gb(h.disk_breakdown.photos_bytes),
            fmt_gb(h.disk_breakdown.system_bytes),
            fmt_gb(h.disk_breakdown.other_bytes)
        ));
        out.push_str(&format!(
            "| Battery | {}% ({}, {:.1} °C) |\n",
            h.battery.level_pct,
            h.battery.health_label(),
            h.battery.temperature_c
        ));
        out.push_str(&format!(
            "| Thermal Status | {} |\n\n",
            h.thermal.status_code
        ));
    }

    let (safe, opt, caution, critical) = ctrl.state.risk_counts();
    out.push_str("## Package Classification Summary\n\n");
    out.push_str(&format!(
        "- **Total:** {}\n- **Safe:** {safe}\n- **Optional:** {opt}\n- **Caution:** {caution}\n- **Critical / Locked:** {critical}\n\n",
        ctrl.state.classifications.len()
    ));

    let safe_enabled: Vec<_> = ctrl
        .state
        .classifications
        .iter()
        .zip(ctrl.state.packages.iter())
        .filter(|(c, p)| p.is_enabled && c.risk == RiskLevel::Safe && !c.locked)
        .map(|(c, _)| c)
        .collect();
    if !safe_enabled.is_empty() {
        out.push_str("### Safe Bloatware Currently Enabled\n\n");
        for c in safe_enabled {
            out.push_str(&format!(
                "- `{}` — **{}**: {}\n",
                c.package_id, c.label, c.summary
            ));
        }
        out.push('\n');
    }

    let overlays: Vec<_> = ctrl
        .state
        .packages
        .iter()
        .filter(|p| !p.is_system && p.has_overlay_permission)
        .collect();
    out.push_str("## Security Audit\n\n");
    out.push_str(&format!(
        "### User Apps with Overlay Permission (`SYSTEM_ALERT_WINDOW`): {}\n\n",
        overlays.len()
    ));
    for p in overlays {
        out.push_str(&format!("- `{}`\n", p.id));
    }
    out
}

/// Saves a Markdown report to `output_dir` and returns the written path.
pub fn save_markdown_report(ctrl: &Controller, output_dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(output_dir).map_err(|e| e.to_string())?;
    let serial = ctrl
        .state
        .device_profile
        .as_ref()
        .map(|p| p.serial.as_str())
        .unwrap_or("device");
    let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let path = output_dir.join(format!("report_{serial}_{ts}.md"));
    fs::write(&path, render_markdown(ctrl)).map_err(|e| e.to_string())?;
    Ok(path)
}
