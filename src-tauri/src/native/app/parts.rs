//! Potongan tampilan yang dipakai beberapa tab.

use accesskit::Role;

use super::super::canvas::{Align, Picture, Rect};
use super::super::theme::{BODY, EMPTY, FIGURE, SMALL, STRONG, Theme, mix};
use super::super::ui::{Button, Node, Press, Ui, id};
use super::super::words::{Words, mask_email};
use super::model::State;
use crate::accounts::Origin;
use crate::accounts::view::AccountView;
use crate::db::settings::Settings;

/// Urutan tetap, supaya warna mengikuti alat dan bukan peringkatnya.
pub const USAGE_TOOLS: [&str; 9] =
    ["claude", "codex", "opencode", "copilot", "gemini", "qwen", "kilo", "hermes", "pi"];
/// Satu AI di dialog Hubungkan akun, dengan semua cara yang tersedia untuknya.
#[derive(Debug, PartialEq)]
pub struct Brand {
    pub name: &'static str,
    /// Aplikasi atau langganan, bukan sekadar penyedia API.
    pub is_app: bool,
    /// `claude`, `codex`, `github`, atau kosong bila tidak ada loginnya.
    pub login: &'static str,
    /// Penyedia kunci API, atau kosong.
    pub key: &'static str,
    /// Alat yang terbaca sendiri dari komputer ini, atau kosong.
    pub local: &'static str,
    /// Alamat bawaan bila ini server di komputer sendiri. Kuncinya boleh kosong.
    pub url: &'static str,
}

const fn brand(
    name: &'static str,
    is_app: bool,
    login: &'static str,
    key: &'static str,
    local: &'static str,
) -> Brand {
    Brand { name, is_app, login, key, local, url: "" }
}

const fn gateway(name: &'static str, url: &'static str) -> Brand {
    Brand { name, is_app: false, login: "", key: "custom-api", local: "", url }
}

impl Brand {
    /// Nama yang dipakai mencari logonya.
    pub fn logo(&self) -> &'static str {
        if !self.url.is_empty() {
            return self.name;
        }
        [self.local, self.login, self.key].into_iter().find(|name| !name.is_empty()).unwrap_or("")
    }
}

pub const BRANDS: &[Brand] = &[
    brand("Claude", true, "claude", "anthropic-api", ""),
    brand("Codex", true, "codex", "openai-api", ""),
    brand("Gemini", true, "", "gemini-api", "gemini"),
    brand("GitHub Copilot", true, "github", "", ""),
    brand("Antigravity", true, "", "", "antigravity"),
    brand("Qwen", true, "", "qwen-api", "qwen"),
    brand("Kimi Code", true, "", "kimi-code-api", ""),
    brand("OpenCode", true, "", "", "opencode"),
    brand("Kilo Code", true, "", "", "kilo"),
    brand("Hermes", true, "", "", "hermes"),
    brand("Pi", true, "", "", "pi"),
    brand("OpenRouter", false, "", "openrouter-api", ""),
    brand("DeepSeek", false, "", "deepseek-api", ""),
    brand("xAI (Grok)", false, "", "xai-api", ""),
    brand("Mistral", false, "", "mistral-api", ""),
    brand("Groq", false, "", "groq-api", ""),
    brand("Kimi (Moonshot)", false, "", "moonshot-api", ""),
    brand("Z.ai (GLM)", false, "", "zai-api", ""),
    brand("MiniMax", false, "", "minimax-api", ""),
    brand("Cohere", false, "", "cohere-api", ""),
    brand("Together AI", false, "", "together-api", ""),
    brand("Fireworks AI", false, "", "fireworks-api", ""),
    brand("Cerebras", false, "", "cerebras-api", ""),
    brand("Hugging Face", false, "", "huggingface-api", ""),
    brand("Custom API", false, "", "custom-api", ""),
    gateway("OmniRoute", "http://localhost:20128/v1"),
    gateway("9router", "http://localhost:20128/v1"),
    gateway("LiteLLM", "http://localhost:4000/v1"),
    gateway("LM Studio", "http://localhost:1234/v1"),
    gateway("Ollama", "http://localhost:11434/v1"),
    gateway("Jan", "http://localhost:1337/v1"),
];

pub fn tool_name(tool: &str) -> &str {
    match tool {
        "claude" => "Claude Code",
        "codex" => "Codex",
        "opencode" => "OpenCode",
        "copilot" => "Copilot",
        "gemini" => "Gemini CLI",
        "qwen" => "Qwen Code",
        "kilo" => "Kilo Code",
        "hermes" => "Hermes",
        "pi" => "Pi",
        "antigravity" => "Antigravity",
        "openai-api" => "OpenAI API",
        "anthropic-api" => "Anthropic API",
        "gemini-api" => "Gemini API",
        "openrouter-api" => "OpenRouter",
        "deepseek-api" => "DeepSeek",
        "xai-api" => "xAI (Grok)",
        "mistral-api" => "Mistral",
        "groq-api" => "Groq",
        "moonshot-api" => "Kimi (Moonshot)",
        "zai-api" => "Z.ai (GLM)",
        "qwen-api" => "Qwen (Alibaba Cloud)",
        "cohere-api" => "Cohere",
        "together-api" => "Together AI",
        "fireworks-api" => "Fireworks AI",
        "cerebras-api" => "Cerebras",
        "kimi-code-api" => "Kimi Code",
        "minimax-api" => "MiniMax",
        "custom-api" => "Custom API",
        "huggingface-api" => "Hugging Face",
        other => other,
    }
}

pub fn email(account: &AccountView, settings: &Settings) -> String {
    if settings.hide_emails { mask_email(&account.email) } else { account.email.clone() }
}

/// Baris kedua sebuah akun: alat, paket, asal login, dan apakah sedang dipakai.
pub fn account_line(account: &AccountView, words: Words) -> String {
    let plan = account.plan.as_deref().map(|plan| match plan {
        "pro" => "Pro",
        "max" => "Max",
        "free" => "Free",
        "plus" => "Plus",
        "team" => "Team",
        other => other,
    });
    let origin = match account.origin {
        Origin::Detected => None,
        Origin::Login => Some("origin.login"),
        Origin::File => Some("origin.file"),
        Origin::Key => Some("origin.key"),
        Origin::Github => Some("origin.github"),
    };
    let active = account.active.then(|| words.t("connections.active"));
    let all = [Some(tool_name(account.tool)), plan, origin.map(|key| words.t(key)), active];
    all.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// Nama dan keterangan akun, tinggi 39.
pub fn account_name(ui: &mut Ui, account: &AccountView, settings: &Settings, x: f32, y: f32, width: f32) {
    let (name, line) = (email(account, settings), account_line(account, ui.words));
    let shift = if ui.logo(
        if account.tool == "custom-api" { &account.email } else { account.tool },
        Rect::new(x, y, 24.0, 39.0),
        22.0,
        ui.theme.ink,
    ) {
        36.0
    } else {
        0.0
    };
    let (x, width) = (x + shift, width - shift);
    let first = Rect::new(x, y, width, 21.0);
    ui.left(&name, first, STRONG, ui.theme.ink);
    ui.left(&line, Rect::new(x, y + 21.0, width, 18.0), SMALL, ui.theme.muted);
    ui.say(Role::Label, &format!("{name}, {line}"), Rect::new(x, y, width, 39.0));
}

/// Warna isi dan warna teks sebuah tingkat pemakaian.
pub fn level(used: f64, settings: &Settings, theme: &Theme) -> u32 {
    if used >= settings.critical_percent {
        theme.bad_fill
    } else if used >= settings.warn_percent {
        theme.warn_fill
    } else {
        theme.good_fill
    }
}

/// Pengukur datar. Isinya tumbuh saat muncul dan bergerak saat nilainya berubah.
pub fn meter(
    ui: &mut Ui,
    name: impl std::hash::Hash,
    area: Rect,
    used: f64,
    color: u32,
    label: &str,
    text: &str,
) {
    let radius = area.h / 2.0;
    let id = id(("pengukur", name));
    ui.fill(area, radius, mix(color, 0.24, ui.theme.bg));
    let share = ui.ease_from(id, 0.0, (used / 100.0).clamp(0.0, 1.0) as f32, 9.0);
    if share > 0.0 {
        ui.fill(Rect { w: (area.w * share).max(area.h), ..area }, radius, color);
    }
    let mut node = Node::new(Role::Meter, label).value(text);
    node.range = Some([used.clamp(0.0, 100.0), 0.0, 100.0]);
    ui.node(id, area, node);
}

/// Jarak antardenyut dalam detik.
const PULSE: f64 = 6.0;

/// Titik berdenyut untuk alat yang sedang bekerja.
pub fn live_dot(ui: &mut Ui, cx: f32, cy: f32) {
    let theme = ui.theme;
    // Setiap denyut menggambar ulang jendelanya, jadi hanya sebentar, jarang, dan 25 bingkai per detik.
    let beat = (ui.clock % PULSE) as f32;
    if !ui.still && ui.is_active && ui.is_visible(Rect::new(cx - 8.0, cy - 8.0, 16.0, 16.0)) {
        if beat < 1.0 {
            let size = 4.0 + 4.0 * super::super::view::spring(beat);
            let ring = Rect::new(cx - size, cy - size, 2.0 * size, 2.0 * size);
            ui.wash(ring, size, theme.good_fill, 0.6 * (1.0 - beat));
        }
        ui.wake = ui.wake.min(if beat < 1.0 { 0.04 } else { PULSE - f64::from(beat) });
    }
    ui.fill(Rect::new(cx - 4.0, cy - 4.0, 8.0, 8.0), 4.0, theme.good_fill);
}

/// Pesan dengan satu tindakan. Mengembalikan tepi bawahnya dan apakah tombolnya diklik.
pub fn notice(ui: &mut Ui, x: f32, y: f32, width: f32, text: &str, action: Option<&str>) -> (f32, bool) {
    let wide = action.map_or(0.0, |label| ui.button_width(&Button::new(label)) + 16.0);
    let inner = width - 32.0 - wide;
    let height = ui.canvas.paragraph_height(text, BODY, inner);
    let area = Rect::new(x, y, width, (height + 20.0).max(if action.is_some() { 52.0 } else { 0.0 }));
    ui.fill(area, 8.0, ui.theme.sunken);
    ui.paragraph(text, x + 16.0, y + (area.h - height) / 2.0, inner, BODY, ui.theme.ink);
    let clicked = action.is_some_and(|label| {
        ui.button(
            ("tindakan", text),
            area.right() - wide,
            y + (area.h - 32.0) / 2.0,
            0.0,
            &Button::new(label),
        )
    });
    (area.bottom(), clicked)
}

#[derive(Clone, Copy, Hash)]
pub enum Cat {
    Sleep,
    Calm,
    Curious,
}

impl Cat {
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Sleep => include_bytes!("../assets/cat-sleep.zst"),
            Self::Calm => include_bytes!("../assets/cat-calm.zst"),
            Self::Curious => include_bytes!("../assets/cat-curious.zst"),
        }
    }
}

/// Keadaan kosong bergambar. `actions` adalah langkah yang mengisinya; hasilnya tombol yang diklik.
pub fn empty_state(
    ui: &mut Ui,
    area: Rect,
    cat: Cat,
    title: &str,
    hint: &str,
    actions: &[Button],
    small: bool,
) -> (f32, Option<usize>) {
    let time = ui.scene(id(("kosong", title)), ());
    let (side, mut y) = if small { (96.0, area.y + 24.0) } else { (176.0, area.y + 56.0) };
    let middle = area.x + area.w / 2.0;
    ui.rise(time, 0, |ui| {
        let floor = Rect::new(middle - side / 2.0 + 8.0, y + side * 0.38, side - 16.0, side * 0.6);
        ui.fill(floor, floor.h / 2.0, ui.theme.sunken);
        let side_pixels = super::super::view::CAT_SIDE;
        if let Ok(pixels) = zstd::decode_all(cat.bytes()) {
            let picture = Picture { key: id(cat), pixels: &pixels, width: side_pixels, height: side_pixels };
            ui.picture(&picture, Rect::new(middle - side / 2.0, y, side, side));
        }
        y += side + if small { 8.0 } else { 12.0 };
        let line = Rect::new(area.x, y, area.w, 24.0);
        ui.text(title, line, if small { STRONG } else { EMPTY }, ui.theme.ink, Align::Center);
        ui.say(Role::Heading, title, line);
        y += 30.0;
        if !hint.is_empty() {
            let wide = ui.width(hint, BODY).min(440.0).min(area.w) + 2.0;
            y += ui.paragraph(hint, middle - wide / 2.0, y, wide, BODY, ui.theme.muted) + 16.0;
        }
        let total: f32 = actions.iter().map(|action| ui.button_width(action) + 8.0).sum::<f32>() - 8.0;
        let mut x = middle - total / 2.0;
        let mut clicked = None;
        for (index, action) in actions.iter().enumerate() {
            let wide = ui.button_width(action);
            if ui.button(("langkah", title, index), x, y, wide, action) {
                clicked = Some(index);
            }
            x += wide + 8.0;
        }
        if !actions.is_empty() {
            y += 32.0;
        }
        (y + if small { 24.0 } else { 56.0 }, clicked)
    })
}

/// Pasangan nama dan nilai yang memenuhi lebar yang ada. Mengembalikan tepi bawahnya.
pub fn facts(ui: &mut Ui, x: f32, y: f32, width: f32, items: &[(String, String)]) -> f32 {
    let columns = (((width + 24.0) / 174.0) as usize).max(1);
    let wide = (width + 24.0) / columns as f32 - 24.0;
    let mut top = y;
    for row in items.chunks(columns) {
        let mut tallest: f32 = 0.0;
        for (column, (label, value)) in row.iter().enumerate() {
            let left = x + column as f32 * (wide + 24.0);
            ui.left(label, Rect::new(left, top, wide, 18.0), SMALL, ui.theme.muted);
            let height = ui.canvas.paragraph_height(value, BODY, wide);
            let place = Rect::new(left, top + 18.0, wide, height + 1.0);
            if ui.is_visible(place) {
                ui.paragraph(value, left, top + 18.0, wide, BODY, ui.theme.ink);
                ui.nodes.pop();
            }
            ui.say(Role::Label, &format!("{label}: {value}"), place);
            tallest = tallest.max(height + 18.0);
        }
        top += tallest + 12.0;
    }
    top - 12.0
}

/// Angka besar dengan namanya, dalam kolom yang sama lebar.
pub fn figures(ui: &mut Ui, x: f32, y: f32, width: f32, time: f64, items: &[(&str, String)]) -> f32 {
    let wide = (width + 24.0) / items.len().max(1) as f32 - 24.0;
    for (index, (label, value)) in items.iter().enumerate() {
        let left = x + index as f32 * (wide + 24.0);
        ui.rise(time, index, |ui| {
            ui.left(label, Rect::new(left, y, wide, 21.0), BODY, ui.theme.muted);
            let place = Rect::new(left, y + 22.0, wide, 30.0);
            ui.left(value, place, FIGURE, ui.theme.ink);
            ui.say(Role::Label, &format!("{label}: {value}"), place);
        });
    }
    y + 52.0
}

/// Tombol di bawah daftar yang dipotong. Mengembalikan tepi bawahnya.
pub fn show_all(
    ui: &mut Ui,
    state: &mut State,
    list: &'static str,
    count: usize,
    visible: usize,
    x: f32,
    y: f32,
) -> f32 {
    if count <= visible {
        return y;
    }
    let open = state.show_all.contains(list);
    let text = if open {
        ui.words.t("breakdown.less").to_owned()
    } else {
        ui.words.fill("breakdown.all", &[("count", &count.to_string())])
    };
    if ui.button(("semua", list), x, y + 8.0, 0.0, &Button::new(&text).quiet().expanded(open)) {
        state.toggle_all(list);
    }
    y + 40.0
}

pub fn shown_count(state: &State, list: &'static str, count: usize, visible: usize) -> usize {
    if state.show_all.contains(list) { count } else { count.min(visible) }
}

/// Kerangka abu-abu sebelum datanya datang. Muncul setelah jeda singkat supaya muatan yang cepat tidak berkedip.
pub fn skeleton(ui: &mut Ui, blocks: &[Rect]) {
    let time = ui.scene(id("kerangka"), ());
    ui.moving |= time < 60.0;
    if time < 0.15 {
        return;
    }
    let pulse = if ui.still { 1.0 } else { 0.75 + 0.25 * (time * 3.0).cos() as f32 };
    for area in blocks {
        ui.wash(*area, 6.0, ui.theme.sunken, pulse);
    }
    let area = blocks.first().copied().unwrap_or_default();
    ui.status("memuat", ui.words.t("app.loading"), area);
}

pub fn list_skeleton(ui: &mut Ui, area: Rect, rows: usize, title: bool) -> f32 {
    let mut blocks = Vec::new();
    let mut y = area.y;
    if title {
        blocks.push(Rect::new(area.x, y, 288.0, 32.0));
        y += 64.0;
    }
    for _ in 0..rows {
        blocks.push(Rect::new(area.x, y, area.w, 48.0));
        y += 60.0;
    }
    skeleton(ui, &blocks);
    y
}

/// Teks yang bisa diklik, bergaris bawah.
pub fn link(ui: &mut Ui, name: impl std::hash::Hash, text: &str, area: Rect, underlined: bool) -> Press {
    let wide = ui.width(text, STRONG).min(area.w);
    let place = Rect::new(area.x, area.y, wide, area.h);
    let press = ui.press(id(name), place, 4.0, Node::new(Role::Button, text));
    ui.left(text, Rect { w: area.w.min(wide + 1.0), ..place }, STRONG, ui.theme.ink);
    if underlined {
        let color = mix(ui.theme.ink, press.glow, ui.theme.edge);
        ui.fill(Rect::new(area.x, area.y + area.h / 2.0 + 9.0, wide, 1.0), 0.0, color);
    }
    press
}
