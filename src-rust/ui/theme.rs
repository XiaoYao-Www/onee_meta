#![allow(dead_code)]
//! Canonical visual tokens.
//!
//! Values are documented in `docs/design/03-design-tokens.md`. Do not add raw
//! colors or dimensions to screen code; add a token here and document it.

use gpui::{Hsla, Rgba, WindowAppearance, rgb};
use onee_meta::settings::ThemeMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub dark: bool,
    pub canvas: u32,
    pub surface: u32,
    pub surface_raised: u32,
    pub surface_hover: u32,
    pub surface_pressed: u32,
    pub border: u32,
    pub border_strong: u32,
    pub text: u32,
    pub text_muted: u32,
    pub text_faint: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub accent_pressed: u32,
    pub danger: u32,
    pub success: u32,
    pub warning: u32,
    pub focus: u32,
    pub overlay: u32,
}

impl Theme {
    pub fn resolve(mode: ThemeMode, appearance: WindowAppearance) -> Self {
        let dark = match mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => matches!(
                appearance,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        if dark {
            Self {
                dark,
                canvas: 0x121316,
                surface: 0x191A1D,
                surface_raised: 0x202126,
                surface_hover: 0x27282D,
                surface_pressed: 0x2E2F35,
                border: 0x2C2D33,
                border_strong: 0x3A3B42,
                text: 0xF1EEE7,
                text_muted: 0xABA69C,
                text_faint: 0x7D7971,
                accent: 0xC74335,
                accent_hover: 0xD95747,
                accent_pressed: 0xA9362B,
                danger: 0xE05A4F,
                success: 0x74B98A,
                warning: 0xD8A657,
                focus: 0x66B2FF,
                overlay: 0x00000099,
            }
        } else {
            Self {
                dark,
                canvas: 0xF4F1EA,
                surface: 0xFAF8F3,
                surface_raised: 0xFFFFFF,
                surface_hover: 0xEAE5DB,
                surface_pressed: 0xE0D9CC,
                border: 0xD8D1C4,
                border_strong: 0xBDB4A4,
                text: 0x1C1B18,
                text_muted: 0x625D54,
                text_faint: 0x8B8478,
                accent: 0xA9362B,
                accent_hover: 0xC74335,
                accent_pressed: 0x8D2A22,
                danger: 0xB83A32,
                success: 0x2F7D4D,
                warning: 0x8A5A12,
                focus: 0x0A64C8,
                overlay: 0x00000066,
            }
        }
    }

    pub fn color(value: u32) -> Rgba {
        rgb(value)
    }

    pub fn text_color(&self) -> Hsla {
        rgb(self.text).into()
    }

    pub fn muted_color(&self) -> Hsla {
        rgb(self.text_muted).into()
    }

    pub fn faint_color(&self) -> Hsla {
        rgb(self.text_faint).into()
    }

    pub fn accent_color(&self) -> Hsla {
        rgb(self.accent).into()
    }

    pub fn danger_color(&self) -> Hsla {
        rgb(self.danger).into()
    }

    pub fn success_color(&self) -> Hsla {
        rgb(self.success).into()
    }

    pub fn warning_color(&self) -> Hsla {
        rgb(self.warning).into()
    }

    pub fn focus_color(&self) -> Hsla {
        rgb(self.focus).into()
    }
}

pub const TOPBAR: f32 = 56.0;
pub const STATUSBAR: f32 = 32.0;
pub const LIBRARY_ROW: f32 = 52.0;
pub const SECTION_RAIL: f32 = 168.0;
pub const CONTROL: f32 = 32.0;
pub const PRIMARY_CONTROL: f32 = 36.0;
pub const HIT_MIN: f32 = 40.0;
pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 6.0;
pub const RADIUS_LG: f32 = 8.0;
pub const RADIUS_DIALOG: f32 = 12.0;
pub const SPACE_1: f32 = 4.0;
pub const SPACE_2: f32 = 8.0;
pub const SPACE_3: f32 = 12.0;
pub const SPACE_4: f32 = 16.0;
pub const SPACE_6: f32 = 24.0;
pub const SPACE_8: f32 = 32.0;
pub const SPACE_12: f32 = 48.0;
