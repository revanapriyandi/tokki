//! Gambar untuk README dan halaman unduh, digambar aplikasinya sendiri dengan data contoh berbahasa Inggris.
//! Jalankan setelah tampilannya berubah: `cargo test --lib draws_the_site -- --ignored`

use super::*;
use crate::native::app::mascot_image::png;
use crate::usage::range;

const SIZE: (usize, usize) = (2480, 1720);
const SCALE: f32 = 2.0;
const MINUTE: i64 = 60_000;

/// Angka acak yang selalu sama, supaya gambarnya hanya berubah bila tampilannya berubah.
fn chance(seed: i64) -> f64 {
    let mixed = (seed as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (mixed >> 40) as f64 / (1u64 << 24) as f64
}

const WORK: [(&str, &str, &str, f64); 6] = [
    ("claude", "claude-opus-5-6", "C:/work/online-store", 1.0),
    ("codex", "gpt-6.3-astra", "C:/work/cashier-app", 0.62),
    ("claude", "claude-sonnet-5-6", "C:/work/portfolio", 0.4),
    ("gemini", "gemini-3.8-flash", "C:/work/weather-bot", 0.34),
    ("opencode", "claude-haiku-5-5", "C:/work/online-store", 0.18),
    ("claude", "claude-opus-5-6", "C:/work/mobile-app", 0.3),
];

fn usage(now: i64) -> Vec<UsageEvent> {
    let mut all = Vec::new();
    for day in 0..330i64 {
        // Akhir pekan sepi, sesekali libur, dan pemakaiannya tumbuh sepanjang tahun.
        let date = Local::now().date_naive() - Days::new(day as u64);
        let is_weekend = chrono::Datelike::weekday(&date).num_days_from_monday() > 4;
        let is_off = day > 31 && chance(day * 31) < if is_weekend { 0.6 } else { 0.12 };
        if is_off || (235..247).contains(&day) {
            continue;
        }
        let growth = 1.0 - day as f64 / 420.0;
        let mood = (0.45 + chance(day * 17) * 0.9) * growth * if is_weekend { 0.45 } else { 1.0 };
        for (index, (tool, model, project, weight)) in WORK.into_iter().enumerate() {
            let seed = day * 100 + index as i64;
            let start = now - day * 24 * HOUR - ((1.0 + chance(seed) * 9.0) * HOUR as f64) as i64;
            let start = if day == 0 && index < 3 { now - (70 - 20 * index as i64) * MINUTE } else { start };
            let count = 8 + (chance(seed + 7) * 12.0) as i64;
            for part in 0..count {
                let ts = start + part * 5 * MINUTE + if part > count / 2 { 25 * MINUTE } else { 0 };
                if ts > now {
                    continue;
                }
                let size = mood * weight * (0.6 + chance(seed * 50 + part) * 0.8);
                let of = |tokens: f64| (size * tokens) as i64;
                all.push(UsageEvent {
                    key: format!("{day}/{index}/{part}"),
                    tool,
                    model: model.into(),
                    session: format!("session-{day}-{index}"),
                    project: project.into(),
                    ts,
                    input: of(42_000.0),
                    cache_read: of(1_900_000.0),
                    write_5m: of(110_000.0),
                    output: of(26_000.0),
                    thinking: of(9_000.0),
                    ..Default::default()
                });
            }
        }
    }
    all
}

fn person(
    id: &str,
    tool: &'static str,
    plan: &str,
    active: bool,
    limits: Vec<Limit>,
    now: i64,
) -> AccountView {
    let base = account(id, tool, "connected", active, limits, now);
    AccountView { email: format!("{id}@example.com"), plan: Some(plan.into()), ..base }
}

fn sample() -> Window {
    let mut window = Window::new(&DARK);
    let now = Local::now().timestamp_millis();
    window.conn = db::memory();
    for part in usage(now).chunks(2000) {
        db::events::upsert(&window.conn, part).unwrap();
    }
    window.ui = Ui::new(
        Canvas::new(SIZE.0 as i32, SIZE.1 as i32, SCALE).unwrap().with_app_font(),
        &DARK,
        Words::new("en"),
    );
    window.ui.still = true;
    let live = |tool: &str, model: &str, ago: i64| LiveTool {
        tool: tool.into(),
        last_used: now - ago * 1000,
        model: model.into(),
        project: String::new(),
    };
    let state = &mut window.state;
    state.settings =
        Some(Settings { language: "en".into(), monthly_budget: Some(2000.0), ..Default::default() }.into());
    let (five, seven) = ("five_hour", "seven_day");
    state.accounts = Some(
        vec![
            person(
                "alex",
                "claude",
                "max",
                true,
                vec![
                    limit(five, 300, 82.0, now + 90 * MINUTE, now),
                    limit(seven, 10_080, 41.0, now + 82 * HOUR, now),
                ],
                now,
            ),
            person(
                "alex",
                "codex",
                "pro",
                true,
                vec![
                    limit(five, 300, 38.0, now + 140 * MINUTE, now),
                    limit(seven, 10_080, 57.0, now + 60 * HOUR, now),
                ],
                now,
            ),
            person(
                "studio",
                "codex",
                "plus",
                false,
                vec![limit(seven, 10_080, 23.0, now + 120 * HOUR, now)],
                now,
            ),
            person(
                "research",
                "codex",
                "plus",
                false,
                vec![limit(seven, 10_080, 8.0, now + 130 * HOUR, now)],
                now,
            ),
            AccountView {
                email: "personal@example.com".into(),
                ..account("personal", "claude", "pending", false, Vec::new(), now)
            },
        ]
        .into(),
    );
    state.live = vec![live("claude", "claude-opus-5-6", 20), live("codex", "gpt-6.3-astra", 60)];
    state.updates = Updates::default();
    state.days = 30;
    let prices = Prices::load(&window.conn, &state.settings().prices).unwrap();
    let spent = summary::cost_since(&window.conn, range::month_start(Local::now()), &prices).unwrap();
    window.state.month_cost = Some(spent);
    window.state.forecasts = None;
    window.answer();
    window.state.commands.clear();
    window
}

impl Window {
    /// Menyimpan bagian layar ini, dalam piksel logis, ke folder `site`.
    fn publish(&self, name: &str, (x, y, wide, high): (usize, usize, usize, usize)) {
        let scale = SCALE as usize;
        let (x, y, wide, high) = (x * scale, y * scale, wide * scale, high * scale);
        let pixels = self.ui.canvas.pixels();
        let rows = (y..y + high).flat_map(|row| &pixels[row * SIZE.0 + x..row * SIZE.0 + x + wide]);
        let bytes = rows.flat_map(|pixel| [*pixel as u8, (pixel >> 8) as u8, (pixel >> 16) as u8, 255]);
        let picture = png(bytes.collect(), wide, high).unwrap();
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../site");
        std::fs::write(format!("{folder}/{name}.png"), picture).unwrap();
    }
}

#[test]
#[ignore = "menulis gambar"]
fn draws_the_site() {
    let whole = (0, 0, SIZE.0 / 2, SIZE.1 / 2);
    let mut window = sample();
    window.state.view = View::Overview;
    window.settle();
    window.publish("app", whole);
    window.frame(Input { mouse: Some((600.0, 500.0)), wheel: -5000.0, ..Default::default() });
    window.settle();
    // Kalender setahun dan laporan mingguan saja.
    window.publish("activity", (20, 184, 1200, 620));
    window.state.view = View::Limits;
    window.settle();
    window.publish("limits", whole);
}
