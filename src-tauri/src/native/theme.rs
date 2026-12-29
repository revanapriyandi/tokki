//! Warna dan ukuran huruf, sama dengan `src/styles.css`.

pub use super::canvas::Font;

pub struct Theme {
    pub bg: u32,
    pub raised: u32,
    pub sunken: u32,
    pub selected: u32,
    pub line: u32,
    pub edge: u32,
    pub ink: u32,
    pub muted: u32,
    pub focus: u32,
    pub good: u32,
    pub warn: u32,
    pub bad: u32,
    pub good_fill: u32,
    pub warn_fill: u32,
    pub bad_fill: u32,
    pub activity: u32,
    pub is_dark: bool,
}

pub const LIGHT: Theme = Theme {
    bg: 0xFFFFFF,
    raised: 0xFFFFFF,
    sunken: 0xF3F3F2,
    selected: 0xFFFFFF,
    line: 0xE2E2E0,
    edge: 0x8A8A86,
    ink: 0x171717,
    muted: 0x5C5C59,
    focus: 0x1F6FE0,
    good: 0x0B7A34,
    warn: 0x8F5A00,
    bad: 0xC22A2A,
    good_fill: 0x12924A,
    warn_fill: 0xC98200,
    bad_fill: 0xD63B3B,
    activity: 0x1F6FE0,
    is_dark: false,
};

pub const DARK: Theme = Theme {
    bg: 0x0B0B0B,
    raised: 0x161616,
    sunken: 0x1B1B1B,
    selected: 0x343434,
    line: 0x2A2A2A,
    edge: 0x7A7A7A,
    ink: 0xF2F2F2,
    muted: 0xA6A6A6,
    focus: 0x6AA5FF,
    good: 0x4FCE82,
    warn: 0xF0B445,
    bad: 0xFF8080,
    good_fill: 0x2EB868,
    warn_fill: 0xE0A02C,
    bad_fill: 0xEE5C5C,
    activity: 0x6AA5FF,
    is_dark: true,
};

const fn font(size: f32, weight: i32) -> Font {
    Font { size, weight }
}
pub const HUGE: Font = font(56.0, 600);
pub const TITLE: Font = font(28.0, 600);
pub const FIGURE: Font = font(20.0, 500);
pub const EMPTY: Font = font(18.0, 600);
pub const DIALOG: Font = font(16.0, 600);
pub const HEAD: Font = font(15.0, 600);
pub const NAME: Font = font(15.0, 500);
pub const BODY: Font = font(14.0, 400);
pub const STRONG: Font = font(14.0, 500);
pub const SMALL: Font = font(12.0, 400);
pub const SMALL_STRONG: Font = font(12.0, 500);

pub fn tool_color(tool: &str, theme: &Theme) -> u32 {
    let (light, dark) = match tool {
        "claude" => (0xD9591C, 0xE76624),
        "codex" => (0x191919, 0xEFEFEF),
        "opencode" => (0x008F83, 0x00A888),
        "copilot" => (0x6A4CE2, 0x9887EF),
        "gemini" => (0x1F6FE0, 0x5C9BFF),
        "qwen" => (0xC2337F, 0xEE73B3),
        "kilo" => (0x8A7000, 0xD9C02F),
        "hermes" => (0xA05A2C, 0xCF9468),
        "pi" => (0x5F6B7A, 0x94A3B8),
        _ => (theme.edge, theme.edge),
    };
    if theme.is_dark { dark } else { light }
}

/// Campuran dua warna di ruang Oklab, sama dengan `color-mix(in oklab, ...)`.
pub fn mix(color: u32, share: f32, other: u32) -> u32 {
    let (a, b) = (to_oklab(color), to_oklab(other));
    from_oklab([0, 1, 2].map(|part| a[part] * share + b[part] * (1.0 - share)))
}

fn to_oklab(color: u32) -> [f32; 3] {
    let [r, g, b] = [16, 8, 0].map(|shift| {
        let value = (color >> shift & 0xFF) as f32 / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn from_oklab([lightness, a, b]: [f32; 3]) -> u32 {
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
    .into_iter()
    .fold(0, |color, value| {
        let value = value.clamp(0.0, 1.0);
        let value = if value <= 0.003_130_8 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 };
        color << 8 | (value * 255.0).round() as u32
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_keeps_the_ends_and_stays_between_them() {
        for color in [0xD9591C, 0x1F6FE0, 0x171717, 0xFFFFFF] {
            assert_eq!((mix(color, 1.0, 0), mix(0xFFFFFF, 0.0, color)), (color, color));
        }
        let gray = mix(0xFFFFFF, 0.5, 0x000000);
        assert!((0x50..0x90).contains(&(gray & 0xFF)) && gray >> 16 == gray & 0xFF, "{gray:06X}");
    }
}
