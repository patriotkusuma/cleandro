//! Native GPU-rendered desktop UI for Cleandro powered by Rune (`anomalyco/rune`).
//!
//! Run with:
//! `cargo run -p cleandro-ui --features rune-ui` (requires Rust 1.99+).

use crate::controller::Controller;
use crate::report::save_markdown_report;
use crate::state::{RiskFilter, Screen};
use crate::theme::tokens::Rgb;
use crate::theme::{Radii, Spacing, ThemeMode};
use cleandro_core::backup::load_snapshot;
use cleandro_core::models::DeviceState;
use cleandro_i18n::Language;
use cleandro_rules::{RiskLevel, SafetyProfile};
use rune::tok::motion;
use rune::{AppSpec, Color, Cx, El, ScrollSpec, TextStyle, col, el, row, text};
use std::fs;
use std::path::{Path, PathBuf};

const BACKUP_DIR: &str = "backups";
const RULES_DIR: &str = "data/bloatware";

// Typography scale tuned for high-contrast desktop readability.
const F_HERO: TextStyle = TextStyle::new(26.0, 700.0);
const F_H1: TextStyle = TextStyle::new(20.0, 700.0);
const F_H2: TextStyle = TextStyle::new(15.0, 600.0);
const F_KPI: TextStyle = TextStyle::new(22.0, 700.0);
const F_BODY: TextStyle = TextStyle::new(13.0, 400.0);
const F_BOLD: TextStyle = TextStyle::new(13.0, 600.0);
const F_LABEL: TextStyle = TextStyle::new(12.0, 500.0);
const F_BADGE: TextStyle = TextStyle::new(11.0, 600.0);
const F_MONO: TextStyle = TextStyle::new(11.5, 400.0).mono();

// Vibrant chart & semantic colors.
fn c_blue() -> Color {
    Color::srgb(0x3B82F6)
}
fn c_teal() -> Color {
    Color::srgb(0x14B8A6)
}
fn c_purple() -> Color {
    Color::srgb(0x8B5CF6)
}
fn c_amber() -> Color {
    Color::srgb(0xF59E0B)
}
fn c_green() -> Color {
    Color::srgb(0x10B981)
}
fn c_red() -> Color {
    Color::srgb(0xEF4444)
}
fn c_white() -> Color {
    Color::srgb(0xFFFFFF)
}

struct RuneHost {
    ctrl: Controller,
    backups: Vec<(PathBuf, u64)>,
    status_toast: Option<(String, bool)>,
    show_db_only: bool,
}

impl RuneHost {
    fn new() -> Self {
        let mut ctrl = Controller::new(Path::new(RULES_DIR));
        ctrl.refresh_devices();
        let _ = ctrl.scan_selected_device();
        let mut host = Self {
            ctrl,
            backups: Vec::new(),
            status_toast: None,
            show_db_only: true,
        };
        host.reload_backups();
        host
    }

    fn reload_backups(&mut self) {
        self.backups.clear();
        if let Ok(entries) = fs::read_dir(BACKUP_DIR) {
            let mut list: Vec<(PathBuf, u64)> = entries
                .filter_map(|e| e.ok())
                .map(|e| {
                    let p = e.path();
                    let size = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    (p, size)
                })
                .filter(|(p, _)| {
                    matches!(
                        p.extension().and_then(|s| s.to_str()),
                        Some("json") | Some("md")
                    )
                })
                .collect();
            list.sort_by(|a, b| b.0.cmp(&a.0));
            self.backups = list;
        }
    }

    fn refresh_all(&mut self) {
        self.ctrl.refresh_devices();
        match self.ctrl.scan_selected_device() {
            Ok(()) => self.status_toast = Some(("Perangkat berhasil dipindai.".to_string(), false)),
            Err(err) => self.status_toast = Some((err, true)),
        }
        self.reload_backups();
    }

    fn set_profile(&mut self, profile: SafetyProfile) {
        self.ctrl.state.profile = profile;
        self.ctrl.state.reclassify(&self.ctrl.rules);
        self.status_toast = Some((format!("Profil aktif: {}", profile_label(profile)), false));
    }

    fn toggle_package(&mut self, pkg_id: String, currently_enabled: bool) {
        if currently_enabled {
            match self
                .ctrl
                .disable_packages(std::slice::from_ref(&pkg_id), Path::new(BACKUP_DIR))
            {
                Ok(res) => {
                    if let Some(r) = res.first() {
                        self.status_toast = Some((
                            format!(
                                "{}: {}",
                                r.package_id,
                                if r.success {
                                    "dinonaktifkan"
                                } else {
                                    &r.message
                                }
                            ),
                            !r.success,
                        ));
                    }
                    let _ = self.ctrl.scan_selected_device();
                    self.reload_backups();
                }
                Err(err) => self.status_toast = Some((err, true)),
            }
        } else {
            match self.ctrl.enable_packages(std::slice::from_ref(&pkg_id)) {
                Ok(res) => {
                    if let Some(r) = res.first() {
                        self.status_toast = Some((
                            format!(
                                "{}: {}",
                                r.package_id,
                                if r.success { "diaktifkan" } else { &r.message }
                            ),
                            !r.success,
                        ));
                    }
                    let _ = self.ctrl.scan_selected_device();
                }
                Err(err) => self.status_toast = Some((err, true)),
            }
        }
    }

    fn make_backup(&mut self) {
        match self.ctrl.create_backup(Path::new(BACKUP_DIR)) {
            Ok(p) => {
                self.status_toast = Some((format!("Backup tersimpan: {p}"), false));
                self.reload_backups();
            }
            Err(err) => self.status_toast = Some((err, true)),
        }
    }

    fn export_report(&mut self) {
        match save_markdown_report(&self.ctrl, Path::new(BACKUP_DIR)) {
            Ok(p) => {
                self.status_toast = Some((format!("Laporan diekspor: {}", p.display()), false));
                self.reload_backups();
            }
            Err(err) => self.status_toast = Some((err, true)),
        }
    }

    fn restore_snapshot(&mut self, path: PathBuf) {
        let snap = match load_snapshot(&path) {
            Ok(s) => s,
            Err(err) => {
                self.status_toast = Some((format!("Gagal baca backup: {err}"), true));
                return;
            }
        };
        let to_enable: Vec<String> = self
            .ctrl
            .state
            .packages
            .iter()
            .filter(|p| !p.is_enabled && !snap.disabled_packages.contains(&p.id))
            .map(|p| p.id.clone())
            .collect();
        if to_enable.is_empty() {
            self.status_toast = Some(("Semua paket sudah sesuai snapshot.".to_string(), false));
            return;
        }
        match self.ctrl.enable_packages(&to_enable) {
            Ok(res) => {
                let ok_count = res.iter().filter(|r| r.success).count();
                self.status_toast = Some((
                    format!(
                        "Restore selesai: {ok_count}/{} paket diaktifkan.",
                        res.len()
                    ),
                    false,
                ));
                let _ = self.ctrl.scan_selected_device();
            }
            Err(err) => self.status_toast = Some((err, true)),
        }
    }

    fn clean_all_safe(&mut self) {
        match self.ctrl.disable_all_safe(Path::new(BACKUP_DIR)) {
            Ok(res) if res.is_empty() => {
                self.status_toast = Some((
                    "Tidak ada bloatware Aman yang masih aktif.".to_string(),
                    false,
                ));
            }
            Ok(res) => {
                let ok_count = res.iter().filter(|r| r.success).count();
                self.status_toast = Some((
                    format!(
                        "Bulk clean selesai: {ok_count}/{} paket dinonaktifkan (auto-backup tersimpan).",
                        res.len()
                    ),
                    false,
                ));
                let _ = self.ctrl.scan_selected_device();
                self.reload_backups();
            }
            Err(err) => self.status_toast = Some((err, true)),
        }
    }

    fn trim_caches(&mut self) {
        match self.ctrl.trim_caches() {
            Ok(msg) => {
                self.status_toast = Some((msg, false));
                let _ = self.ctrl.scan_selected_device();
            }
            Err(err) => self.status_toast = Some((err, true)),
        }
    }

    fn reboot_device(&mut self) {
        match self.ctrl.reboot_selected_device() {
            Ok(msg) => self.status_toast = Some((msg, false)),
            Err(err) => self.status_toast = Some((err, true)),
        }
    }

    fn select_device(&mut self, serial: String) {
        match self.ctrl.select_device(serial) {
            Ok(()) => {
                self.status_toast = Some(("Berpindah perangkat & selesai scan.".into(), false))
            }
            Err(err) => self.status_toast = Some((err, true)),
        }
    }

    fn scan_storage(&mut self) {
        match self.ctrl.scan_storage_folders() {
            Ok(n) => {
                self.status_toast = Some((format!("Selesai memindai {n} folder /sdcard/."), false))
            }
            Err(err) => self.status_toast = Some((err, true)),
        }
    }
}

fn c(rgb: Rgb) -> Color {
    Color::srgb(rgb.0)
}

fn fmt_gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
}

fn fmt_kb_gb(kb: u64) -> String {
    format!("{:.2} GB", kb as f64 / 1_048_576.0)
}

fn screen_icon(screen: Screen) -> &'static str {
    match screen {
        Screen::Dashboard => "📊",
        Screen::Bloatware => "🧹",
        Screen::Security => "🛡",
        Screen::Backups => "💾",
        Screen::Logs => "📜",
        Screen::Settings => "⚙",
    }
}

fn profile_label(p: SafetyProfile) -> &'static str {
    match p {
        SafetyProfile::ElderlyBanking => "Lansia & Bank",
        SafetyProfile::Balanced => "Seimbang",
        SafetyProfile::Aggressive => "Lanjutan",
    }
}

/// Renders a card with a crisp 1px border frame (cross-backend safe).
fn card(p: &crate::theme::ColorPalette, inner: El) -> El {
    el().w_full()
        .radius(Radii::LG)
        .fill(c(p.border))
        .padding(1.0)
        .child(
            inner
                .w_full()
                .radius(Radii::LG - 1.0)
                .fill(c(p.surface))
                .padding(Spacing::LG),
        )
}

/// Horizontal progress bar with rounded track and semantic fill color.
fn progress_bar(p: &crate::theme::ColorPalette, ratio: f32, color: Color, height: f32) -> El {
    let clamped = ratio.clamp(0.0, 1.0);
    let fill_w = if clamped <= 0.01 { 0.01 } else { clamped };
    el().w_full()
        .h(height)
        .radius(Radii::PILL)
        .fill(c(p.surface_elevated))
        .child(el().w_frac(fill_w).h_full().radius(Radii::PILL).fill(color))
}

/// Small colored pill badge.
fn badge(label: impl Into<String>, fg: Color, bg: Color) -> El {
    el().h(22.0)
        .px(8.0)
        .center()
        .radius(Radii::PILL)
        .fill(bg)
        .child(text(label.into()).font(F_BADGE).color(fg))
}

/// Interactive button with crisp background and label.
fn action_btn(
    key: &'static str,
    label: impl Into<String>,
    bg: Color,
    fg: Color,
    on_click: impl Fn(&mut RuneHost) + 'static,
) -> El {
    let lbl = label.into();
    el().key(key)
        .role("button")
        .label(lbl.clone())
        .focusable(true)
        .h(34.0)
        .px(12.0)
        .center()
        .radius(Radii::MD)
        .fill(bg)
        .motion(motion::SNAPPY)
        .on_press(on_click)
        .child(text(lbl).font(F_LABEL).color(fg))
}

/// Brand mark rendered natively inside the sidebar (matches `cleandro-mark.svg`).
fn brand_mark() -> El {
    el().size(40.0, 40.0)
        .radius(12.0)
        .center()
        .fill(c_teal())
        .child(text("✦").font(F_H1).color(c_white()))
}

fn sidebar(host: &RuneHost) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();
    let (safe, _, _, _) = s.risk_counts();
    let safe_enabled = s
        .classifications
        .iter()
        .zip(s.packages.iter())
        .filter(|(c, pkg)| pkg.is_enabled && c.risk == RiskLevel::Safe && !c.locked)
        .count();
    let overlay_count = s
        .packages
        .iter()
        .filter(|pkg| !pkg.is_system && pkg.has_overlay_permission)
        .count();

    let header = row()
        .w_full()
        .center_y()
        .gap(Spacing::MD)
        .child(brand_mark())
        .child(
            col()
                .gap(2.0)
                .child(text(s.t("app.name")).font(F_H2).color(c(p.text_primary)))
                .child(badge("v0.1.0", c(p.accent), c(p.accent_soft))),
        );

    let mut nav_items = col().w_full().gap(6.0);
    for screen in Screen::ALL {
        let active = s.screen == screen;
        let indicator = el().w(3.5).h(20.0).radius(Radii::PILL).fill(if active {
            c(p.accent)
        } else {
            Color::srgba(0)
        });

        let mut line = row()
            .w_full()
            .center_y()
            .justify_between()
            .gap(Spacing::SM)
            .child(
                row()
                    .center_y()
                    .gap(Spacing::SM)
                    .child(indicator)
                    .child(text(screen_icon(screen)).font(F_BODY))
                    .child(text(s.t(screen.i18n_key())).font(F_BOLD).color(if active {
                        c(p.accent)
                    } else {
                        c(p.text_primary)
                    })),
            );

        // Dynamic badge counts on key tabs.
        if screen == Screen::Bloatware && safe > 0 {
            line = line.child(badge(
                format!("{safe_enabled}"),
                if safe_enabled > 0 {
                    c_amber()
                } else {
                    c_green()
                },
                (if safe_enabled > 0 {
                    c_amber()
                } else {
                    c_green()
                })
                .alpha(0.16),
            ));
        } else if screen == Screen::Security && overlay_count > 0 {
            line = line.child(badge(
                format!("{overlay_count}"),
                c_red(),
                c_red().alpha(0.16),
            ));
        } else if screen == Screen::Backups && !host.backups.is_empty() {
            line = line.child(badge(
                format!("{}", host.backups.len()),
                c_blue(),
                c_blue().alpha(0.16),
            ));
        }

        let btn = el()
            .key(screen.i18n_key())
            .role("button")
            .label(s.t(screen.i18n_key()))
            .focusable(true)
            .w_full()
            .h(40.0)
            .px(Spacing::SM)
            .center_y()
            .radius(Radii::MD)
            .fill(if active {
                c(p.accent).alpha(0.14)
            } else {
                Color::srgba(0)
            })
            .motion(motion::SNAPPY)
            .on_press(move |h: &mut RuneHost| h.ctrl.state.screen = screen)
            .child(line);
        nav_items = nav_items.child(btn);
    }

    // Bottom connected device mini-card.
    let (dot_color, dev_title, dev_sub) = match s.devices.first() {
        Some(d) if d.state == DeviceState::Device => (
            c_green(),
            d.model.clone().unwrap_or_else(|| d.serial.clone()),
            format!("{} • Ready", d.serial),
        ),
        Some(d) if d.state == DeviceState::Unauthorized => (
            c_amber(),
            d.model.clone().unwrap_or_else(|| "Android".to_string()),
            "Unauthorized".to_string(),
        ),
        _ => (
            c(p.text_secondary),
            "No Device".to_string(),
            "Colokkan USB + ADB".to_string(),
        ),
    };

    let device_card = el()
        .w_full()
        .radius(Radii::MD)
        .fill(c(p.surface_elevated))
        .padding(Spacing::MD)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(Spacing::SM)
                .child(el().size(10.0, 10.0).radius(5.0).fill(dot_color))
                .child(
                    col()
                        .gap(2.0)
                        .child(text(dev_title).font(F_BOLD).color(c(p.text_primary)))
                        .child(text(dev_sub).font(F_LABEL).color(c(p.text_secondary))),
                ),
        );

    el().w(244.0).h_full().fill(c(p.border)).pr(1.0).child(
        col()
            .w_full()
            .h_full()
            .fill(c(p.surface))
            .padding(Spacing::LG)
            .justify_between()
            .child(
                col()
                    .w_full()
                    .gap(Spacing::XL)
                    .child(header)
                    .child(nav_items),
            )
            .child(device_card),
    )
}

fn top_bar(host: &RuneHost) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();

    let subtitle = match &s.device_profile {
        Some(dp) => format!(
            "{} {}  •  Android {}  •  CSC {}",
            dp.manufacturer,
            dp.model,
            dp.android_version,
            dp.sales_code.as_deref().unwrap_or("-")
        ),
        None => s.t("device.none").to_string(),
    };

    let mut profile_pills = row().center_y().gap(4.0);
    for (prof, key) in [
        (SafetyProfile::ElderlyBanking, "prof-elderly"),
        (SafetyProfile::Balanced, "prof-balanced"),
        (SafetyProfile::Aggressive, "prof-aggressive"),
    ] {
        let active = s.profile == prof;
        profile_pills = profile_pills.child(action_btn(
            key,
            profile_label(prof),
            if active {
                c(p.accent)
            } else {
                c(p.surface_elevated)
            },
            if active {
                c_white()
            } else {
                c(p.text_secondary)
            },
            move |h: &mut RuneHost| h.set_profile(prof),
        ));
    }

    let right_controls = row()
        .center_y()
        .gap(Spacing::SM)
        .child(profile_pills)
        .child(action_btn(
            "refresh-all",
            format!("↻ {}", s.t("device.refresh")),
            c(p.accent).alpha(0.16),
            c(p.accent),
            |h: &mut RuneHost| h.refresh_all(),
        ))
        .child(action_btn(
            "toggle-theme",
            match s.theme {
                ThemeMode::Dark => "🌙",
                ThemeMode::Light => "☀",
            },
            c(p.surface_elevated),
            c(p.text_primary),
            |h: &mut RuneHost| h.ctrl.state.theme = h.ctrl.state.theme.toggle(),
        ))
        .child(action_btn(
            "cycle-lang",
            s.language.code().to_uppercase(),
            c(p.surface_elevated),
            c(p.text_primary),
            |h: &mut RuneHost| {
                let idx = Language::ALL
                    .iter()
                    .position(|&l| l == h.ctrl.state.language)
                    .unwrap_or(0);
                h.ctrl.state.language = Language::ALL[(idx + 1) % Language::ALL.len()];
                h.ctrl.state.reclassify(&h.ctrl.rules);
            },
        ));

    el().w_full().fill(c(p.border)).padding(0.0).child(
        row()
            .w_full()
            .h(70.0)
            .px(Spacing::XL)
            .fill(c(p.surface))
            .center_y()
            .justify_between()
            .gap(Spacing::MD)
            .child(
                col()
                    .gap(2.0)
                    .child(
                        text(s.t(s.screen.i18n_key()))
                            .font(F_H1)
                            .color(c(p.text_primary)),
                    )
                    .child(text(subtitle).font(F_LABEL).color(c(p.text_secondary))),
            )
            .child(right_controls),
    )
}

fn kpi_card(
    p: &crate::theme::ColorPalette,
    icon: &'static str,
    title: &str,
    value: String,
    subtitle: String,
    ratio: f32,
    accent: Color,
) -> El {
    let inner = col()
        .w_full()
        .gap(Spacing::SM)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    row()
                        .center_y()
                        .gap(6.0)
                        .child(text(icon).font(F_BODY))
                        .child(text(title).font(F_LABEL).color(c(p.text_secondary))),
                )
                .child(badge(
                    format!("{:.0}%", (ratio * 100.0).clamp(0.0, 100.0)),
                    accent,
                    accent.alpha(0.16),
                )),
        )
        .child(text(value).font(F_KPI).color(c(p.text_primary)))
        .child(progress_bar(p, ratio, accent, 8.0))
        .child(text(subtitle).font(F_LABEL).color(c(p.text_secondary)));

    el().grow(1.0).child(card(p, inner))
}

fn legend_dot(p: &crate::theme::ColorPalette, color: Color, label: String, val: String) -> El {
    row()
        .center_y()
        .gap(6.0)
        .child(el().size(10.0, 10.0).radius(3.0).fill(color))
        .child(text(label).font(F_LABEL).color(c(p.text_secondary)))
        .child(text(val).font(F_BOLD).color(c(p.text_primary)))
}

fn dashboard_screen(host: &RuneHost) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();

    let Some(h) = &s.health else {
        return card(
            &p,
            col()
                .w_full()
                .center()
                .gap(Spacing::MD)
                .padding(Spacing::XXL)
                .child(text("📱").font(F_HERO))
                .child(text(s.t("device.none")).font(F_H2).color(c(p.text_primary)))
                .child(
                    text("Aktifkan USB debugging, colokkan kabel USB, lalu klik Refresh.")
                        .font(F_BODY)
                        .color(c(p.text_secondary)),
                )
                .child(action_btn(
                    "empty-refresh",
                    format!("↻ {}", s.t("device.refresh")),
                    c(p.accent),
                    c_white(),
                    |h: &mut RuneHost| h.refresh_all(),
                )),
        );
    };

    let mut page = col().w_full().gap(Spacing::LG);

    // Quick device switcher when multiple Android devices are connected.
    if s.devices.len() > 1 {
        let mut switcher = row().center_y().gap(Spacing::SM);
        for d in &s.devices {
            let active = s.selected_serial.as_deref() == Some(d.serial.as_str());
            let ser = d.serial.clone();
            let dkey: &'static str = Box::leak(format!("dev-{}", d.serial).into_boxed_str());
            switcher = switcher.child(action_btn(
                dkey,
                format!("📱 {}", d.model.as_deref().unwrap_or(&d.serial)),
                if active {
                    c(p.accent)
                } else {
                    c(p.surface_elevated)
                },
                if active { c_white() } else { c(p.text_primary) },
                move |h: &mut RuneHost| h.select_device(ser.clone()),
            ));
        }
        page = page.child(switcher);
    }

    // Quick optimization action bar (Trim Cache + Reboot + Bulk Clean Safe).
    let safe_enabled_count = s
        .classifications
        .iter()
        .zip(s.packages.iter())
        .filter(|(cl, pkg)| pkg.is_enabled && cl.risk == RiskLevel::Safe && !cl.locked)
        .count();
    let quick_actions = card(
        &p,
        row()
            .w_full()
            .center_y()
            .justify_between()
            .gap(Spacing::MD)
            .child(
                col()
                    .gap(2.0)
                    .child(text("Aksi Cepat Optimasi").font(F_H2).color(c(p.text_primary)))
                    .child(
                        text("Aman untuk perbankan — perubahan bloatware selalu membuat backup otomatis.")
                            .font(F_LABEL)
                            .color(c(p.text_secondary)),
                    ),
            )
            .child(
                row()
                    .gap(Spacing::SM)
                    .child(action_btn(
                        "dash-clean-safe",
                        format!("🧹 Bersihkan Aman ({safe_enabled_count})"),
                        c_green().alpha(0.16),
                        c_green(),
                        |h: &mut RuneHost| h.clean_all_safe(),
                    ))
                    .child(action_btn(
                        "dash-trim-cache",
                        "✨ Trim Cache",
                        c_blue().alpha(0.16),
                        c_blue(),
                        |h: &mut RuneHost| h.trim_caches(),
                    ))
                    .child(action_btn(
                        "dash-reboot",
                        "↻ Restart HP",
                        c_amber().alpha(0.16),
                        c_amber(),
                        |h: &mut RuneHost| h.reboot_device(),
                    )),
            ),
    );
    page = page.child(quick_actions);

    // Warning banners if storage high or uptime >= 7 days.
    for w in s.health_warnings() {
        page = page.child(
            el().w_full()
                .radius(Radii::MD)
                .fill(c_amber().alpha(0.16))
                .padding(Spacing::MD)
                .child(text(format!("⚠  {w}")).font(F_BOLD).color(c_amber())),
        );
    }

    // 4 KPI Metric Cards with animated/colored progress bars.
    let ram_used_ratio = if h.memory.total_kb > 0 {
        h.memory.used_kb() as f32 / h.memory.total_kb as f32
    } else {
        0.0
    };
    let swap_ratio = if h.memory.swap_total_kb > 0 {
        h.memory.swap_used_kb() as f32 / h.memory.swap_total_kb as f32
    } else {
        0.0
    };
    let storage_ratio = h.storage.used_pct as f32 / 100.0;
    let storage_color = if h.storage.used_pct >= 90 {
        c_red()
    } else if h.storage.used_pct >= 75 {
        c_amber()
    } else {
        c_green()
    };
    let bat_ratio = h.battery.level_pct as f32 / 100.0;
    let bat_color = if h.battery.level_pct <= 20 {
        c_red()
    } else if h.battery.level_pct <= 45 {
        c_amber()
    } else {
        c_green()
    };

    let kpi_row_1 = row()
        .w_full()
        .gap(Spacing::LG)
        .child(kpi_card(
            &p,
            "🧠",
            s.t("metric.ram"),
            fmt_kb_gb(h.memory.available_kb),
            format!(
                "Terpakai {} / {}",
                fmt_kb_gb(h.memory.used_kb()),
                fmt_kb_gb(h.memory.total_kb)
            ),
            ram_used_ratio,
            c_blue(),
        ))
        .child(kpi_card(
            &p,
            "⚡",
            s.t("metric.swap"),
            fmt_kb_gb(h.memory.swap_used_kb()),
            format!("Total RAM Plus {}", fmt_kb_gb(h.memory.swap_total_kb)),
            swap_ratio,
            c_purple(),
        ));

    let kpi_row_2 = row()
        .w_full()
        .gap(Spacing::LG)
        .child(kpi_card(
            &p,
            "💿",
            s.t("metric.storage"),
            format!("{}%", h.storage.used_pct),
            format!(
                "{} / {}  (sisa {})",
                fmt_gb(h.storage.used_bytes),
                fmt_gb(h.storage.total_bytes),
                fmt_gb(h.storage.free_bytes)
            ),
            storage_ratio,
            storage_color,
        ))
        .child(kpi_card(
            &p,
            "🔋",
            s.t("metric.battery"),
            format!("{}%", h.battery.level_pct),
            format!(
                "{:.1} °C  •  {}  •  Thermal {}",
                h.battery.temperature_c,
                h.battery.health_label(),
                h.thermal.status_code
            ),
            bat_ratio,
            bat_color,
        ));

    page = page.child(kpi_row_1).child(kpi_row_2);

    // Stacked multi-color Storage Breakdown Chart.
    let bd = &h.disk_breakdown;
    let sum_bd = (bd.videos_bytes
        + bd.photos_bytes
        + bd.system_bytes
        + bd.other_bytes
        + bd.audio_bytes
        + h.storage.free_bytes)
        .max(1) as f32;
    let seg = |bytes: u64, color: Color| {
        let f = bytes as f32 / sum_bd;
        el().w_frac(f.max(0.008)).h_full().fill(color)
    };
    let stacked = el()
        .w_full()
        .h(22.0)
        .radius(Radii::MD)
        .fill(c(p.surface_elevated))
        .child(
            row()
                .w_full()
                .h_full()
                .gap(2.0)
                .child(seg(bd.videos_bytes, c_blue()))
                .child(seg(bd.photos_bytes, c_teal()))
                .child(seg(bd.system_bytes, c_purple()))
                .child(seg(bd.other_bytes, c_amber()))
                .child(seg(bd.audio_bytes, c_green()))
                .child(seg(h.storage.free_bytes, c(p.border))),
        );

    let storage_chart = card(
        &p,
        col()
            .w_full()
            .gap(Spacing::MD)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(
                        text("Distribusi Penyimpanan (Diskstats)")
                            .font(F_H2)
                            .color(c(p.text_primary)),
                    )
                    .child(badge(
                        fmt_gb(h.storage.total_bytes),
                        c(p.accent),
                        c(p.accent_soft),
                    )),
            )
            .child(stacked)
            .child(
                row()
                    .w_full()
                    .gap(Spacing::LG)
                    .child(legend_dot(
                        &p,
                        c_blue(),
                        "Video".into(),
                        fmt_gb(bd.videos_bytes),
                    ))
                    .child(legend_dot(
                        &p,
                        c_teal(),
                        "Foto".into(),
                        fmt_gb(bd.photos_bytes),
                    ))
                    .child(legend_dot(
                        &p,
                        c_purple(),
                        "Sistem".into(),
                        fmt_gb(bd.system_bytes),
                    ))
                    .child(legend_dot(
                        &p,
                        c_amber(),
                        "Lainnya".into(),
                        fmt_gb(bd.other_bytes),
                    ))
                    .child(legend_dot(
                        &p,
                        c(p.border),
                        "Kosong".into(),
                        fmt_gb(h.storage.free_bytes),
                    )),
            ),
    );

    // Bloatware Risk Distribution Bar Chart + CPU Load Card side by side.
    let (safe, opt, caution, critical) = s.risk_counts();
    let total_pkg = (safe + opt + caution + critical).max(1) as f32;
    let risk_row = |label: &'static str, count: usize, color: Color| {
        let ratio = count as f32 / total_pkg;
        col()
            .w_full()
            .gap(4.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(text(label).font(F_LABEL).color(c(p.text_secondary)))
                    .child(text(format!("{count} paket")).font(F_BOLD).color(color)),
            )
            .child(progress_bar(&p, ratio, color, 10.0))
    };

    let risk_chart = el().grow(1.0).child(card(
        &p,
        col()
            .w_full()
            .gap(Spacing::MD)
            .child(
                text("Distribusi Risiko Aplikasi")
                    .font(F_H2)
                    .color(c(p.text_primary)),
            )
            .child(risk_row("Aman dinonaktifkan", safe, c_green()))
            .child(risk_row("Opsional", opt, c_blue()))
            .child(risk_row("Hati-hati", caution, c_amber()))
            .child(risk_row("Kritis / Terkunci", critical, c_red())),
    ));

    let cpu_max = (h
        .cpu_load
        .load_1m
        .max(h.cpu_load.load_5m)
        .max(h.cpu_load.load_15m))
    .max(8.0);
    let cpu_bar = |label: &'static str, val: f32, color: Color| {
        col()
            .w_full()
            .gap(4.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(text(label).font(F_LABEL).color(c(p.text_secondary)))
                    .child(
                        text(format!("{val:.2}"))
                            .font(F_BOLD)
                            .color(c(p.text_primary)),
                    ),
            )
            .child(progress_bar(&p, val / cpu_max, color, 10.0))
    };

    let cpu_card = el().grow(1.0).child(card(
        &p,
        col()
            .w_full()
            .gap(Spacing::MD)
            .child(
                text("Beban CPU & Uptime")
                    .font(F_H2)
                    .color(c(p.text_primary)),
            )
            .child(cpu_bar("Load 1 menit", h.cpu_load.load_1m, c_teal()))
            .child(cpu_bar("Load 5 menit", h.cpu_load.load_5m, c_blue()))
            .child(cpu_bar("Load 15 menit", h.cpu_load.load_15m, c_purple()))
            .child(
                el().w_full()
                    .padding(Spacing::SM)
                    .radius(Radii::SM)
                    .fill(c(p.surface_elevated))
                    .child(
                        text(format!("Uptime: {}", h.uptime_raw))
                            .font(F_MONO)
                            .color(c(p.text_secondary)),
                    ),
            ),
    ));

    // Top /sdcard/ folder scanner card.
    let mut folder_rows = col().w_full().gap(Spacing::SM);
    if s.storage_folders.is_empty() {
        folder_rows = folder_rows.child(
            text("Klik \"Pindai Folder\" untuk melihat folder video, foto, & WhatsApp terbesar.")
                .font(F_LABEL)
                .color(c(p.text_secondary)),
        );
    } else {
        let max_bytes = s
            .storage_folders
            .iter()
            .map(|f| f.size_bytes)
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        for (i, folder) in s.storage_folders.iter().enumerate() {
            let color = match i {
                0 => c_red(),
                1 => c_amber(),
                2 => c_blue(),
                _ => c_teal(),
            };
            folder_rows = folder_rows.child(
                col()
                    .w_full()
                    .gap(4.0)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(text(&folder.path).font(F_MONO).color(c(p.text_primary)))
                            .child(text(fmt_gb(folder.size_bytes)).font(F_BOLD).color(color)),
                    )
                    .child(progress_bar(
                        &p,
                        folder.size_bytes as f32 / max_bytes,
                        color,
                        8.0,
                    )),
            );
        }
    }

    let folders_card = card(
        &p,
        col()
            .w_full()
            .gap(Spacing::MD)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .justify_between()
                    .child(
                        text("Folder Terbesar (/sdcard/)")
                            .font(F_H2)
                            .color(c(p.text_primary)),
                    )
                    .child(action_btn(
                        "scan-sdcard",
                        "📁 Pindai Folder",
                        c(p.accent).alpha(0.16),
                        c(p.accent),
                        |h: &mut RuneHost| h.scan_storage(),
                    )),
            )
            .child(folder_rows),
    );

    page.child(storage_chart)
        .child(
            row()
                .w_full()
                .gap(Spacing::LG)
                .child(risk_chart)
                .child(cpu_card),
        )
        .child(folders_card)
}

fn bloatware_screen(host: &RuneHost) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();
    let (safe, opt, caution, critical) = s.risk_counts();

    let mut filters = row().w_full().center_y().gap(Spacing::SM);
    for (filter, key, label, color) in [
        (
            RiskFilter::All,
            "f-all",
            format!("Semua ({})", s.classifications.len()),
            c(p.accent),
        ),
        (
            RiskFilter::Only(RiskLevel::Safe),
            "f-safe",
            format!("Aman ({safe})"),
            c_green(),
        ),
        (
            RiskFilter::Only(RiskLevel::Optional),
            "f-opt",
            format!("Opsional ({opt})"),
            c_blue(),
        ),
        (
            RiskFilter::Only(RiskLevel::Caution),
            "f-caution",
            format!("Hati-hati ({caution})"),
            c_amber(),
        ),
        (
            RiskFilter::Only(RiskLevel::Critical),
            "f-crit",
            format!("Kritis ({critical})"),
            c_red(),
        ),
    ] {
        let active = s.risk_filter == filter;
        filters = filters.child(action_btn(
            key,
            label,
            if active { color } else { c(p.surface_elevated) },
            if active {
                c_white()
            } else {
                c(p.text_secondary)
            },
            move |h: &mut RuneHost| h.ctrl.state.risk_filter = filter,
        ));
    }

    filters = filters.child(action_btn(
        "toggle-db-only",
        if host.show_db_only {
            "✓ Database Saja"
        } else {
            "Semua Paket"
        },
        c(p.surface_elevated),
        c(p.text_primary),
        |h: &mut RuneHost| h.show_db_only = !h.show_db_only,
    ));

    let mut list = col().w_full().gap(Spacing::SM);
    let mut shown = 0usize;
    for (cls, pkg) in s.classifications.iter().zip(s.packages.iter()) {
        if let RiskFilter::Only(lvl) = s.risk_filter
            && cls.risk != lvl
        {
            continue;
        }
        if host.show_db_only && !cls.from_database && cls.flags.is_empty() {
            continue;
        }
        if shown >= 80 {
            break;
        }
        shown += 1;

        let risk_color = match cls.risk {
            RiskLevel::Safe => c_green(),
            RiskLevel::Optional => c_blue(),
            RiskLevel::Caution => c_amber(),
            RiskLevel::Critical => c_red(),
        };
        let risk_txt = match cls.risk {
            RiskLevel::Safe => "Aman",
            RiskLevel::Optional => "Opsional",
            RiskLevel::Caution => "Hati-hati",
            RiskLevel::Critical => "Kritis",
        };
        let pkg_id = pkg.id.clone();
        let enabled = pkg.is_enabled;

        let action_el = if cls.locked {
            badge("🔒 Terkunci", c_red(), c_red().alpha(0.14))
        } else {
            let btn_key: &'static str = Box::leak(format!("pkg-{}", pkg.id).into_boxed_str());
            action_btn(
                btn_key,
                if enabled { "Nonaktifkan" } else { "Aktifkan" },
                if enabled {
                    c_red().alpha(0.16)
                } else {
                    c_green().alpha(0.16)
                },
                if enabled { c_red() } else { c_green() },
                move |h: &mut RuneHost| h.toggle_package(pkg_id.clone(), enabled),
            )
        };

        let row_card = card(
            &p,
            row()
                .w_full()
                .center_y()
                .justify_between()
                .gap(Spacing::MD)
                .child(
                    col()
                        .gap(4.0)
                        .child(
                            row()
                                .center_y()
                                .gap(Spacing::SM)
                                .child(badge(
                                    if enabled { "ON" } else { "OFF" },
                                    if enabled {
                                        c_green()
                                    } else {
                                        c(p.text_secondary)
                                    },
                                    if enabled {
                                        c_green().alpha(0.14)
                                    } else {
                                        c(p.surface_elevated)
                                    },
                                ))
                                .child(badge(risk_txt, risk_color, risk_color.alpha(0.14)))
                                .child(text(&cls.label).font(F_BOLD).color(c(p.text_primary))),
                        )
                        .child(
                            text(&cls.package_id)
                                .font(F_MONO)
                                .color(c(p.text_secondary)),
                        )
                        .child(text(&cls.summary).font(F_LABEL).color(c(p.text_secondary))),
                )
                .child(action_el),
        );
        list = list.child(row_card);
    }

    if shown == 0 {
        list = list.child(card(
            &p,
            text("Tidak ada paket yang cocok dengan filter ini.")
                .font(F_BODY)
                .color(c(p.text_secondary)),
        ));
    }

    let safe_enabled_count = s
        .classifications
        .iter()
        .zip(s.packages.iter())
        .filter(|(cl, pkg)| pkg.is_enabled && cl.risk == RiskLevel::Safe && !cl.locked)
        .count();

    let header_bar = row()
        .w_full()
        .center_y()
        .justify_between()
        .gap(Spacing::MD)
        .child(filters)
        .child(action_btn(
            "bloat-clean-safe",
            format!("🧹 Bersihkan Semua Aman ({safe_enabled_count})"),
            if safe_enabled_count > 0 {
                c_green()
            } else {
                c(p.surface_elevated)
            },
            if safe_enabled_count > 0 {
                c_white()
            } else {
                c(p.text_secondary)
            },
            |h: &mut RuneHost| h.clean_all_safe(),
        ));

    col()
        .w_full()
        .gap(Spacing::MD)
        .child(header_bar)
        .child(
            text(format!("Menampilkan {shown} paket"))
                .font(F_LABEL)
                .color(c(p.text_secondary)),
        )
        .child(list)
}

fn component_list_card(
    p: &crate::theme::ColorPalette,
    title: &'static str,
    empty_msg: &'static str,
    items: &[String],
    danger_color: Color,
) -> El {
    let mut list = col().w_full().gap(6.0);
    if items.is_empty() {
        list = list.child(text(empty_msg).font(F_BODY).color(c_green()));
    } else {
        for item in items {
            list = list.child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .padding(Spacing::SM)
                    .radius(Radii::SM)
                    .fill(c(p.surface_elevated))
                    .child(text(item).font(F_MONO).color(c(p.text_primary)))
                    .child(badge("Periksa", danger_color, danger_color.alpha(0.14))),
            );
        }
    }
    card(
        p,
        col()
            .w_full()
            .gap(Spacing::MD)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(text(title).font(F_H2).color(c(p.text_primary)))
                    .child(badge(
                        format!("{}", items.len()),
                        if items.is_empty() {
                            c_green()
                        } else {
                            danger_color
                        },
                        (if items.is_empty() {
                            c_green()
                        } else {
                            danger_color
                        })
                        .alpha(0.14),
                    )),
            )
            .child(list),
    )
}

fn security_screen(host: &RuneHost) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();
    let audit = &s.security_audit;

    let overlays: Vec<_> = s
        .packages
        .iter()
        .filter(|pkg| !pkg.is_system && pkg.has_overlay_permission)
        .collect();
    let locked: Vec<_> = s.classifications.iter().filter(|cl| cl.locked).collect();

    let summary_row_1 = row()
        .w_full()
        .gap(Spacing::LG)
        .child(kpi_card(
            &p,
            "⚠",
            "Izin Overlay (Popup)",
            format!("{} app", overlays.len()),
            "SYSTEM_ALERT_WINDOW (user apps)".into(),
            (overlays.len() as f32 / 10.0).min(1.0),
            if overlays.is_empty() {
                c_green()
            } else {
                c_red()
            },
        ))
        .child(kpi_card(
            &p,
            "👁",
            "Accessibility Service",
            format!("{} aktif", audit.accessibility_services.len()),
            "Vektor utama malware perbankan".into(),
            (audit.accessibility_services.len() as f32 / 5.0).min(1.0),
            if audit.accessibility_services.is_empty() {
                c_green()
            } else {
                c_amber()
            },
        ));

    let summary_row_2 = row()
        .w_full()
        .gap(Spacing::LG)
        .child(kpi_card(
            &p,
            "💬",
            "Notification Listener (OTP)",
            format!("{} aktif", audit.notification_listeners.len()),
            "Bisa membaca isi notifikasi SMS/OTP".into(),
            (audit.notification_listeners.len() as f32 / 5.0).min(1.0),
            if audit.notification_listeners.is_empty() {
                c_green()
            } else {
                c_amber()
            },
        ))
        .child(kpi_card(
            &p,
            "🛡",
            "Device Admin & Locked",
            format!("{} / {}", audit.device_admins.len(), locked.len()),
            format!("Admin aktif / Terkunci profil {}", profile_label(s.profile)),
            (locked.len() as f32 / s.packages.len().max(1) as f32).min(1.0),
            c_teal(),
        ));

    let mut overlay_list = col().w_full().gap(Spacing::SM);
    if overlays.is_empty() {
        overlay_list = overlay_list.child(
            text("✓ Tidak ada aplikasi pihak ketiga dengan izin overlay layar penuh.")
                .font(F_BODY)
                .color(c_green()),
        );
    } else {
        for pkg in overlays {
            overlay_list = overlay_list.child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .padding(Spacing::SM)
                    .radius(Radii::SM)
                    .fill(c(p.surface_elevated))
                    .child(text(&pkg.id).font(F_MONO).color(c(p.text_primary)))
                    .child(badge(
                        if pkg.is_enabled {
                            "Aktif • Cek!"
                        } else {
                            "Nonaktif"
                        },
                        if pkg.is_enabled {
                            c_red()
                        } else {
                            c(p.text_secondary)
                        },
                        if pkg.is_enabled {
                            c_red().alpha(0.14)
                        } else {
                            c(p.surface)
                        },
                    )),
            );
        }
    }

    let mut locked_list = col().w_full().gap(6.0);
    for cl in locked.iter().take(40) {
        locked_list = locked_list.child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .padding(Spacing::SM)
                .radius(Radii::SM)
                .fill(c(p.surface_elevated))
                .child(
                    col()
                        .gap(2.0)
                        .child(text(&cl.label).font(F_BOLD).color(c(p.text_primary)))
                        .child(text(&cl.package_id).font(F_MONO).color(c(p.text_secondary))),
                )
                .child(badge("🔒 Dilindungi", c_teal(), c_teal().alpha(0.14))),
        );
    }

    col()
        .w_full()
        .gap(Spacing::LG)
        .child(summary_row_1)
        .child(summary_row_2)
        .child(card(
            &p,
            col()
                .w_full()
                .gap(Spacing::MD)
                .child(
                    text("Aplikasi dengan Izin Overlay (SYSTEM_ALERT_WINDOW)")
                        .font(F_H2)
                        .color(c(p.text_primary)),
                )
                .child(overlay_list),
        ))
        .child(component_list_card(
            &p,
            "Accessibility Services Aktif (Anti-Trojan Bank)",
            "✓ Tidak ada layanan Accessibility pihak ketiga yang aktif.",
            &audit.accessibility_services,
            c_amber(),
        ))
        .child(component_list_card(
            &p,
            "Notification Listeners Aktif (Akses Baca OTP)",
            "✓ Tidak ada pembaca notifikasi aktif.",
            &audit.notification_listeners,
            c_amber(),
        ))
        .child(component_list_card(
            &p,
            "Active Device Admins",
            "✓ Tidak ada Device Admin aktif yang terdeteksi.",
            &audit.device_admins,
            c_blue(),
        ))
        .child(card(
            &p,
            col()
                .w_full()
                .gap(Spacing::MD)
                .child(
                    text("Paket Terlindungi oleh Profil & Anti-Brick Guardrail")
                        .font(F_H2)
                        .color(c(p.text_primary)),
                )
                .child(locked_list),
        ))
}

fn backups_screen(host: &RuneHost) -> El {
    let p = host.ctrl.state.theme.palette();

    let actions = card(
        &p,
        row()
            .w_full()
            .center_y()
            .justify_between()
            .gap(Spacing::MD)
            .child(
                col()
                    .gap(4.0)
                    .child(
                        text("Backup & Laporan Perangkat")
                            .font(F_H2)
                            .color(c(p.text_primary)),
                    )
                    .child(
                        text(
                            "Simpan snapshot JSON sebelum modifikasi atau ekspor laporan Markdown.",
                        )
                        .font(F_LABEL)
                        .color(c(p.text_secondary)),
                    ),
            )
            .child(
                row()
                    .gap(Spacing::SM)
                    .child(action_btn(
                        "make-backup",
                        "💾 Buat Backup JSON",
                        c(p.accent),
                        c_white(),
                        |h: &mut RuneHost| h.make_backup(),
                    ))
                    .child(action_btn(
                        "export-md",
                        "📄 Export Laporan .md",
                        c_blue(),
                        c_white(),
                        |h: &mut RuneHost| h.export_report(),
                    )),
            ),
    );

    let mut list = col().w_full().gap(Spacing::SM);
    if host.backups.is_empty() {
        list = list.child(card(
            &p,
            text("Belum ada file backup atau laporan di folder backups/.")
                .font(F_BODY)
                .color(c(p.text_secondary)),
        ));
    } else {
        for (path, size) in &host.backups {
            let fname = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("file")
                .to_string();
            let is_json = path.extension().and_then(|s| s.to_str()) == Some("json");
            let p_clone = path.clone();
            let mut row_el = row()
                .w_full()
                .center_y()
                .justify_between()
                .gap(Spacing::MD)
                .child(
                    col()
                        .gap(2.0)
                        .child(text(fname.clone()).font(F_MONO).color(c(p.text_primary)))
                        .child(
                            text(format!("{:.1} KB", *size as f64 / 1024.0))
                                .font(F_LABEL)
                                .color(c(p.text_secondary)),
                        ),
                );
            if is_json {
                let bkey: &'static str = Box::leak(format!("rst-{fname}").into_boxed_str());
                row_el = row_el.child(action_btn(
                    bkey,
                    "↺ Restore",
                    c_green().alpha(0.16),
                    c_green(),
                    move |h: &mut RuneHost| h.restore_snapshot(p_clone.clone()),
                ));
            } else {
                row_el = row_el.child(badge("Markdown", c_blue(), c_blue().alpha(0.14)));
            }
            list = list.child(card(&p, row_el));
        }
    }

    col().w_full().gap(Spacing::LG).child(actions).child(list)
}

fn logs_screen(host: &RuneHost) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();
    let mut lines = col().w_full().gap(4.0);
    for line in s.logs.iter().rev().take(120) {
        lines = lines.child(text(line).font(F_MONO).color(c(p.text_secondary)));
    }
    card(
        &p,
        col()
            .w_full()
            .gap(Spacing::MD)
            .child(
                text(format!("Log Aktivitas ({})", s.logs.len()))
                    .font(F_H2)
                    .color(c(p.text_primary)),
            )
            .child(lines),
    )
}

fn settings_screen(host: &RuneHost) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();

    let mut lang_row = row().gap(Spacing::SM);
    for lang in Language::ALL {
        let active = s.language == lang;
        let key: &'static str = Box::leak(format!("lang-{}", lang.code()).into_boxed_str());
        lang_row = lang_row.child(action_btn(
            key,
            lang.display_name(),
            if active {
                c(p.accent)
            } else {
                c(p.surface_elevated)
            },
            if active { c_white() } else { c(p.text_primary) },
            move |h: &mut RuneHost| {
                h.ctrl.state.language = lang;
                h.ctrl.state.reclassify(&h.ctrl.rules);
            },
        ));
    }

    let theme_row = row()
        .gap(Spacing::SM)
        .child(action_btn(
            "set-dark",
            "🌙 Dark Mode",
            if s.theme == ThemeMode::Dark {
                c(p.accent)
            } else {
                c(p.surface_elevated)
            },
            if s.theme == ThemeMode::Dark {
                c_white()
            } else {
                c(p.text_primary)
            },
            |h: &mut RuneHost| h.ctrl.state.theme = ThemeMode::Dark,
        ))
        .child(action_btn(
            "set-light",
            "☀ Light Mode",
            if s.theme == ThemeMode::Light {
                c(p.accent)
            } else {
                c(p.surface_elevated)
            },
            if s.theme == ThemeMode::Light {
                c_white()
            } else {
                c(p.text_primary)
            },
            |h: &mut RuneHost| h.ctrl.state.theme = ThemeMode::Light,
        ));

    col()
        .w_full()
        .gap(Spacing::LG)
        .child(card(
            &p,
            col()
                .w_full()
                .gap(Spacing::MD)
                .child(
                    text(s.t("settings.language"))
                        .font(F_H2)
                        .color(c(p.text_primary)),
                )
                .child(lang_row),
        ))
        .child(card(
            &p,
            col()
                .w_full()
                .gap(Spacing::MD)
                .child(
                    text(s.t("settings.theme"))
                        .font(F_H2)
                        .color(c(p.text_primary)),
                )
                .child(theme_row),
        ))
        .child(card(
            &p,
            col()
                .w_full()
                .gap(Spacing::SM)
                .child(
                    text(s.t("settings.adb_source"))
                        .font(F_H2)
                        .color(c(p.text_primary)),
                )
                .child(
                    text(&s.adb_source_label)
                        .font(F_MONO)
                        .color(c(p.text_secondary)),
                )
                .child(
                    text(format!("Database rules loaded: {}", host.ctrl.rules.len()))
                        .font(F_LABEL)
                        .color(c(p.accent)),
                ),
        ))
}

fn view(host: &RuneHost, _: &mut Cx<RuneHost>) -> El {
    let s = &host.ctrl.state;
    let p = s.theme.palette();

    let content = match s.screen {
        Screen::Dashboard => dashboard_screen(host),
        Screen::Bloatware => bloatware_screen(host),
        Screen::Security => security_screen(host),
        Screen::Backups => backups_screen(host),
        Screen::Logs => logs_screen(host),
        Screen::Settings => settings_screen(host),
    };

    let mut scroll_area = col()
        .key(format!("scroll-{}", s.screen.i18n_key()))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(c(p.bg))
        .scroll(ScrollSpec::default())
        .gap(Spacing::LG)
        .padding(Spacing::XL);

    if let Some((msg, is_err)) = &host.status_toast {
        let tc = if *is_err { c_red() } else { c_green() };
        scroll_area = scroll_area.child(
            el().w_full()
                .radius(Radii::MD)
                .fill(tc.alpha(0.14))
                .padding(Spacing::MD)
                .child(text(msg).font(F_LABEL).color(tc)),
        );
    }
    scroll_area = scroll_area.child(content);

    let main_col = col()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .h_full()
        .child(top_bar(host))
        .child(scroll_area);

    row()
        .w_full()
        .h_full()
        .fill(c(p.bg))
        .child(sidebar(host))
        .child(main_col)
}

pub fn run() {
    rune::run(AppSpec::new(
        "Cleandro",
        (1280.0, 820.0),
        RuneHost::new,
        view,
    ));
}
