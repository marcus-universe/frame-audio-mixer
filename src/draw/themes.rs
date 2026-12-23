//! The themes: eleven, each dark and light.
//!
//! Blue and pink dark are the original colors, written out in full. Every
//! other version is described by ten colors; the rest follows from them.
//! Where a theme has an official light version, its colors are used
//! (Catppuccin Latte, Nord's Snow Storm, Dracula's Alucard, Tokyo Night Light,
//! Rosé Pine Dawn). The sources are listed in NOTICE.

use std::sync::OnceLock;

use super::palette::{contrast, mix, rgb8, Palette, Rgb};

pub const BLUE: &str = "blue";

pub struct ThemeInfo {
    /// What the config stores.
    pub id: &'static str,
    /// The theme's own name. Blue and pink are translated instead.
    pub name: &'static str,
    /// The logo comes in blue and pink; this picks the one that fits.
    pub pink_logo: bool,
}

pub const THEMES: [ThemeInfo; 11] = [
    ThemeInfo { id: BLUE, name: "Blue", pink_logo: false },
    ThemeInfo { id: "pink", name: "Pink", pink_logo: true },
    ThemeInfo { id: "catppuccin", name: "Catppuccin", pink_logo: true },
    ThemeInfo { id: "nord", name: "Nord", pink_logo: false },
    ThemeInfo { id: "synthwave", name: "Synthwave", pink_logo: true },
    ThemeInfo { id: "matrix", name: "Matrix", pink_logo: false },
    ThemeInfo { id: "nightcall", name: "Nightcall", pink_logo: true },
    ThemeInfo { id: "dracula", name: "Dracula", pink_logo: true },
    ThemeInfo { id: "tokyo-night", name: "Tokyo Night", pink_logo: false },
    ThemeInfo { id: "monokai", name: "Monokai", pink_logo: false },
    ThemeInfo { id: "rose-pine", name: "Rosé Pine", pink_logo: true },
];

/// The theme with this id, or the blue one.
pub fn info(id: &str) -> &'static ThemeInfo {
    THEMES.iter().find(|theme| theme.id == id).unwrap_or(&THEMES[0])
}

pub fn palette(id: &str, light: bool) -> &'static Palette {
    static ALL: OnceLock<Vec<[Palette; 2]>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut all = vec![[ORIGINAL, derive(&BLUE_LIGHT)], [PINK_DARK, derive(&PINK_LIGHT)]];
        all.extend(SEEDS.iter().map(|(dark, light)| [derive(dark), derive(light)]));
        all
    });
    let index = THEMES.iter().position(|theme| theme.id == id).unwrap_or(0);
    &all[index.min(all.len() - 1)][usize::from(light)]
}

/// The original dark panel with #33C4FF, the blue in the logo.
const ORIGINAL: Palette = Palette {
    bg: rgb8(0x0e, 0x10, 0x15),
    card: rgb8(0x17, 0x1a, 0x21),
    inset: rgb8(0x1f, 0x23, 0x2b),
    control: rgb8(0x28, 0x2d, 0x36),
    control_hover: rgb8(0x31, 0x37, 0x42),
    control_down: rgb8(0x3b, 0x41, 0x4d),
    divider: rgb8(0x2c, 0x31, 0x3a),
    border: rgb8(0x6e, 0x76, 0x81),
    text: rgb8(0xf2, 0xf3, 0xf5),
    soft: rgb8(0xdf, 0xe2, 0xe7),
    label_soft: rgb8(0xc9, 0xcd, 0xd4),
    muted: rgb8(0xa3, 0xa9, 0xb4),
    accent: rgb8(0x33, 0xc4, 0xff),
    accent_hover: rgb8(0x66, 0xd4, 0xff),
    accent_down: rgb8(0x1a, 0xa8, 0xe0),
    on_accent: rgb8(0x0e, 0x10, 0x15),
    danger: rgb8(0xe5, 0x53, 0x4b),
    danger_text: rgb8(0xff, 0x8a, 0x80),
    danger_fill: rgb8(0x3a, 0x1d, 0x21),
    danger_hover: rgb8(0x48, 0x23, 0x28),
    danger_down: rgb8(0x56, 0x29, 0x2e),
    fx1: rgb8(0x7f, 0xd8, 0xa8),
    fx2: rgb8(0xf0, 0xb4, 0x5a),
    meter_green_lo: rgb8(0x1e, 0x6b, 0x45),
    meter_green_hi: rgb8(0x3d, 0xdc, 0x97),
    meter_yellow: rgb8(0xf0, 0xc1, 0x4a),
    meter_red: rgb8(0xff, 0x4b, 0x5c),
    chip_ok_fill: rgb8(0x17, 0x34, 0x24),
    chip_ok_text: rgb8(0x4a, 0xde, 0x80),
    shade: 0.45,
    light: false,
};

const PINK_DARK: Palette = Palette {
    accent: rgb8(0xe0, 0x7e, 0xf5),
    accent_hover: rgb8(0xe9, 0x9a, 0xf8),
    accent_down: rgb8(0xc8, 0x65, 0xde),
    on_accent: rgb8(0x1c, 0x0f, 0x22),
    ..ORIGINAL
};

/// The ten colors a theme is described by.
struct Seed {
    bg: Rgb,
    card: Rgb,
    inset: Rgb,
    control: Rgb,
    text: Rgb,
    muted: Rgb,
    accent: Rgb,
    red: Rgb,
    green: Rgb,
    yellow: Rgb,
    light: bool,
}

#[rustfmt::skip]
const BLUE_LIGHT: Seed = Seed { bg: rgb8(0xd9, 0xde, 0xe6), card: rgb8(0xf7, 0xf8, 0xfa), inset: rgb8(0xea, 0xed, 0xf2), control: rgb8(0xd8, 0xdd, 0xe5), text: rgb8(0x14, 0x17, 0x1d), muted: rgb8(0x55, 0x5d, 0x6a), accent: rgb8(0x00, 0x77, 0xb3), red: rgb8(0xd0, 0x3a, 0x32), green: rgb8(0x13, 0x87, 0x5a), yellow: rgb8(0xb0, 0x7a, 0x10), light: true };
#[rustfmt::skip]
const PINK_LIGHT: Seed = Seed { bg: rgb8(0xe3, 0xda, 0xe8), card: rgb8(0xfa, 0xf7, 0xfb), inset: rgb8(0xef, 0xe8, 0xf2), control: rgb8(0xe0, 0xd6, 0xe5), text: rgb8(0x1f, 0x16, 0x24), muted: rgb8(0x64, 0x58, 0x6c), accent: rgb8(0xa3, 0x2c, 0xc4), red: rgb8(0xd0, 0x3a, 0x32), green: rgb8(0x13, 0x87, 0x5a), yellow: rgb8(0xb0, 0x7a, 0x10), light: true };

/// Dark and light of every theme after blue and pink, in the order of `THEMES`.
#[rustfmt::skip]
const SEEDS: [(Seed, Seed); 9] = [
    (Seed { bg: rgb8(0x11, 0x11, 0x1b), card: rgb8(0x1e, 0x1e, 0x2e), inset: rgb8(0x28, 0x28, 0x3d), control: rgb8(0x36, 0x3a, 0x4f), text: rgb8(0xcd, 0xd6, 0xf4), muted: rgb8(0xa6, 0xad, 0xc8), accent: rgb8(0xcb, 0xa6, 0xf7), red: rgb8(0xf3, 0x8b, 0xa8), green: rgb8(0xa6, 0xe3, 0xa1), yellow: rgb8(0xf9, 0xe2, 0xaf), light: false },
     Seed { bg: rgb8(0xdc, 0xe0, 0xe8), card: rgb8(0xef, 0xf1, 0xf5), inset: rgb8(0xe4, 0xe7, 0xee), control: rgb8(0xd3, 0xd8, 0xe2), text: rgb8(0x4c, 0x4f, 0x69), muted: rgb8(0x5c, 0x5f, 0x77), accent: rgb8(0x88, 0x39, 0xef), red: rgb8(0xd2, 0x0f, 0x39), green: rgb8(0x40, 0xa0, 0x2b), yellow: rgb8(0xdf, 0x8e, 0x1d), light: true }),
    (Seed { bg: rgb8(0x24, 0x29, 0x33), card: rgb8(0x2e, 0x34, 0x40), inset: rgb8(0x3b, 0x42, 0x52), control: rgb8(0x4c, 0x56, 0x6a), text: rgb8(0xec, 0xef, 0xf4), muted: rgb8(0xd8, 0xde, 0xe9), accent: rgb8(0x88, 0xc0, 0xd0), red: rgb8(0xbf, 0x61, 0x6a), green: rgb8(0xa3, 0xbe, 0x8c), yellow: rgb8(0xeb, 0xcb, 0x8b), light: false },
     Seed { bg: rgb8(0xd8, 0xde, 0xe9), card: rgb8(0xec, 0xef, 0xf4), inset: rgb8(0xe5, 0xe9, 0xf0), control: rgb8(0xd3, 0xda, 0xe6), text: rgb8(0x2e, 0x34, 0x40), muted: rgb8(0x4c, 0x56, 0x6a), accent: rgb8(0x5e, 0x81, 0xac), red: rgb8(0xbf, 0x61, 0x6a), green: rgb8(0xa3, 0xbe, 0x8c), yellow: rgb8(0xeb, 0xcb, 0x8b), light: true }),
    (Seed { bg: rgb8(0x14, 0x10, 0x2a), card: rgb8(0x24, 0x1b, 0x2f), inset: rgb8(0x2f, 0x25, 0x42), control: rgb8(0x40, 0x33, 0x5a), text: rgb8(0xfd, 0xf0, 0xff), muted: rgb8(0xb6, 0xa3, 0xd1), accent: rgb8(0xff, 0x7e, 0xdb), red: rgb8(0xfe, 0x44, 0x50), green: rgb8(0x72, 0xf1, 0xb8), yellow: rgb8(0xfe, 0xde, 0x5d), light: false },
     Seed { bg: rgb8(0xe6, 0xda, 0xf5), card: rgb8(0xf7, 0xf0, 0xfd), inset: rgb8(0xed, 0xe3, 0xf8), control: rgb8(0xdc, 0xcd, 0xf0), text: rgb8(0x2a, 0x1a, 0x4a), muted: rgb8(0x66, 0x54, 0x8a), accent: rgb8(0xc2, 0x18, 0x7f), red: rgb8(0xd1, 0x20, 0x3a), green: rgb8(0x0f, 0x8a, 0x5f), yellow: rgb8(0xb8, 0x86, 0x0b), light: true }),
    (Seed { bg: rgb8(0x03, 0x07, 0x04), card: rgb8(0x0a, 0x12, 0x0c), inset: rgb8(0x11, 0x1d, 0x14), control: rgb8(0x1b, 0x30, 0x22), text: rgb8(0xd2, 0xf7, 0xda), muted: rgb8(0x86, 0xc7, 0x94), accent: rgb8(0x00, 0xff, 0x66), red: rgb8(0xff, 0x55, 0x55), green: rgb8(0x39, 0xd9, 0x8a), yellow: rgb8(0xd4, 0xe1, 0x57), light: false },
     Seed { bg: rgb8(0xd3, 0xe6, 0xd6), card: rgb8(0xf0, 0xf8, 0xf1), inset: rgb8(0xe2, 0xef, 0xe4), control: rgb8(0xcd, 0xe2, 0xd1), text: rgb8(0x0c, 0x24, 0x14), muted: rgb8(0x3f, 0x61, 0x49), accent: rgb8(0x0b, 0x7a, 0x34), red: rgb8(0xc6, 0x28, 0x28), green: rgb8(0x2e, 0x8b, 0x57), yellow: rgb8(0x9a, 0x87, 0x00), light: true }),
    (Seed { bg: rgb8(0x09, 0x0b, 0x1c), card: rgb8(0x12, 0x15, 0x2e), inset: rgb8(0x1b, 0x1f, 0x40), control: rgb8(0x2b, 0x30, 0x60), text: rgb8(0xef, 0xea, 0xff), muted: rgb8(0xa9, 0xa7, 0xd6), accent: rgb8(0xa9, 0x74, 0xff), red: rgb8(0xff, 0x54, 0x70), green: rgb8(0x45, 0xe0, 0xc0), yellow: rgb8(0xff, 0xc8, 0x57), light: false },
     Seed { bg: rgb8(0xd9, 0xdb, 0xf2), card: rgb8(0xf3, 0xf3, 0xfd), inset: rgb8(0xe6, 0xe7, 0xf8), control: rgb8(0xd2, 0xd4, 0xef), text: rgb8(0x19, 0x1b, 0x3d), muted: rgb8(0x53, 0x55, 0x8a), accent: rgb8(0x6a, 0x35, 0xd9), red: rgb8(0xcc, 0x23, 0x48), green: rgb8(0x12, 0x8a, 0x73), yellow: rgb8(0xb0, 0x7a, 0x00), light: true }),
    (Seed { bg: rgb8(0x19, 0x1a, 0x21), card: rgb8(0x28, 0x2a, 0x36), inset: rgb8(0x34, 0x37, 0x46), control: rgb8(0x44, 0x47, 0x5a), text: rgb8(0xf8, 0xf8, 0xf2), muted: rgb8(0xb6, 0xb9, 0xd4), accent: rgb8(0xbd, 0x93, 0xf9), red: rgb8(0xff, 0x55, 0x55), green: rgb8(0x50, 0xfa, 0x7b), yellow: rgb8(0xf1, 0xfa, 0x8c), light: false },
     Seed { bg: rgb8(0xe8, 0xe3, 0xcc), card: rgb8(0xff, 0xfb, 0xeb), inset: rgb8(0xf3, 0xee, 0xd9), control: rgb8(0xe2, 0xdd, 0xc6), text: rgb8(0x1f, 0x1f, 0x1f), muted: rgb8(0x6c, 0x66, 0x4b), accent: rgb8(0x64, 0x4a, 0xc9), red: rgb8(0xcb, 0x3a, 0x2a), green: rgb8(0x14, 0x71, 0x0a), yellow: rgb8(0x84, 0x6e, 0x15), light: true }),
    (Seed { bg: rgb8(0x10, 0x11, 0x18), card: rgb8(0x1a, 0x1b, 0x26), inset: rgb8(0x24, 0x28, 0x3b), control: rgb8(0x34, 0x3a, 0x55), text: rgb8(0xc0, 0xca, 0xf5), muted: rgb8(0x9a, 0xa5, 0xce), accent: rgb8(0x7a, 0xa2, 0xf7), red: rgb8(0xf7, 0x76, 0x8e), green: rgb8(0x9e, 0xce, 0x6a), yellow: rgb8(0xe0, 0xaf, 0x68), light: false },
     Seed { bg: rgb8(0xc4, 0xc8, 0xda), card: rgb8(0xe6, 0xe7, 0xed), inset: rgb8(0xda, 0xdc, 0xe6), control: rgb8(0xc9, 0xcd, 0xdd), text: rgb8(0x34, 0x3b, 0x58), muted: rgb8(0x56, 0x5a, 0x6e), accent: rgb8(0x29, 0x59, 0xaa), red: rgb8(0x8c, 0x43, 0x51), green: rgb8(0x38, 0x5f, 0x0d), yellow: rgb8(0x8f, 0x5e, 0x15), light: true }),
    (Seed { bg: rgb8(0x17, 0x18, 0x12), card: rgb8(0x27, 0x28, 0x22), inset: rgb8(0x34, 0x35, 0x2d), control: rgb8(0x49, 0x48, 0x3e), text: rgb8(0xf8, 0xf8, 0xf2), muted: rgb8(0xbd, 0xb9, 0x9f), accent: rgb8(0xfd, 0x97, 0x1f), red: rgb8(0xf9, 0x26, 0x72), green: rgb8(0xa6, 0xe2, 0x2e), yellow: rgb8(0xe6, 0xdb, 0x74), light: false },
     Seed { bg: rgb8(0xe4, 0xdf, 0xd0), card: rgb8(0xfa, 0xf8, 0xf1), inset: rgb8(0xee, 0xea, 0xde), control: rgb8(0xdd, 0xd8, 0xc8), text: rgb8(0x27, 0x28, 0x22), muted: rgb8(0x6b, 0x67, 0x54), accent: rgb8(0xc2, 0x5a, 0x00), red: rgb8(0xd3, 0x14, 0x4f), green: rgb8(0x4f, 0x80, 0x00), yellow: rgb8(0xa0, 0x8a, 0x00), light: true }),
    (Seed { bg: rgb8(0x0f, 0x0e, 0x17), card: rgb8(0x19, 0x17, 0x24), inset: rgb8(0x26, 0x23, 0x3a), control: rgb8(0x3a, 0x36, 0x50), text: rgb8(0xe0, 0xde, 0xf4), muted: rgb8(0xa5, 0xa1, 0xc2), accent: rgb8(0xeb, 0xbc, 0xba), red: rgb8(0xeb, 0x6f, 0x92), green: rgb8(0x9c, 0xcf, 0xd8), yellow: rgb8(0xf6, 0xc1, 0x77), light: false },
     Seed { bg: rgb8(0xef, 0xe4, 0xd9), card: rgb8(0xff, 0xfa, 0xf3), inset: rgb8(0xf6, 0xed, 0xe3), control: rgb8(0xe8, 0xdc, 0xd0), text: rgb8(0x57, 0x52, 0x79), muted: rgb8(0x6e, 0x6a, 0x86), accent: rgb8(0xd7, 0x82, 0x7e), red: rgb8(0xb4, 0x63, 0x7a), green: rgb8(0x28, 0x69, 0x83), yellow: rgb8(0xea, 0x9d, 0x34), light: true }),
];

const BLACK: Rgb = rgb8(0, 0, 0);
const WHITE: Rgb = rgb8(0xff, 0xff, 0xff);

/// `color`, moved toward black or white just as far as it takes to stand out
/// from `on` by the contrast `least`.
pub fn readable(color: Rgb, on: Rgb, least: f64) -> Rgb {
    let toward = if contrast(on, BLACK) > contrast(on, WHITE) { BLACK } else { WHITE };
    (0..=50).map(|step| mix(toward, color, f64::from(step) / 50.0)).find(|moved| contrast(*moved, on) >= least).unwrap_or(toward)
}

/// Fills in a palette. Text is held to the contrast WCAG asks of body text on
/// every surface it appears on; the darkest one a dark theme has is `control`
/// at its lightest, so that is the one it is measured against.
fn derive(seed: &Seed) -> Palette {
    let Seed { bg, card, inset, control, light, .. } = *seed;
    let text = readable(seed.text, control, 7.0);
    let muted = readable(seed.muted, control, 4.5);
    let accent = readable(seed.accent, inset, 4.6);
    let danger = readable(seed.red, inset, 3.2);
    let danger_fill = mix(seed.red, card, 0.16);
    let danger_down = mix(seed.red, card, 0.28);
    let fx1 = readable(seed.green, control, 4.5);
    let fx2 = readable(seed.yellow, control, 4.5);
    let chip_ok_fill = mix(seed.green, card, 0.18);
    let ink = if light { WHITE } else { bg };
    Palette {
        bg,
        card,
        inset,
        control,
        control_hover: mix(text, control, 0.06),
        control_down: mix(text, control, 0.12),
        divider: mix(text, card, 0.12),
        border: mix(text, card, 0.42),
        text,
        soft: mix(text, muted, 0.8),
        label_soft: mix(text, muted, 0.6),
        muted,
        accent,
        accent_hover: mix(if light { BLACK } else { WHITE }, accent, 0.18),
        accent_down: mix(BLACK, accent, if light { 0.3 } else { 0.18 }),
        on_accent: ink,
        danger,
        danger_text: readable(seed.red, danger_down, 4.5),
        danger_fill,
        danger_hover: mix(seed.red, card, 0.22),
        danger_down,
        fx1,
        fx2,
        // The quiet end of a meter blends into the unlit background.
        meter_green_lo: mix(seed.green, bg, 0.5),
        meter_green_hi: if light { readable(seed.green, bg, 3.0) } else { seed.green },
        meter_yellow: if light { readable(seed.yellow, bg, 2.6) } else { seed.yellow },
        meter_red: danger,
        chip_ok_fill,
        chip_ok_text: readable(seed.green, chip_ok_fill, 4.5),
        shade: if light { 0.28 } else { 0.45 },
        light,
    }
}

/// Every text color can be read on every surface it is drawn on, in all themes.
pub fn self_test() -> Result<(), String> {
    for theme in &THEMES {
        for light in [false, true] {
            let p = palette(theme.id, light);
            let checks = [
                ("text on a card", p.text, p.card, 4.5),
                ("text on a control", p.text, p.control, 4.5),
                ("muted text on a card", p.muted, p.card, 4.5),
                ("muted text on a strip", p.muted, p.inset, 4.5),
                ("muted text on a control", p.muted, p.control, 4.5),
                ("accent on a strip", p.accent, p.inset, 4.5),
                ("ink on the accent", p.on_accent, p.accent, 4.5),
                ("ink on red", p.on_accent, p.danger, 3.0),
                ("red text on red fill", p.danger_text, p.danger_fill, 4.5),
                ("FX1 on a control", p.fx1, p.control, 4.5),
                ("FX2 on a control", p.fx2, p.control, 4.5),
                ("ink on FX1", p.bg, p.fx1, 3.0),
                ("ink on FX2", p.bg, p.fx2, 3.0),
                ("ink on text", p.bg, p.text, 4.5),
                ("OK chip", p.chip_ok_text, p.chip_ok_fill, 4.5),
            ];
            for (what, ink, surface, least) in checks {
                let ratio = contrast(ink, surface);
                if ratio < least {
                    return Err(format!("theme {} (light: {light}): {what} has contrast {ratio:.2}", theme.id));
                }
            }
        }
    }
    if info("no such theme").id != BLUE || !std::ptr::eq(palette("no such theme", true), palette(BLUE, true)) {
        return Err("an unknown theme is not the blue one".into());
    }
    Ok(())
}
