//! Laporan satu minggu penuh. Gambar yang disimpan memakai kartu yang sama, tanpa tombolnya.

use accesskit::Role;

use super::super::super::canvas::{Align, Canvas, Rect};
use super::super::super::icons::Icon;
use super::super::super::theme::{BODY, SMALL, STRONG, TITLE, Theme, tool_color};
use super::super::super::ui::{Button, Input, Ui, id};
use super::super::super::words::{Words, folder_name};
use super::super::header::logo;
use super::super::model::{Command, State};
use super::super::parts::{skeleton, tool_name};
use super::super::usage::COMPARABLE;
use super::{PADDING, bars, card, title};
use crate::usage::range::OLDEST_WEEK;
use crate::usage::summary::{Group, Summary};

pub const HEIGHT: f32 = 300.0;
const RANKS: usize = 5;
/// Alat terbesar yang dijelaskan warnanya di gambar.
const LEGEND: usize = 4;
const IMAGE: (f32, f32) = (1200.0, 372.0);
const IMAGE_SCALE: f32 = 2.0;

pub fn draw(ui: &mut Ui, state: &mut State, area: Rect, time: f64) {
    let words = ui.words;
    card(ui, area);
    let mut right = area.right() - PADDING;
    let save = Button::new(words.t("report.save")).icon(Icon::Download);
    let wide = ui.button_width(&save);
    right -= wide;
    let is_ready = state.report.as_ref().is_some_and(|report| report.totals.tokens > 0);
    if ui.button("simpan laporan", right, area.y + 16.0, wide, &save.disabled(!is_ready)) {
        state.send(Command::SaveReport(state.report_week));
    }
    right -= 40.0;
    let next = words.t("report.next");
    if state.report_week > 1
        && ui.icon_button("minggu berikutnya", right, area.y + 16.0, Icon::ArrowRight, next, next)
    {
        state.show_week(state.report_week - 1);
    }
    right -= 34.0;
    let previous = words.t("report.previous");
    if state.report_week < OLDEST_WEEK
        && ui.icon_button("minggu sebelumnya", right, area.y + 16.0, Icon::ArrowLeft, previous, previous)
    {
        state.show_week(state.report_week + 1);
    }
    let Some(report) = state.report.clone() else {
        ui.heading(words.t("report.title"), area.x + PADDING, area.y + 16.0, 300.0);
        skeleton(ui, &[Rect::new(area.x + PADDING, area.y + 72.0, area.w - 2.0 * PADDING, 200.0)]);
        return;
    };
    title(ui, words.t("report.title"), &dates(words, &report), area, right - area.x - 2.0 * PADDING);
    if let Some(error) = &state.report_error {
        let text = words.fill("app.failed", &[("error", error)]);
        let place = Rect::new(area.x + PADDING + 200.0, area.y + 40.0, right - area.x - 240.0, 18.0);
        ui.left(&text, place, SMALL, ui.theme.bad);
        ui.status("simpan laporan gagal", &text, place);
    }
    if report.totals.tokens == 0 {
        let place = Rect::new(area.x, area.y + 130.0, area.w, 21.0);
        ui.text(words.t("report.empty"), place, BODY, ui.theme.muted, Align::Center);
        ui.say(Role::Label, words.t("report.empty"), place);
        return;
    }
    let inner = Rect::new(area.x + PADDING, area.y + 72.0, area.w - 2.0 * PADDING, area.h - 72.0 - PADDING);
    content(ui, &report, inner, time);
}

/// Misalnya `21 Des – 27 Des`.
fn dates(words: Words, report: &Summary) -> String {
    let day = |bucket: Option<&crate::usage::summary::Bucket>| {
        bucket.map_or(String::new(), |bucket| words.day(bucket.start))
    };
    format!("{} – {}", day(report.buckets.first()), day(report.buckets.last()))
}

fn content(ui: &mut Ui, report: &Summary, area: Rect, time: f64) {
    let wide = (area.w - 3.0 * 32.0) / 4.0;
    let column = |index: usize| Rect::new(area.x + index as f32 * (wide + 32.0), area.y, wide, area.h);
    totals(ui, report, column(0));
    week(ui, report, column(1), time);
    let words = ui.words;
    let folder = |path: &str| match folder_name(path) {
        "" => words.t("breakdown.noProject").to_owned(),
        name => name.to_owned(),
    };
    let projects = largest(&report.projects).into_iter().map(|(path, tokens)| (folder(path), tokens));
    ranking(ui, words.t("report.projects"), &projects.collect::<Vec<_>>(), column(2), time);
    let models = largest(&report.models).into_iter().map(|(name, tokens)| (name.to_owned(), tokens));
    ranking(ui, words.t("report.models"), &models.collect::<Vec<_>>(), column(3), time);
}

fn totals(ui: &mut Ui, report: &Summary, area: Rect) {
    let words = ui.words;
    let (now, before) = (report.totals.tokens as f64, report.previous.tokens as f64);
    let tokens = words.fill("context.tokens", &[("tokens", &words.compact(report.totals.tokens))]);
    ui.left(&tokens, Rect::new(area.x, area.y - 6.0, area.w, 36.0), TITLE, ui.theme.ink);
    ui.say(Role::Label, &tokens, Rect::new(area.x, area.y, area.w, 36.0));
    if before > 0.0 && now < before * COMPARABLE {
        let change = now / before - 1.0;
        let key = if change.abs() < 0.005 {
            "usage.same"
        } else if change > 0.0 {
            "usage.more"
        } else {
            "usage.less"
        };
        let percent = words.whole_percent(change.abs());
        let text = words.fill(key, &[("percent", &percent), ("period", words.t("report.week"))]);
        ui.paragraph(&text, area.x, area.y + 34.0, area.w, SMALL, ui.theme.muted);
    }
    let facts = [
        ("overview.cost", words.money(report.totals.cost)),
        ("totals.requests", words.number(report.totals.requests)),
        ("report.sessions", words.number(report.sessions)),
        ("totals.savings", words.money(report.totals.savings)),
    ];
    for (index, (key, value)) in facts.into_iter().enumerate() {
        let line = Rect::new(area.x, area.y + 76.0 + index as f32 * 32.0, area.w, 31.0);
        ui.rule(line.x, line.y, line.w);
        ui.left(words.t(key), line, BODY, ui.theme.muted);
        ui.right(&value, line, STRONG, ui.theme.ink);
        ui.say(Role::Label, &format!("{}: {value}", words.t(key)), line);
    }
}

fn week(ui: &mut Ui, report: &Summary, area: Rect, time: f64) {
    let words = ui.words;
    let (days, _) = bars::group(report);
    let sum = |bar: &bars::Bar| bar.tokens.iter().sum::<i64>();
    let most = days.iter().map(sum).max().unwrap_or(0).max(1);
    let step = area.w / days.len().max(1) as f32;
    let plot = Rect::new(area.x, area.y + 18.0, area.w, area.h - 18.0 - 26.0);
    for (index, day) in days.iter().enumerate() {
        let place = Rect::new(plot.x + index as f32 * step, plot.y, step, plot.h);
        let shown = ui.entered(time, index);
        bars::column(ui, report, day, place, most as f64, shown);
        let tokens = sum(day);
        if tokens > 0 {
            let top = plot.bottom() - tokens as f32 / most as f32 * plot.h;
            let line = Rect::new(place.x - 6.0, top - 20.0, step + 12.0, 16.0);
            ui.text(&words.compact(tokens), line, SMALL, ui.theme.muted, Align::Center);
        }
        let name = words.weekday_short(day.start);
        let line = Rect::new(place.x, plot.bottom() + 8.0, step, 18.0);
        ui.text(name, line, SMALL, ui.theme.muted, Align::Center);
        ui.say(Role::Label, &format!("{}: {}", words.weekday(day.start), words.compact(tokens)), line);
    }
    ui.rule(plot.x, plot.bottom(), plot.w);
}

/// Satu proyek atau model bisa dipakai beberapa alat, jadi dijumlahkan dulu.
fn largest(groups: &[Group]) -> Vec<(&str, i64)> {
    let mut found: Vec<(&str, i64)> = Vec::new();
    for group in groups {
        match found.iter_mut().find(|(name, _)| *name == group.name) {
            Some(known) => known.1 += group.totals.tokens,
            None => found.push((&group.name, group.totals.tokens)),
        }
    }
    found.sort_by_key(|(_, tokens)| std::cmp::Reverse(*tokens));
    found.truncate(RANKS);
    found
}

/// Daftar peringkat dengan batang yang dibanding peringkat pertamanya.
fn ranking(ui: &mut Ui, heading: &str, found: &[(String, i64)], area: Rect, time: f64) {
    ui.left(heading, Rect::new(area.x, area.y - 4.0, area.w, 21.0), STRONG, ui.theme.ink);
    ui.say(Role::Heading, heading, Rect::new(area.x, area.y, area.w, 21.0));
    let most = found.first().map_or(1, |(_, tokens)| (*tokens).max(1));
    for (index, (name, tokens)) in found.iter().enumerate() {
        let y = area.y + 26.0 + index as f32 * 36.0;
        let line = Rect::new(area.x, y, area.w, 21.0);
        let text = ui.words.compact(*tokens);
        ui.left(name, Rect { w: area.w - 60.0, ..line }, BODY, ui.theme.ink);
        ui.right(&text, line, BODY, ui.theme.muted);
        ui.say(Role::Label, &format!("{name}: {text}"), line);
        ui.fill(Rect::new(area.x, y + 24.0, area.w, 4.0), 2.0, ui.theme.sunken);
        let wide = (*tokens as f32 / most as f32 * area.w * ui.entered(time, index)).max(4.0);
        ui.fill(Rect::new(area.x, y + 24.0, wide, 4.0), 2.0, ui.theme.activity);
    }
}

/// Arti warna batangnya, rata kanan. Di dalam aplikasi sudah dijelaskan kartu di atasnya.
fn legend(ui: &mut Ui, report: &Summary, right: f32, line: Rect) {
    let mut right = right;
    for group in report.tools.iter().take(LEGEND).rev() {
        let name = tool_name(&group.tool);
        let wide = ui.width(name, BODY).ceil();
        ui.left(name, Rect::new(right - wide, line.y, wide + 1.0, line.h), BODY, ui.theme.muted);
        let dot = Rect::new(right - wide - 14.0, line.y + line.h / 2.0 - 4.0, 8.0, 8.0);
        ui.fill(dot, 4.0, tool_color(&group.tool, ui.theme));
        right -= wide + 34.0;
    }
}

/// Piksel BGRA dan ukurannya, siap disimpan sebagai gambar.
pub fn image(
    report: &Summary,
    theme: &'static Theme,
    words: Words,
) -> windows::core::Result<(Vec<u8>, usize, usize)> {
    let pixels = |value: f32| (value * IMAGE_SCALE) as i32;
    let canvas = Canvas::new(pixels(IMAGE.0), pixels(IMAGE.1), IMAGE_SCALE)?.with_app_font();
    let mut ui = Ui::new(canvas, theme, words);
    ui.still = true;
    ui.frame(Input::default(), 0.0, |ui| {
        let theme = ui.theme;
        ui.canvas.flood(theme.bg);
        logo(ui, Rect::new(40.0, 36.0, 28.0, 28.0));
        let line = Rect::new(80.0, 32.0, IMAGE.0 - 120.0, 36.0);
        ui.left(words.t("report.title"), line, TITLE, theme.ink);
        let dates = dates(words, report);
        ui.right(&dates, line, BODY, theme.muted);
        let right = line.right() - ui.width(&dates, BODY) - 28.0;
        legend(ui, report, right, line);
        let time = ui.scene(id("gambar laporan"), ());
        content(ui, report, Rect::new(40.0, 104.0, IMAGE.0 - 80.0, IMAGE.1 - 104.0 - 36.0), time);
    });
    let (width, height) = ui.canvas.size();
    let bytes = ui.canvas.pixels().iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
    Ok((bytes, width as usize, height as usize))
}
