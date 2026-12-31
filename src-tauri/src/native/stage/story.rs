//! Kilas balik satu tahun, halaman demi halaman, di panel tengah panggung. Gambar yang disimpan tidak memuat nama
//! proyek, supaya aman dibagikan.

use std::sync::atomic::{AtomicBool, Ordering};

use accesskit::Role;
use tauri::AppHandle;

use super::super::app::header::logo;
use super::super::app::mascot_image;
use super::super::canvas::{Align, Canvas, Font, Picture, Rect};
use super::super::mascot::Kind;
use super::super::mascot::actor::{PORTRAIT, portrait};
use super::super::theme::{BODY, DARK, HEAD, SMALL, STRONG, TITLE, tool_color};
use super::super::ui::{Input, Ui, id, keys};
use super::super::words::{Words, folder_name};
use super::show::{Choice, Form, PANEL, Phase, bounce, links, pill, smooth, text};
use super::{About, Host, Scene, perform};
use crate::commands;
use crate::usage::recap::{Rank, Recap};

const ORANGE: u32 = 0xe76624;
const MUTED: u32 = 0xb4b4b8;
const TRACK: u32 = 0x2c2c2e;
const YEAR: Font = Font { size: 128.0, weight: 650 };
const BIG: Font = Font { size: 84.0, weight: 650 };
const LINE: Font = Font { size: 26.0, weight: 600 };
const NAV: f32 = 474.0;
/// Pembuka, token, irama, jam, model, proyek, dan rangkumannya.
pub const PAGES: usize = 7;

/// Kapan penggunanya paling giat, untuk julukannya.
pub fn persona(hours: &[i64; 24]) -> &'static str {
    let spans: [(&str, [usize; 2]); 4] =
        [("morning", [5, 11]), ("day", [11, 17]), ("evening", [17, 22]), ("night", [22, 29])];
    let pace = |[from, to]: [usize; 2]| {
        (from..to).map(|hour| hours[hour % 24] as f64).sum::<f64>() / (to - from) as f64
    };
    spans.into_iter().max_by(|a, b| pace(a.1).total_cmp(&pace(b.1))).map_or("day", |one| one.0)
}

fn heading(ui: &mut Ui, since: f64, title: &str) {
    ui.rise(since, 0, |ui| text(ui, title, 64.0, LINE, ui.theme.ink));
}

/// `since` dihitung sejak halamannya terbuka.
pub fn draw(ui: &mut Ui, recap: &Recap, page: usize, since: f32, saved: Option<bool>) -> Option<Choice> {
    ui.canvas.clear();
    let words = ui.words;
    let year = recap.year.to_string();
    let seconds = f64::from(since);
    if page > 0 {
        text(ui, &words.fill("recap.title", &[("year", &year)]), 4.0, BODY, MUTED);
        for index in 0..PAGES {
            let bar = Rect::new(PANEL.0 / 2.0 - 138.0 + index as f32 * 40.0, 36.0, 36.0, 3.0);
            ui.fill(bar, 1.5, TRACK);
            let filled = if index < page {
                1.0
            } else if index == page {
                smooth(since * 2.0)
            } else {
                0.0
            };
            ui.fill(Rect { w: bar.w * filled, ..bar }, 1.5, ui.theme.ink);
        }
    }
    match page {
        0 => opening(ui, &year, since),
        1 => tokens(ui, recap, since),
        2 => rhythm(ui, recap, since),
        3 => clock(ui, recap, since),
        4 => ranking(ui, words.t("recap.models"), &recap.models, |name| name.to_owned(), since),
        5 => ranking(
            ui,
            words.t("recap.projects"),
            &recap.projects,
            |path| folder_name(path).to_owned(),
            since,
        ),
        _ => summary(ui, recap, since),
    }
    let mut choice = None;
    let is_last = page + 1 == PAGES;
    ui.rise(seconds - 0.4, 3, |ui| {
        let label = match (page, saved) {
            (0, _) => "recap.start",
            _ if !is_last => "recap.next",
            (_, None) => "recap.save",
            (_, Some(true)) => "recap.saved",
            (_, Some(false)) => "recap.saveFailed",
        };
        if pill(ui, words.t(label), PANEL.0 / 2.0, NAV) {
            choice = Some(if is_last { Choice::Save } else { Choice::Next });
        }
        let back = if page == 0 { "app.close" } else { "stage.back" };
        let labels = if is_last { vec![words.t(back), words.t("app.close")] } else { vec![words.t(back)] };
        match links(ui, &labels, NAV + 54.0) {
            Some(0) if page > 0 => choice = Some(Choice::Previous),
            Some(_) => choice = Some(Choice::Close),
            None => {}
        }
    });
    // Tombol yang sedang difokus sudah mengambil Enter-nya sendiri.
    if !is_last && (ui.key(keys::RIGHT) || ui.key(keys::ENTER) || ui.key(keys::SPACE)) {
        choice = choice.or(Some(Choice::Next));
    }
    if page > 0 && ui.key(keys::LEFT) {
        choice = Some(Choice::Previous);
    }
    if ui.key(keys::ESCAPE) {
        choice = Some(Choice::Close);
    }
    choice
}

fn opening(ui: &mut Ui, year: &str, since: f32) {
    let wides: Vec<f32> = year.chars().map(|letter| ui.width(&letter.to_string(), YEAR) - 2.0).collect();
    let mut x = (PANEL.0 - wides.iter().sum::<f32>()) / 2.0;
    let line = Rect::new(0.0, 110.0, PANEL.0, 156.0);
    ui.clipped(line, |ui| {
        for (index, letter) in year.chars().enumerate() {
            let shown = bounce((since - 0.9 - index as f32 * 0.09) * 1.3);
            let place = Rect::new(x, line.y + (1.0 - shown) * 170.0, wides[index] + 24.0, 150.0);
            ui.left(&letter.to_string(), place, YEAR, if index < 2 { ui.theme.ink } else { ORANGE });
            x += wides[index];
        }
    });
    ui.say(Role::Heading, year, line);
    let words = ui.words;
    let seconds = f64::from(since - 1.3);
    ui.rise(seconds, 0, |ui| text(ui, words.t("recap.lead"), 286.0, LINE, ui.theme.ink));
    ui.rise(seconds, 1, |ui| text(ui, words.t("recap.private"), 334.0, BODY, MUTED));
}

/// Menghitung naik dengan cepat, lalu pelan di akhir.
fn counted(value: i64, since: f32) -> i64 {
    if since >= 1.6 { value } else { (value as f64 * f64::from(smooth(since / 1.6))) as i64 }
}

fn tokens(ui: &mut Ui, recap: &Recap, since: f32) {
    let words = ui.words;
    let seconds = f64::from(since);
    heading(ui, seconds, words.t("recap.tokens"));
    let shown = words.compact(counted(recap.totals.tokens, since - 0.2));
    let line = Rect::new(0.0, 128.0, PANEL.0, 104.0);
    ui.text(&shown, line, BIG, ORANGE, Align::Center);
    ui.say(Role::Label, &words.compact(recap.totals.tokens), line);
    let facts = [
        ("recap.cost", words.money(recap.totals.cost)),
        ("totals.requests", words.number(recap.totals.requests)),
        ("report.sessions", words.number(recap.sessions)),
    ];
    figures(ui, &facts, 276.0, since - 0.5);
    let first = words.fill("recap.since", &[("day", &words.day(recap.first_day))]);
    ui.rise(seconds - 0.8, 3, |ui| text(ui, &first, 380.0, BODY, MUTED));
}

/// Angka berjajar dengan namanya di bawah.
fn figures(ui: &mut Ui, facts: &[(&str, String)], y: f32, since: f32) {
    let wide = PANEL.0 / facts.len() as f32;
    for (index, (key, value)) in facts.iter().enumerate() {
        ui.rise(f64::from(since), index, |ui| {
            let area = Rect::new(index as f32 * wide, y, wide, 36.0);
            let name = ui.words.t(key);
            ui.text(value, area, LINE, ui.theme.ink, Align::Center);
            ui.text(name, area.moved(0.0, 38.0), SMALL, MUTED, Align::Center);
            ui.say(Role::Label, &format!("{name}: {value}"), area);
        });
    }
}

fn months(ui: &mut Ui, recap: &Recap, area: Rect, since: f32) {
    let most = recap.months.iter().copied().max().unwrap_or(0).max(1);
    let step = area.w / 12.0;
    for (index, tokens) in recap.months.iter().enumerate() {
        let shown = bounce((since - index as f32 * 0.05) * 1.6).max(0.0);
        let high = ((*tokens as f32 / most as f32) * (area.h - 28.0) * shown).max(3.0);
        let x = area.x + index as f32 * step;
        let bar = Rect::new(x + 6.0, area.bottom() - 24.0 - high, step - 12.0, high);
        ui.fill(
            bar,
            5.0,
            if *tokens == most {
                ORANGE
            } else if *tokens > 0 {
                0x8a8a90
            } else {
                TRACK
            },
        );
        let name = &ui.words.month(index)[..3];
        ui.text(name, Rect::new(x, area.bottom() - 18.0, step, 18.0), SMALL, MUTED, Align::Center);
    }
}

fn rhythm(ui: &mut Ui, recap: &Recap, since: f32) {
    let words = ui.words;
    heading(ui, f64::from(since), words.t("recap.rhythm"));
    months(ui, recap, Rect::new(90.0, 122.0, PANEL.0 - 180.0, 190.0), since - 0.3);
    let facts = [
        ("recap.active", words.number(recap.active as i64)),
        ("recap.longest", words.number(recap.longest as i64)),
        ("recap.busiest", words.day(recap.busiest_day)),
    ];
    figures(ui, &facts, 346.0, since - 0.7);
    let note = words.fill("recap.busiestTokens", &[("tokens", &words.compact(recap.busiest_tokens))]);
    ui.rise(f64::from(since) - 1.0, 3, |ui| text(ui, &note, 424.0, SMALL, MUTED));
}

fn clock(ui: &mut Ui, recap: &Recap, since: f32) {
    let words = ui.words;
    let name = persona(&recap.hours);
    heading(ui, f64::from(since), words.t(&format!("recap.persona.{name}")));
    let (x, y) = (PANEL.0 / 2.0, 268.0);
    let most = recap.hours.iter().copied().max().unwrap_or(0).max(1);
    let point = |angle: f32, far: f32| (x + angle.sin() * far, y - angle.cos() * far);
    let mut peak = 0;
    for (hour, tokens) in recap.hours.iter().enumerate() {
        if *tokens == most {
            peak = hour;
        }
        let angle = hour as f32 / 24.0 * std::f32::consts::TAU;
        let shown = bounce((since - 0.3 - hour as f32 * 0.025) * 1.5).max(0.0);
        let long = 5.0 + (*tokens as f32 / most as f32).sqrt() * 62.0 * shown;
        let color = if *tokens == most {
            ORANGE
        } else if *tokens > 0 {
            0x8a8a90
        } else {
            TRACK
        };
        ui.line(&[point(angle, 62.0), point(angle, 62.0 + long)], 9.0, color);
        if hour % 6 == 0 {
            let (left, top) = point(angle, 148.0);
            let place = Rect::new(left - 20.0, top - 9.0, 40.0, 18.0);
            ui.text(&format!("{hour:02}"), place, SMALL, MUTED, Align::Center);
        }
    }
    let middle = Rect::new(x - 50.0, y - 18.0, 100.0, 36.0);
    ui.text(&format!("{peak:02}.00"), middle, TITLE, ui.theme.ink, Align::Center);
    let hint = words.t(&format!("recap.personaHint.{name}"));
    ui.rise(f64::from(since) - 0.7, 3, |ui| text(ui, hint, 432.0, BODY, MUTED));
}

fn ranking(ui: &mut Ui, title: &str, ranks: &[Rank], name: fn(&str) -> String, since: f32) {
    heading(ui, f64::from(since), title);
    if ranks.is_empty() {
        return text(ui, ui.words.t("recap.nothing"), 240.0, BODY, MUTED);
    }
    let most = ranks[0].tokens.max(1) as f32;
    let (left, wide) = (110.0, PANEL.0 - 220.0);
    for (index, rank) in ranks.iter().enumerate() {
        ui.rise(f64::from(since) - 0.2, index, |ui| {
            let y = 128.0 + index as f32 * 60.0;
            let line = Rect::new(left, y, wide, 24.0);
            let (name, tokens) = (name(&rank.name), ui.words.compact(rank.tokens));
            ui.left(&name, Rect { w: wide - 100.0, ..line }, HEAD, ui.theme.ink);
            ui.right(&tokens, line, STRONG, MUTED);
            ui.say(Role::Label, &format!("{name}: {tokens}"), line);
            let shown = smooth((since - 0.35 - index as f32 * 0.09) / 0.7);
            let bar = Rect::new(left, y + 31.0, wide, 8.0);
            ui.fill(bar, 4.0, TRACK);
            let long = (wide * rank.tokens as f32 / most * shown).max(8.0);
            ui.fill(Rect { w: long, ..bar }, 4.0, tool_color(&rank.tool, ui.theme));
        });
    }
}

fn facts(words: Words, recap: &Recap) -> [(&'static str, String); 6] {
    let best = recap.models.first().map_or(String::new(), |one| one.name.clone());
    [
        ("breakdown.tokens", words.compact(recap.totals.tokens)),
        ("recap.cost", words.money(recap.totals.cost)),
        ("recap.active", words.number(recap.active as i64)),
        ("recap.longest", words.number(recap.longest as i64)),
        ("recap.model", best),
        ("recap.style", words.t(&format!("recap.persona.{}", persona(&recap.hours))).to_owned()),
    ]
}

fn summary(ui: &mut Ui, recap: &Recap, since: f32) {
    let words = ui.words;
    let title = words.fill("recap.thanks", &[("year", &recap.year.to_string())]);
    heading(ui, f64::from(since), &title);
    for (index, (key, value)) in facts(words, recap).into_iter().enumerate() {
        ui.rise(f64::from(since) - 0.2, index, |ui| {
            let (column, row) = ((index % 2) as f32, (index / 2) as f32);
            let area = Rect::new(90.0 + column * 276.0, 124.0 + row * 88.0, 264.0, 76.0);
            ui.wash(area, 12.0, 0xffffff, 0.06);
            let name = words.t(key);
            ui.left(name, Rect::new(area.x + 16.0, area.y + 12.0, 232.0, 18.0), SMALL, MUTED);
            let line = Rect::new(area.x + 16.0, area.y + 33.0, 232.0, 30.0);
            let font = if ui.width(&value, LINE) > line.w { HEAD } else { LINE };
            ui.left(&value, line, font, ui.theme.ink);
            ui.say(Role::Label, &format!("{name}: {value}"), area);
        });
    }
    ui.rise(f64::from(since) - 0.6, 3, |ui| text(ui, words.t("recap.saveHint"), 402.0, SMALL, MUTED));
}

/// Gambar 2400 kali 1260 piksel untuk dibagikan, sebagai bita BGRA.
pub fn image(recap: &Recap, words: Words) -> windows::core::Result<(Vec<u8>, usize, usize)> {
    let canvas = Canvas::new(2400, 1260, 2.0)?.with_app_font();
    let mut ui = Ui::new(canvas, &DARK, words);
    ui.still = true;
    let kiko = portrait(Kind::Rabbit, "white", "party");
    ui.frame(Input::default(), 10.0, |ui| {
        ui.canvas.flood(0x0f0f11);
        logo(ui, Rect::new(56.0, 48.0, 36.0, 36.0));
        let title = words.fill("recap.title", &[("year", &recap.year.to_string())]);
        ui.left(&title, Rect::new(108.0, 46.0, 700.0, 40.0), TITLE, ui.theme.ink);
        let tokens = words.fill("context.tokens", &[("tokens", &words.compact(recap.totals.tokens))]);
        ui.left(&tokens, Rect::new(56.0, 112.0, 760.0, 104.0), BIG, ORANGE);
        for (index, (key, value)) in facts(words, recap).into_iter().skip(1).enumerate() {
            let (column, row) = ((index % 3) as f32, (index / 3) as f32);
            let area = Rect::new(56.0 + column * 250.0, 236.0 + row * 78.0, 238.0, 66.0);
            ui.left(words.t(key), Rect { h: 18.0, ..area }, SMALL, MUTED);
            let line = Rect::new(area.x, area.y + 20.0, area.w, 34.0);
            let font = if ui.width(&value, LINE) > line.w { STRONG } else { LINE };
            ui.left(&value, line, font, ui.theme.ink);
        }
        months(ui, recap, Rect::new(50.0, 410.0, 740.0, 172.0), 10.0);
        if let Some(pixels) = &kiko {
            let (width, height) = PORTRAIT;
            let place = Rect::new(836.0, 168.0, 320.0, 320.0 * height as f32 / width as f32);
            ui.picture(&Picture { key: id("kiko kilas balik"), pixels, width, height }, place);
        }
        ui.right("Tokki", Rect::new(836.0, 550.0, 308.0, 30.0), HEAD, MUTED);
    });
    let (width, height) = ui.canvas.size();
    let bytes = ui.canvas.pixels().iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
    Ok((bytes, width as usize, height as usize))
}

struct Keeper {
    app: AppHandle,
    recap: Recap,
    words: Words,
}

impl Host for Keeper {
    fn start(&mut self, _: &Form) -> bool {
        false
    }

    fn progress(&mut self) -> Option<bool> {
        None
    }

    fn save(&mut self) -> bool {
        let png = image(&self.recap, self.words)
            .and_then(|(pixels, width, height)| mascot_image::png(pixels, width, height));
        png.is_ok_and(|png| commands::write_report(&self.app, &png).is_ok())
    }
}

static IS_OPEN: AtomicBool = AtomicBool::new(false);

/// Hanya satu pertunjukan pada satu waktu. Kembali setelah ditutup, jadi panggil dari thread lain.
pub fn tell(app: &AppHandle, recap: Recap, language: &str) {
    if IS_OPEN.swap(true, Ordering::Relaxed) {
        return;
    }
    let words = Words::new(language);
    let mut host = Keeper { app: app.clone(), recap: recap.clone(), words };
    let scene =
        Scene { first: Phase::Story(0), about: About::default(), form: Form::default(), recap: Some(recap) };
    if let Err(error) = perform(words, scene, &mut host) {
        eprintln!("kilas balik gagal dibuka: {error}");
    }
    IS_OPEN.store(false, Ordering::Relaxed);
}

#[cfg(test)]
pub fn sample() -> Recap {
    let rank = |name: &str, tool: &str, tokens| Rank { name: name.into(), tool: tool.into(), tokens };
    let mut recap = Recap {
        year: 2026,
        sessions: 842,
        first_day: 1_772_300_000_000,
        active: 187,
        longest: 46,
        busiest_day: 1_797_300_000_000,
        busiest_tokens: 912_000_000,
        months: [0, 0, 120, 310, 280, 540, 760, 690, 980, 1240, 1630, 2100].map(|one| one * 1_000_000),
        tools: vec![rank("claude", "claude", 6_100_000_000)],
        models: vec![
            rank("claude-opus-5-6", "claude", 5_200_000_000),
            rank("gpt-6.3-astra", "codex", 1_900_000_000),
            rank("claude-haiku-5-5", "claude", 900_000_000),
            rank("gemini-3.8-flash", "gemini", 410_000_000),
            rank("qwen3-coder", "qwen", 120_000_000),
        ],
        projects: vec![
            rank("C:/kerja/toko-daring", "claude", 3_800_000_000),
            rank("C:/kerja/aplikasi-kasir", "codex", 1_700_000_000),
            rank("C:/kerja/situs-profil", "claude", 800_000_000),
        ],
        ..Default::default()
    };
    (recap.totals.tokens, recap.totals.cost, recap.totals.requests) = (8_650_000_000, 9_412.6, 64_210);
    recap.hours = std::array::from_fn(|hour| {
        [9, 6, 2, 0, 0, 0, 1, 2, 5, 8, 9, 7][hour % 12] * if hour > 11 { 3 } else { 1 }
    });
    recap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_busiest_stretch_names_the_person() {
        let at = |busy: &[usize]| persona(&std::array::from_fn(|hour| i64::from(busy.contains(&hour))));
        assert_eq!(
            [at(&[6, 7]), at(&[13]), at(&[20, 21]), at(&[23, 1, 2])],
            ["morning", "day", "evening", "night"]
        );
    }

    #[test]
    fn the_shared_picture_never_names_a_project() {
        let words = Words::new("id");
        let (pixels, wide, high) = image(&sample(), words).unwrap();
        if let Some(folder) = std::env::var_os("TOKKI_SHOTS") {
            std::fs::write(std::path::Path::new(&folder).join("kilas-balik.bgra"), pixels).unwrap();
        }
        assert_eq!((wide, high), (2400, 1260));
        let shown = format!("{:?}", facts(words, &sample()));
        assert!(!shown.contains("toko-daring") && shown.contains("claude-opus-5-6"));
    }
}
