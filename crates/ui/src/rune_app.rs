//! Native GPU-rendered desktop UI powered by Rune (`anomalyco/rune`).
//! Enable with: `cargo run -p cleandro-ui --features rune-ui` (requires Rust 1.99+).

use crate::controller::Controller;
use crate::state::{AppState, Screen};
use crate::theme::{Radii, Spacing, ThemeMode};
use cleandro_i18n::Language;
use rune::tok::{motion, type_};
use rune::{AppSpec, Color, Cx, El, col, el, row, text};
use std::path::Path;

struct RuneHost {
    ctrl: Controller,
}

impl RuneHost {
    fn new() -> Self {
        let mut ctrl = Controller::new(Path::new("data/bloatware"));
        ctrl.refresh_devices();
        let _ = ctrl.scan_selected_device();
        Self { ctrl }
    }
}

fn to_color(rgb: crate::theme::tokens::Rgb) -> Color {
    Color::srgb(rgb.0)
}

fn sidebar(s: &AppState) -> El {
    let p = s.theme.palette();
    let mut nav = col()
        .w(Spacing::SIDEBAR_WIDTH)
        .h_full()
        .gap(Spacing::SM)
        .padding(Spacing::LG)
        .fill(to_color(p.surface));

    nav = nav.child(
        col()
            .gap(Spacing::XS)
            .child(
                text(s.t("app.name"))
                    .font(type_::TITLE)
                    .color(to_color(p.text_primary)),
            )
            .child(
                text(s.t("app.tagline"))
                    .font(type_::LABEL)
                    .color(to_color(p.text_secondary)),
            ),
    );

    for screen in Screen::ALL {
        let active = s.screen == screen;
        let btn = el()
            .key(screen.i18n_key())
            .role("button")
            .label(s.t(screen.i18n_key()))
            .focusable(true)
            .padding(Spacing::MD)
            .radius(Radii::MD)
            .fill(if active {
                to_color(p.accent_soft)
            } else {
                to_color(p.surface)
            })
            .motion(motion::SNAPPY)
            .on_press(move |host: &mut RuneHost| {
                host.ctrl.state.screen = screen;
            })
            .child(text(s.t(screen.i18n_key())).color(if active {
                to_color(p.accent)
            } else {
                to_color(p.text_primary)
            }));
        nav = nav.child(btn);
    }

    nav
}

fn screen_body(s: &AppState) -> El {
    let p = s.theme.palette();
    let (safe, opt, caution, critical) = s.risk_counts();
    let summary = match s.screen {
        Screen::Dashboard => match &s.health {
            Some(h) => format!(
                "{}: {}% | {}: {:.2} GB",
                s.t("metric.storage"),
                h.storage.used_pct,
                s.t("metric.ram"),
                h.memory.available_kb as f64 / 1_048_576.0
            ),
            None => s.t("device.none").to_string(),
        },
        Screen::Bloatware => {
            format!("Safe: {safe} | Optional: {opt} | Caution: {caution} | Critical: {critical}")
        }
        Screen::Security => {
            let overlays = s
                .packages
                .iter()
                .filter(|pkg| !pkg.is_system && pkg.has_overlay_permission)
                .count();
            format!("Overlay apps: {overlays}")
        }
        Screen::Backups => s.t("action.backup_first").to_string(),
        Screen::Logs => s.logs.last().cloned().unwrap_or_default(),
        Screen::Settings => format!("{}: {}", s.t("settings.adb_source"), s.adb_source_label),
    };

    col()
        .w_full()
        .h_full()
        .gap(Spacing::LG)
        .padding(Spacing::XL)
        .fill(to_color(p.bg))
        .child(
            el().w_full()
                .padding(Spacing::LG)
                .radius(Radii::LG)
                .fill(to_color(p.surface))
                .child(text(summary).color(to_color(p.text_primary))),
        )
}

fn view(host: &RuneHost, _: &mut Cx<RuneHost>) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();

    let refresh_btn = el()
        .key("refresh")
        .role("button")
        .label("Refresh")
        .focusable(true)
        .padding(Spacing::SM)
        .radius(Radii::MD)
        .fill(to_color(p.accent_soft))
        .on_press(|h: &mut RuneHost| {
            h.ctrl.refresh_devices();
            let _ = h.ctrl.scan_selected_device();
        })
        .child(text(s.t("device.refresh")).color(to_color(p.accent)));

    let theme_btn = el()
        .key("toggle-theme")
        .role("button")
        .label("Toggle Theme")
        .focusable(true)
        .padding(Spacing::SM)
        .radius(Radii::MD)
        .fill(to_color(p.surface_elevated))
        .on_press(|h: &mut RuneHost| h.ctrl.state.theme = h.ctrl.state.theme.toggle())
        .child(
            text(match s.theme {
                ThemeMode::Dark => s.t("theme.dark"),
                ThemeMode::Light => s.t("theme.light"),
            })
            .color(to_color(p.text_primary)),
        );

    let lang_btn = el()
        .key("cycle-lang")
        .role("button")
        .label("Cycle Language")
        .focusable(true)
        .padding(Spacing::SM)
        .radius(Radii::MD)
        .fill(to_color(p.surface_elevated))
        .on_press(|h: &mut RuneHost| {
            let idx = Language::ALL
                .iter()
                .position(|&l| l == h.ctrl.state.language)
                .unwrap_or(0);
            h.ctrl.state.language = Language::ALL[(idx + 1) % Language::ALL.len()];
        })
        .child(text(s.language.display_name()).color(to_color(p.text_primary)));

    let top_bar = row()
        .w_full()
        .gap(Spacing::MD)
        .padding(Spacing::LG)
        .fill(to_color(p.surface))
        .child(
            text(s.t(s.screen.i18n_key()))
                .font(type_::TITLE)
                .color(to_color(p.text_primary)),
        )
        .child(refresh_btn)
        .child(theme_btn)
        .child(lang_btn);

    let main_col = col().w_full().h_full().child(top_bar).child(screen_body(s));
    row().w_full().h_full().child(sidebar(s)).child(main_col)
}

pub fn run() {
    rune::run(AppSpec::new(
        "Cleandro",
        (1180.0, 760.0),
        RuneHost::new,
        view,
    ));
}
