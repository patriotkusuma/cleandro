//! Cleandro Design System Tokens — timeless Light & Dark palettes (WCAG AA),
//! modular spacing, radii, and typography scale.

#![allow(dead_code)]

use cleandro_rules::RiskLevel;

/// Active appearance mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }

    pub fn palette(self) -> ColorPalette {
        match self {
            ThemeMode::Light => ColorPalette::light(),
            ThemeMode::Dark => ColorPalette::dark(),
        }
    }
}

/// RGB hex-packed color (`0xRRGGBB`) independent of rendering backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u32);

impl Rgb {
    pub const fn r(self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    pub const fn g(self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    pub const fn b(self) -> u8 {
        (self.0 & 0xFF) as u8
    }

    pub fn as_hex(self) -> String {
        format!("#{:06X}", self.0)
    }

    /// Relative luminance per WCAG 2.1.
    pub fn relative_luminance(self) -> f64 {
        fn channel(v: u8) -> f64 {
            let s = v as f64 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r()) + 0.7152 * channel(self.g()) + 0.0722 * channel(self.b())
    }

    /// Contrast ratio between two colors (1.0 ..= 21.0).
    pub fn contrast_ratio(self, other: Rgb) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Semantic color tokens for Light and Dark modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorPalette {
    pub bg: Rgb,
    pub surface: Rgb,
    pub surface_elevated: Rgb,
    pub border: Rgb,
    pub text_primary: Rgb,
    pub text_secondary: Rgb,
    pub accent: Rgb,
    pub accent_hover: Rgb,
    pub accent_soft: Rgb,
    pub risk_safe: Rgb,
    pub risk_optional: Rgb,
    pub risk_caution: Rgb,
    pub risk_critical: Rgb,
}

impl ColorPalette {
    /// Clean, warm-neutral light mode.
    pub const fn light() -> Self {
        Self {
            bg: Rgb(0xF7F8FA),
            surface: Rgb(0xFFFFFF),
            surface_elevated: Rgb(0xF1F5F9),
            border: Rgb(0xE2E8F0),
            text_primary: Rgb(0x0F172A),
            text_secondary: Rgb(0x475569),
            accent: Rgb(0x0D9488),
            accent_hover: Rgb(0x0F766E),
            accent_soft: Rgb(0xCCFBF1),
            risk_safe: Rgb(0x059669),
            risk_optional: Rgb(0x2563EB),
            risk_caution: Rgb(0xB45309),
            risk_critical: Rgb(0xDC2626),
        }
    }

    /// Soft slate dark mode (easy on the eyes, never harsh pure black).
    pub const fn dark() -> Self {
        Self {
            bg: Rgb(0x0F1419),
            surface: Rgb(0x161D24),
            surface_elevated: Rgb(0x1E2730),
            border: Rgb(0x2A3540),
            text_primary: Rgb(0xF1F5F9),
            text_secondary: Rgb(0x94A3B8),
            accent: Rgb(0x14B8A6),
            accent_hover: Rgb(0x2DD4BF),
            accent_soft: Rgb(0x134E4A),
            risk_safe: Rgb(0x34D399),
            risk_optional: Rgb(0x60A5FA),
            risk_caution: Rgb(0xFBBF24),
            risk_critical: Rgb(0xF87171),
        }
    }

    pub const fn risk_color(&self, risk: RiskLevel) -> Rgb {
        match risk {
            RiskLevel::Safe => self.risk_safe,
            RiskLevel::Optional => self.risk_optional,
            RiskLevel::Caution => self.risk_caution,
            RiskLevel::Critical => self.risk_critical,
        }
    }
}

/// 4px-based modular spacing scale.
pub struct Spacing;

impl Spacing {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 32.0;
    pub const SIDEBAR_WIDTH: f32 = 228.0;
}

/// Consistent rounded corner radii.
pub struct Radii;

impl Radii {
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 10.0;
    pub const LG: f32 = 14.0;
    pub const PILL: f32 = 999.0;
}

/// Typography scale in logical pixels.
pub struct TypeScale;

impl TypeScale {
    pub const TITLE: f32 = 22.0;
    pub const SECTION: f32 = 15.0;
    pub const BODY: f32 = 13.5;
    pub const CAPTION: f32 = 12.0;
    pub const MONO: f32 = 11.5;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_and_dark_palettes_meet_wcag_aa_text_contrast() {
        for palette in [ColorPalette::light(), ColorPalette::dark()] {
            let primary = palette.text_primary.contrast_ratio(palette.surface);
            let secondary = palette.text_secondary.contrast_ratio(palette.surface);
            assert!(
                primary >= 7.0,
                "primary contrast should be >= 7.0 (AAA), got {primary:.2}"
            );
            assert!(
                secondary >= 4.5,
                "secondary contrast should be >= 4.5 (AA), got {secondary:.2}"
            );
        }
    }
}
