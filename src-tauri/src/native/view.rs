//! Tata letak dan gambar pratinjau. Tidak mengenal jendela, jadi bisa diuji tanpa menampilkan apa pun.

use super::canvas::{Align, Canvas, Font, Ink, Rect};
use super::content::Content;

pub const WIDTH: f32 = 360.0;
/// Ruang di sekeliling panel untuk bayangannya, sekaligus jarak dari taskbar.
pub const MARGIN: f32 = 12.0;
const PADDING: f32 = 16.0;
const INNER: f32 = WIDTH - 2.0 * PADDING;
const RADIUS: f32 = 12.0;
const CHART: f32 = 48.0;
/// Lama satu elemen masuk, dan jeda ke elemen berikutnya, dalam detik.
const RISE: f32 = 0.42;
const STEP: f32 = 0.03;
/// Lama seluruh animasi pembuka.
pub const OPENING: f32 = RISE + 14.0 * STEP;

const CAT_SIDE: usize = 192;
const CAT: &[u8] = include_bytes!("cat-sleep.zst");

const fn font(size: f32, weight: i32) -> Font {
    Font { size, weight }
}
const LARGE: Font = font(28.0, 700);
const TITLE: Font = font(16.0, 600);
const BODY: Font = font(14.0, 400);
const STRONG: Font = font(14.0, 600);
const SMALL: Font = font(12.0, 400);

/// Sama dengan warna di `src/styles.css`.
pub struct Theme {
    panel: u32,
    line: u32,
    edge: u32,
    ink: u32,
    muted: u32,
    good: u32,
    activity: u32,
    focus: u32,
    is_dark: bool,
}

pub const DARK: Theme = Theme {
    panel: 0x161616,
    line: 0x2A2A2A,
    edge: 0x7A7A7A,
    ink: 0xF2F2F2,
    muted: 0xA6A6A6,
    good: 0x4FCE82,
    activity: 0x6AA5FF,
    focus: 0x6AA5FF,
    is_dark: true,
};

pub const LIGHT: Theme = Theme {
    panel: 0xFFFFFF,
    line: 0xE2E2E0,
    edge: 0x8A8A86,
    ink: 0x171717,
    muted: 0x5C5C59,
    good: 0x0B7A34,
    activity: 0x1F6FE0,
    focus: 0x1F6FE0,
    is_dark: false,
};

fn tool_color(tool: &str, theme: &Theme) -> u32 {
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

/// Tujuan sebuah klik.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Pemakaian hari ini, bisa disaring menurut alat.
    Usage(Option<String>),
    Open,
}

pub struct Item {
    pub area: Rect,
    pub action: Action,
    /// Dibacakan pembaca layar saat difokus.
    pub label: String,
}

#[derive(Default)]
pub struct Layout {
    pub height: f32,
    /// Urut dari atas ke bawah, sekaligus urutan tombol Tab.
    pub items: Vec<Item>,
    pub chart: Rect,
    forecast: Rect,
    dividers: Vec<f32>,
}

/// Keadaan yang berubah selama pratinjau terbuka.
pub struct Look {
    /// Detik sejak terbuka.
    pub time: f32,
    /// Terang sorotan setiap item, 0 sampai 1.
    pub glow: Vec<f32>,
    pub focused: Option<usize>,
    pub hour: Option<usize>,
}

/// Letak semua bagian. Titik nolnya adalah sudut panel.
pub fn layout(canvas: &mut Canvas, content: &Content) -> Layout {
    let mut found = Layout::default();
    let row = |y: f32, h: f32| Rect::new(PADDING - 8.0, y, INNER + 16.0, h);
    let add = |items: &mut Vec<Item>, area, action, label| items.push(Item { area, action, label });
    let mut y = 10.0;
    let total = format!("{} {}, {}", content.tokens, content.words.today, content.cost);
    add(&mut found.items, row(y, 62.0), Action::Usage(None), total);
    y += 68.0;
    if let Some(text) = &content.forecast {
        let height = canvas.paragraph_height(text, SMALL, INNER);
        found.forecast = Rect::new(PADDING, y, INNER, height + 2.0);
        y += height + 14.0;
    }
    if content.is_empty {
        y += 142.0;
    } else {
        found.chart = Rect::new(PADDING, y, INNER, CHART);
        y += CHART + 28.0;
        for tool in &content.tools {
            let height = if tool.working.is_some() { 46.0 } else { 30.0 };
            let label = format!("{} {}, {}", tool.name, tool.tokens, tool.cost);
            add(&mut found.items, row(y, height), Action::Usage(Some(tool.id.clone())), label);
            y += height;
        }
        found.dividers.push(y + 8.0);
        y += 16.0;
        for model in &content.models {
            let label = format!("{} {}, {}", model.name, model.tokens, model.share);
            add(&mut found.items, row(y, 25.0), Action::Usage(Some(model.tool.clone())), label);
            y += 25.0;
        }
        y += 12.0;
    }
    add(&mut found.items, Rect::new(PADDING, y, INNER, 34.0), Action::Open, content.words.open.to_owned());
    found.height = y + 34.0 + PADDING;
    found
}

/// Panel dan bayangannya. Tidak pernah berubah, jadi cukup digambar sekali.
pub fn backdrop(canvas: &mut Canvas, height: f32, theme: &Theme) {
    let panel = Rect::new(MARGIN, MARGIN, WIDTH, height);
    canvas.clear();
    canvas.shadow(
        panel.moved(0.0, 2.0),
        RADIUS,
        MARGIN - 2.0,
        Ink(0, if theme.is_dark { 0.45 } else { 0.22 }),
    );
    canvas.fill(panel, RADIUS, Ink(theme.panel, 1.0));
    canvas.stroke(panel, RADIUS, 1.0, Ink(theme.line, 1.0));
}

/// Pegas tanpa pantulan, sama rasanya dengan `--spring` di `src/styles.css`.
pub fn spring(progress: f32) -> f32 {
    let at = progress.clamp(0.0, 1.0);
    1.0 - (1.0 - at).powi(4)
}

pub fn paint(canvas: &mut Canvas, content: &Content, layout: &Layout, theme: &Theme, look: &Look) {
    let origin = (MARGIN, MARGIN);
    // Setiap bagian menyusul bagian sebelumnya sambil naik sedikit.
    let enter = |order: usize| spring((look.time - order as f32 * STEP) / RISE);
    let muted = |shown: f32| Ink(theme.muted, shown);
    let ink = |shown: f32| Ink(theme.ink, shown);

    for (index, item) in layout.items.iter().enumerate() {
        let area = item.area.moved(origin.0, origin.1);
        let radius = 8.0;
        let glow = look.glow.get(index).copied().unwrap_or(0.0);
        if glow > 0.0 {
            canvas.fill(area, radius, Ink(theme.ink, glow * 0.07));
        }
        if look.focused == Some(index) {
            canvas.stroke(area.grown(1.0), radius + 1.0, 2.0, Ink(theme.focus, 1.0));
        }
    }

    let shown = enter(0);
    let rise = (1.0 - shown) * 10.0;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(origin.0 + x, origin.1 + y, w, h);
    canvas.text(&content.tokens, at(PADDING, 12.0 + rise, 190.0, 38.0), LARGE, ink(shown), Align::Left);
    canvas.text(&content.cost, at(PADDING, 24.0 + rise, INNER, 22.0), TITLE, ink(shown), Align::Right);
    canvas.text(content.words.today, at(PADDING, 50.0 + rise, 150.0, 18.0), SMALL, muted(shown), Align::Left);
    canvas.text(
        content.words.value,
        at(PADDING, 50.0 + rise, INNER, 18.0),
        SMALL,
        muted(shown),
        Align::Right,
    );
    if let Some(text) = &content.forecast {
        let shown = enter(1);
        let area = layout.forecast.moved(origin.0, origin.1 + (1.0 - shown) * 10.0);
        canvas.paragraph(text, area, SMALL, muted(shown));
    }

    if content.is_empty {
        let shown = enter(2);
        let button = layout.items.last().map_or(0.0, |item| item.area.y);
        let cat = at((WIDTH - 96.0) / 2.0, button - 140.0 + (1.0 - shown) * 10.0, 96.0, 96.0);
        if let Ok(pixels) = zstd::decode_all(CAT) {
            canvas.image(&pixels, CAT_SIDE, cat, shown);
        }
        canvas.text(
            content.words.empty,
            at(PADDING, button - 38.0, INNER, 22.0),
            STRONG,
            ink(shown),
            Align::Center,
        );
    } else {
        chart(canvas, content, layout, theme, look);
    }

    let rows = layout.items.iter().skip(1);
    for (order, (tool, item)) in content.tools.iter().zip(rows.clone()).enumerate() {
        let shown = enter(order + 4);
        let y = item.area.y + 4.0 + (1.0 - shown) * 10.0;
        let dot = at(PADDING, y + 6.0, 10.0, 10.0);
        canvas.fill(dot, 5.0, Ink(tool_color(&tool.id, theme), shown));
        canvas.text(tool.name, at(PADDING + 18.0, y, 150.0, 22.0), STRONG, ink(shown), Align::Left);
        canvas.text(&tool.tokens, at(PADDING, y, INNER - 90.0, 22.0), BODY, ink(shown), Align::Right);
        canvas.text(&tool.cost, at(PADDING, y, INNER, 22.0), BODY, muted(shown), Align::Right);
        if let Some(model) = &tool.working {
            let wide = canvas.measure(tool.name, STRONG).0;
            let live = at(PADDING + 18.0 + wide + 8.0, y + 7.0, 8.0, 8.0);
            canvas.fill(live, 4.0, Ink(theme.good, shown));
            let text = format!("{}: {model}", content.words.working);
            canvas.text(
                &text,
                at(PADDING + 18.0, y + 20.0, INNER - 18.0, 18.0),
                SMALL,
                Ink(theme.good, shown),
                Align::Left,
            );
        }
    }
    for y in &layout.dividers {
        canvas.fill(at(PADDING, *y, INNER, 1.0), 0.0, Ink(theme.line, enter(6)));
    }
    for (order, (model, item)) in content.models.iter().zip(rows.skip(content.tools.len())).enumerate() {
        let shown = enter(content.tools.len() + order + 5);
        let y = item.area.y + 4.0 + (1.0 - shown) * 10.0;
        canvas.text(&model.name, at(PADDING, y, INNER - 150.0, 18.0), SMALL, ink(shown), Align::Left);
        canvas.text(&model.tokens, at(PADDING, y, INNER - 80.0, 18.0), SMALL, ink(shown), Align::Right);
        canvas.text(&model.share, at(PADDING, y, INNER, 18.0), SMALL, muted(shown), Align::Right);
    }
    if let Some(item) = layout.items.last() {
        let shown = enter(9);
        let area = item.area.moved(origin.0, origin.1);
        canvas.stroke(area, 6.0, 1.0, Ink(theme.edge, shown));
        canvas.text(content.words.open, area.moved(0.0, 7.0), STRONG, ink(shown), Align::Center);
    }
}

fn chart(canvas: &mut Canvas, content: &Content, layout: &Layout, theme: &Theme, look: &Look) {
    let area = layout.chart.moved(MARGIN, MARGIN);
    let peak = content.hours.iter().map(|hour| hour.tokens).max().unwrap_or(0).max(1) as f32;
    let slot = area.w / content.hours.len().max(1) as f32;
    for (index, hour) in content.hours.iter().enumerate() {
        let grown = spring((look.time - 0.06 - index as f32 * 0.012) / RISE);
        let height = (hour.tokens as f32 / peak * CHART).max(2.0) * grown;
        let faded = look.hour.is_some_and(|picked| picked != index);
        let color = if hour.is_future { theme.line } else { theme.activity };
        let bar = Rect::new(area.x + index as f32 * slot, area.y + CHART - height, slot - 2.0, height);
        canvas.fill(bar, 2.0, Ink(color, if faded { 0.4 } else { 1.0 }));
    }
    let text =
        look.hour.and_then(|index| content.hours.get(index)).map_or(&content.busiest, |hour| &hour.text);
    let shown = spring((look.time - 3.0 * STEP) / RISE);
    let caption = Rect::new(area.x, area.y + CHART + 4.0, area.w, 18.0);
    canvas.text(text, caption, SMALL, Ink(theme.muted, shown), Align::Left);
}

#[cfg(test)]
mod tests {
    use chrono::Local;

    use super::*;
    use crate::db::{self, events::UsageEvent, settings::Settings};

    fn sample(empty: bool) -> Content {
        let conn = db::memory();
        let now = Local::now();
        if !empty {
            let event = |key: usize, tool, model: &str, input| UsageEvent {
                key: key.to_string(),
                tool,
                model: model.into(),
                ts: now.timestamp_millis(),
                input,
                ..Default::default()
            };
            let all = [
                event(1, "claude", "claude-opus-5-6", 300_000_000),
                event(2, "codex", "gpt-6.3-astra", 90_000_000),
                event(3, "gemini", "gemini-3.8-flash", 87_600),
            ];
            db::events::upsert(&conn, &all).unwrap();
        }
        let mut content = Content::load(&conn, &Settings::default(), now).unwrap();
        content.forecast = Some("Hari ini diperkirakan berakhir di 515M, kisaran 399M sampai 725M.".into());
        content
    }

    #[test]
    fn rows_never_overlap_and_all_fit_in_the_panel() {
        let mut canvas = Canvas::new(1, 1, 1.25).unwrap();
        for empty in [false, true] {
            let content = sample(empty);
            let found = layout(&mut canvas, &content);
            for pair in found.items.windows(2) {
                assert!(pair[0].area.y + pair[0].area.h <= pair[1].area.y + 0.01);
            }
            let last = found.items.last().unwrap();
            assert_eq!(last.action, Action::Open);
            assert!(last.area.y + last.area.h < found.height);
            assert_eq!(found.items.len(), if empty { 2 } else { 1 + 3 + 3 + 1 });
        }
    }

    /// Menyimpan gambar pratinjau untuk dilihat: `TOKKI_SHOTS=<folder> cargo test draws_preview -- --ignored`
    #[test]
    #[ignore = "menulis gambar"]
    fn draws_preview() {
        let folder = std::path::PathBuf::from(std::env::var("TOKKI_SHOTS").unwrap());
        for (name, theme, empty, time, hour) in [
            ("gelap", &DARK, false, 9.0, None),
            ("terang", &LIGHT, false, 9.0, Some(3)),
            ("kosong", &DARK, true, 9.0, None),
            ("masuk", &DARK, false, 0.2, None),
        ] {
            let content = sample(empty);
            let scale = 1.25;
            let found = layout(&mut Canvas::new(1, 1, scale).unwrap(), &content);
            let size = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
            let mut canvas = Canvas::new(size(WIDTH), size(found.height), scale).unwrap();
            backdrop(&mut canvas, found.height, theme);
            let look = Look { time, glow: vec![0.0, 1.0], focused: Some(2), hour };
            paint(&mut canvas, &content, &found, theme, &look);
            let (width, height) = canvas.size();
            let bytes: Vec<u8> = canvas.pixels().iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
            std::fs::write(folder.join(format!("{name}-{width}x{height}.bgra")), bytes).unwrap();
        }
    }
}
