//! Cleandro desktop application entry point.
//!
//! Default build runs a fast diagnostic CLI summary.
//! Build with `--features rune-ui` to launch the native GPU window powered by Rune.

#[cfg(feature = "rune-ui")]
mod rune_app;
mod state;
mod theme;

use cleandro_core::{AdbClient, AdbLocator, DeviceState};
use cleandro_rules::RuleEngine;
use state::AppState;
use std::path::Path;

fn main() {
    #[cfg(feature = "rune-ui")]
    {
        rune_app::run();
        return;
    }

    #[cfg(not(feature = "rune-ui"))]
    run_cli_summary();
}

#[cfg(not(feature = "rune-ui"))]
fn run_cli_summary() {
    let mut app = AppState::new();
    println!(
        "{} v{} — {}",
        app.t("app.name"),
        env!("CARGO_PKG_VERSION"),
        app.t("app.tagline")
    );

    match AdbLocator::resolve(None) {
        Ok(src) => {
            app.adb_source_label = src.path().display().to_string();
            println!("{}: {}", app.t("settings.adb_source"), app.adb_source_label);
            if let Ok(client) = AdbClient::from_locator(None)
                && let Ok(devices) = client.list_devices()
            {
                if devices.is_empty() {
                    println!("{}", app.t("device.none"));
                } else {
                    for d in &devices {
                        let status = match d.state {
                            DeviceState::Device => "ready",
                            DeviceState::Unauthorized => app.t("device.unauthorized"),
                            _ => "other",
                        };
                        println!(
                            "  - {} ({}) [{}]",
                            d.serial,
                            d.model.as_deref().unwrap_or("unknown"),
                            status
                        );
                    }
                }
            }
        }
        Err(err) => {
            eprintln!("{err}");
        }
    }

    let rules_dir = Path::new("data/bloatware");
    if rules_dir.is_dir()
        && let Ok(engine) = RuleEngine::load_from_dir(rules_dir)
    {
        println!("Loaded {} bloatware rules.", engine.len());
    }
}
