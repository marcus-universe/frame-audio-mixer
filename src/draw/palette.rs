//! Design tokens: the tonal surfaces, text colors, accent and radii of the
//! chosen theme. Flat tonal surfaces — each nested layer is one step apart, so
//! nothing needs an outline. The themes themselves are in [`super::themes`].

use std::cell::Cell;

use super::themes;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// `Rgb` from the usual 8-bit hex components.
pub(super) const fn rgb8(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r: r as f64 / 255.0, g: g as f64 / 255.0, b: b as f64 / 255.0 }
}

/// Every color of one theme, in its dark or its light version.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Rgb,
    pub card: Rgb,
    pub inset: Rgb,
    pub control: Rgb,
    pub control_hover: Rgb,
    pub control_down: Rgb,
    pub divider: Rgb,
    pub border: Rgb,
    pub text: Rgb,
    pub soft: Rgb,
    pub label_soft: Rgb,
    pub muted: Rgb,
    pub accent: Rgb,
    pub accent_hover: Rgb,
    pub accent_down: Rgb,
    pub on_accent: Rgb,
    pub danger: Rgb,
    pub danger_text: Rgb,
    pub danger_fill: Rgb,
    pub danger_hover: Rgb,
    pub danger_down: Rgb,
    pub fx1: Rgb,
    pub fx2: Rgb,
    pub meter_green_lo: Rgb,
    pub meter_green_hi: Rgb,
    pub meter_yellow: Rgb,
    pub meter_red: Rgb,
    pub chip_ok_fill: Rgb,
    pub chip_ok_text: Rgb,
    /// How dark the panel gets behind a dialog.
    pub shade: f64,
    pub light: bool,
}

/// Card, strip, control, button.
pub const R_CARD: f64 = 20.0;
pub const R_SURFACE: f64 = 16.0;
pub const R_CONTROL: f64 = 12.0;

const DARK_INK: Rgb = rgb8(0x0e, 0x10, 0x15);
const DARK_INK_WARM: Rgb = rgb8(0x1c, 0x0f, 0x22);
const WHITE: Rgb = rgb8(0xff, 0xff, 0xff);

const FX_REVERB: Rgb = rgb8(0x3b, 0x6f, 0xe0);
const FX_COMP: Rgb = rgb8(0xff, 0x4b, 0x5c);
const FX_EQ: Rgb = rgb8(0x2e, 0xc4, 0xb6);
const FX_DELAY: Rgb = rgb8(0x3d, 0xdc, 0x97);
const FX_PHASER: Rgb = rgb8(0xa7, 0x8b, 0xfa);
const FX_PITCHER: Rgb = rgb8(0xf5, 0xa5, 0x24);
const FX_FLANGER: Rgb = rgb8(0xe0, 0x7e, 0xf5);
const FX_VST: Rgb = rgb8(0xc8, 0xcd, 0xd6);

thread_local! {
    static CURRENT: Cell<Option<&'static Palette>> = const { Cell::new(None) };
}

/// Draws with the theme of this id from now on. An unknown id is the blue one.
pub fn set_theme(id: &str, light: bool) {
    CURRENT.set(Some(themes::palette(id, light)));
}

/// The colors of the chosen theme.
pub fn theme() -> &'static Palette {
    CURRENT.get().unwrap_or_else(|| themes::palette(themes::BLUE, false))
}

pub fn accent() -> Rgb {
    theme().accent
}

pub fn accent_hover() -> Rgb {
    theme().accent_hover
}

pub fn accent_down() -> Rgb {
    theme().accent_down
}

pub fn on_accent() -> Rgb {
    theme().on_accent
}

/// `a` laid over `b` at `amount`, as one opaque color.
pub fn mix(a: Rgb, b: Rgb, amount: f64) -> Rgb {
    Rgb { r: b.r + (a.r - b.r) * amount, g: b.g + (a.g - b.g) * amount, b: b.b + (a.b - b.b) * amount }
}

/// The WCAG contrast ratio of two colors, 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let luminance = |color: Rgb| {
        let linear = |c: f64| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The unfilled part of a fader. Tinted with the accent so it reads as part of the control.
pub fn track() -> Rgb {
    mix(accent(), theme().inset, 0.2)
}

/// Selected rows and toggles that are on but not primary.
pub fn accent_tint() -> Rgb {
    mix(accent(), theme().inset, 0.16)
}

/// Text and glyphs on a filled color.
pub fn ink_on(fill: Rgb) -> Rgb {
    if contrast(fill, WHITE) > contrast(fill, DARK_INK) {
        WHITE
    } else if fill.r > fill.b {
        DARK_INK_WARM
    } else {
        DARK_INK
    }
}

pub fn effect_color(kind: crate::config::EffectKind) -> Rgb {
    let color = match kind {
        crate::config::EffectKind::Reverb => FX_REVERB,
        crate::config::EffectKind::Comp => FX_COMP,
        crate::config::EffectKind::Eq => FX_EQ,
        crate::config::EffectKind::Pitcher => FX_PITCHER,
        crate::config::EffectKind::Flanger => FX_FLANGER,
        crate::config::EffectKind::Phaser => FX_PHASER,
        crate::config::EffectKind::Delay => FX_DELAY,
        crate::config::EffectKind::Vst => FX_VST,
    };
    // Made for a dark panel; on a light one they are deepened to stand out.
    if theme().light { themes::readable(color, theme().inset, 3.0) } else { color }
}

/// Post-fader amplitude 0..1.5 (1.0 is 0 dB / 100%).
pub fn meter_color(amplitude: f64) -> Rgb {
    let theme = theme();
    if amplitude >= 1.0 {
        theme.meter_red
    } else if amplitude >= 0.8 {
        theme.meter_yellow
    } else {
        mix(theme.meter_green_hi, theme.meter_green_lo, (amplitude / 0.8).clamp(0.0, 1.0))
    }
}

/// Color of a meter reading. `fraction` is 0 at silence and 1 at 0 dB.
pub fn level_color(fraction: f64) -> Rgb {
    meter_color(fraction.clamp(0.0, 1.0) * 1.5)
}
