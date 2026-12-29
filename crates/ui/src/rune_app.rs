//! Native GPU-rendered desktop UI powered by Rune (`anomalyco/rune`).
//! Enable with: `cargo run -p cleandro-ui --features rune-ui`

use crate::state::{AppState, Screen};
use crate::theme::{Radii, Spacing, ThemeMode};
use cleandro_i18n::Language;
use rune::tok::{motion, type_};
use rune::{AppSpec, Cx, El, col, el, row, text};

fn rgb_u32(rgb: crate::theme::tokens::Rgb) -> u32 {
    0xFF00_0000 | rgb.0
}

fn sidebar(s: &AppState) -> El {
    let p = s.theme.palette();
    let mut nav = col()
        .size(Spacing::SIDEBAR_WIDTH, 0.0)
        .h_full()
        .gap(Spacing::SM)
        .pad(Spacing::LG)
        .fill(rgb_u32(p.surface));

    nav = nav.child(
        col()
            .gap(Spacing::XS)
            .child(
                text(s.t("app.name"))
                    .font(type_::TITLE)
                    .color(rgb_u32(p.text_primary)),
            )
            .child(
                text(s.t("app.tagline"))
                    .font(type_::CAPTION)
                    .color(rgb_u32(p.text_secondary)),
            ),
    );

    for screen in Screen::ALL {
        let active = s.screen == screen;
        let btn = el()
            .key(screen.i18n_key())
            .role("button")
            .label(s.t(screen.i18n_key()))
            .focusable(true)
            .pad(Spacing::MD)
            .radius(Radii::MD)
            .fill(if active {
                rgb_u32(p.accent_soft)
            } else {
                rgb_u32(p.surface)
            })
            .motion(motion::SNAPPY)
            .on_press(move |state: &mut AppState| {
                state.screen = screen;
            })
            .child(text(s.t(screen.i18n_key())).color(if active {
                rgb_u32(p.accent)
            } else {
                rgb_u32(p.text_primary)
            }));
        nav = nav.child(btn);
    }

    nav
}

fn view(s: &AppState, _: &mut Cx<AppState>) -> El {
    let p = s.theme.palette();
    let theme_btn = el()
        .key("toggle-theme")
        .role("button")
        .label("Toggle Theme")
        .focusable(true)
        .pad(Spacing::SM)
        .radius(Radii::MD)
        .fill(rgb_u32(p.surface_elevated))
        .on_press(|state: &mut AppState| state.theme = state.theme.toggle())
        .child(
            text(match s.theme {
                ThemeMode::Dark => s.t("theme.dark"),
                ThemeMode::Light => s.t("theme.light"),
            })
            .color(rgb_u32(p.text_primary)),
        );

    let lang_btn = el()
        .key("cycle-lang")
        .role("button")
        .label("Cycle Language")
        .focusable(true)
        .pad(Spacing::SM)
        .radius(Radii::MD)
        .fill(rgb_u32(p.surface_elevated))
        .on_press(|state: &mut AppState| {
            let idx = Language::ALL
                .iter()
                .position(|&l| l == state.language)
                .unwrap_or(0);
            state.language = Language::ALL[(idx + 1) % Language::ALL.len()];
        })
        .child(text(s.language.display_name()).color(rgb_u32(p.text_primary)));

    let top_bar = row()
        .w_full()
        .gap(Spacing::MD)
        .pad(Spacing::LG)
        .fill(rgb_u32(p.surface))
        .child(
            text(s.t(s.screen.i18n_key()))
                .font(type_::TITLE)
                .color(rgb_u32(p.text_primary)),
        )
        .child(theme_btn)
        .child(lang_btn);

    let body = col()
        .w_full()
        .h_full()
        .gap(Spacing::LG)
        .pad(Spacing::XL)
        .fill(rgb_u32(p.bg))
        .child(
            el().w_full()
                .pad(Spacing::LG)
                .radius(Radii::LG)
                .fill(rgb_u32(p.surface))
                .child(
                    text(if s.devices.is_empty() {
                        s.t("device.none")
                    } else {
                        "Device connected"
                    })
                    .color(rgb_u32(p.text_primary)),
                ),
        );

    let main_col = col().w_full().h_full().child(top_bar).child(body);
    row().w_full().h_full().child(sidebar(s)).child(main_col)
}

pub fn run() {
    rune::run(AppSpec::new(
        "Cleandro",
        (1180.0, 760.0),
        AppState::new,
        view,
    ));
}
