//! Tab Token dan Biaya.

use std::rc::Rc;

use accesskit::Role;
use chrono::{Datelike, Local, Months, NaiveDate, TimeZone};

use super::super::canvas::Rect;
use super::super::icons::Icon;
use super::super::theme::{BODY, Font, HUGE, NAME, SMALL, STRONG, Theme, mix, tool_color};
use super::super::ui::{Button, Node, Ui, id};
use super::super::words::{Words, folder_name, iso_day};
use super::insights::{self, Insight};
use super::model::{Dialog, State, Tab, View};
use super::parts::{Cat, empty_state, figures, list_skeleton, meter, notice, skeleton, tool_name};
use super::{breakdown, chart, compare, overview, project_budget};
use crate::usage::range;
use crate::usage::summary::{Summary, Totals};

/// Lonjakan di atas ini hampir selalu berarti log periode sebelumnya tidak lengkap, bukan pemakaian yang naik.
pub const COMPARABLE: f64 = 10.0;

pub fn value(totals: &Totals, cost: bool) -> f64 {
    if cost { totals.cost } else { totals.tokens as f64 }
}

pub fn amount(words: Words, value: f64, cost: bool) -> String {
    if cost { words.money(value) } else { words.compact(value as i64) }
}

/// Berubah saat isi yang ditampilkan berganti, tetapi tidak saat angkanya sekadar bertambah.
pub fn scene_key(summary: &Summary, cost: bool) -> String {
    let tools: Vec<_> = summary.tools.iter().map(|group| group.tool.as_str()).collect();
    let project = if summary.projects.len() == 1 { summary.projects[0].name.as_str() } else { "" };
    let start = summary.buckets.first().map_or(0, |bucket| bucket.start);
    format!("{cost}|{start}|{}|{}|{project}", summary.buckets.len(), tools.join(","))
}

pub fn draw(ui: &mut Ui, state: &mut State, area: Rect) -> f32 {
    let words = ui.words;
    let (x, w) = (area.x, area.w);
    let mut y = area.y;
    if let Some(error) = state.summary_error.clone() {
        let text = words.fill("app.failed", &[("error", &error)]);
        let (bottom, retry) = notice(ui, x, y, w, &text, Some(words.t("app.retry")));
        if retry {
            state.reload();
        }
        y = bottom + 24.0;
    }
    let Some(summary) = state.summary.clone() else {
        if state.summary_error.is_none() {
            waiting(ui, x, y, w);
            y += 700.0;
        }
        return y;
    };
    if let Some(day) = state.day {
        let text = words.fill("filter.backToRange", &[("day", &words.weekday(range::midnight(day)))]);
        if ui.button("tutup rincian hari", x, y, 0.0, &Button::new(&text).icon(Icon::X)) {
            state.show_day(None);
        }
        y += 56.0;
    }
    if summary.totals.tokens == 0 {
        return nothing(ui, state, Rect::new(x, y, w, area.h));
    }
    let cost = state.view == View::Cost;
    // Data lama tetap terlihat saat memuat, tetapi diredupkan bila tunggunya terasa.
    let since = ui.scene(id("menunggu ringkasan"), state.loading);
    let waited = state.loading && since > 0.2;
    ui.moving |= state.loading && !waited;
    let dim = ui.ease(id("redup"), if waited { 0.6 } else { 1.0 }, 14.0);
    ui.faded(dim, |ui| {
        if state.view == View::Overview {
            overview::draw(ui, state, &summary, Rect::new(x, y, w, 0.0))
        } else {
            page(ui, state, &summary, cost, x, y, w)
        }
    })
}

fn waiting(ui: &mut Ui, x: f32, y: f32, w: f32) {
    let left = ((w - 40.0) / 3.3).max(270.0);
    let mut blocks = vec![
        Rect::new(x, y, 192.0, 56.0),
        Rect::new(x, y + 72.0, 240.0, 16.0),
        Rect::new(x, y + 120.0, left, 44.0),
        Rect::new(x, y + 180.0, left, 44.0),
        Rect::new(x + left + 40.0, y, w - left - 40.0, 320.0),
        Rect::new(x, y + 432.0, w, 192.0),
    ];
    let fifth = (w - 96.0) / 5.0;
    blocks.extend((0..5).map(|index| Rect::new(x + index as f32 * (fifth + 24.0), y + 352.0, fifth, 48.0)));
    skeleton(ui, &blocks);
}

fn nothing(ui: &mut Ui, state: &mut State, area: Rect) -> f32 {
    let words = ui.words;
    let filtered =
        state.tool.is_some() || state.project.is_some() || state.model.is_some() || state.day.is_some();
    let mut actions = Vec::new();
    if filtered {
        actions.push(Button::new(words.t("usage.clearFilters")));
    }
    if state.days < 365 {
        actions.push(Button::new(words.t("usage.widen")));
    }
    let (title, hint) = (words.t("usage.empty"), words.t("usage.emptyHint"));
    let (bottom, clicked) = empty_state(ui, area, Cat::Sleep, title, hint, &actions, false);
    match clicked {
        Some(0) if filtered => {
            (state.tool, state.project, state.model, state.day) = (None, None, None, None);
            state.reload();
        }
        Some(_) => state.show_days(365),
        None => {}
    }
    bottom
}

fn page(ui: &mut Ui, state: &mut State, summary: &Rc<Summary>, cost: bool, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let time = ui.scene(id("pemakaian"), scene_key(summary, cost));
    let parts = ui.scene(id("halaman pemakaian"), ());
    let left = ((w - 40.0) / 3.3).max(270.0);

    let first = headline(ui, state, summary, cost, Rect::new(x, y, left, 0.0), time);
    let first = tools(ui, state, summary, cost, Rect::new(x, first, left, 0.0), time);
    let right = Rect::new(x + left + 40.0, y, w - left - 40.0, 0.0);
    let second = chart::draw(ui, state, summary, cost, right);
    let mut y = first.max(second) + 40.0;

    if cost && summary.totals.unpriced_tokens > 0 {
        let text =
            words.fill("usage.unpriced", &[("tokens", &words.compact(summary.totals.unpriced_tokens))]);
        let (bottom, clicked) = notice(ui, x, y, w, &text, Some(words.t("usage.setPrices")));
        if clicked {
            open_prices(state);
        }
        y = bottom + 40.0;
    }
    y = ui.rise(parts, 1, |ui| standouts(ui, state, summary, x, y, w));
    if cost {
        y = budget(ui, state, x, y, w);
        y = project_budget::draw(ui, state, x, y, w);
    }
    ui.heading(words.t("totals.title"), x, y, w);
    y = figures(ui, x, y + 34.0, w, time, &totals(words, summary, cost)) + 40.0;
    if !cost {
        y = ui.rise(parts, 2, |ui| types(ui, &summary.totals, x, y, w, time)) + 40.0;
    }
    if cost {
        y = ui.rise(parts, 2, |ui| compare::draw(ui, state, summary, x, y, w)) + 40.0;
    }
    if !summary.hourly {
        y = ui.rise(parts, 3, |ui| chart::activity(ui, summary, cost, x, y, w, time)) + 40.0;
    }
    ui.rise(parts, 4, |ui| breakdown::draw(ui, state, summary, cost, x, y, w))
}

pub fn open_prices(state: &mut State) {
    state.tab = Tab::Prices;
    state.open(Some(Dialog::Settings));
}

fn headline(ui: &mut Ui, state: &State, summary: &Summary, cost: bool, area: Rect, time: f64) -> f32 {
    let words = ui.words;
    let now = value(&summary.totals, cost);
    let before = value(&summary.previous, cost);
    let text = amount(words, now, cost);
    // Angka panjang mengecil supaya tetap satu baris di kolomnya.
    let mut font = HUGE;
    while font.size > 30.0 && ui.width(&text, font) > area.w {
        font = Font { size: font.size - 2.0, ..font };
    }
    let place = Rect::new(area.x, area.y - 6.0, area.w + 8.0, 68.0);
    // Naik dari balik garis.
    let shown = ui.entered(time, 0);
    ui.clipped(place, |ui| ui.left(&text, place.moved(0.0, (1.0 - shown) * place.h), font, ui.theme.ink));
    let unit = words.t(if cost { "usage.cost" } else { "usage.tokens" });
    let line = Rect::new(area.x, area.y + 66.0, area.w, 24.0);
    ui.left(unit, line, Font { size: 16.0, weight: 600 }, ui.theme.ink);
    ui.say(Role::Heading, &format!("{text} {unit}"), place);

    let mut detail = words.fill("usage.sessions", &[("count", &words.number(summary.sessions))]);
    if before > 0.0 && now < before * COMPARABLE {
        let change = now / before - 1.0;
        let days = format!("range.{}", state.days);
        let period = words.t(if state.day.is_some() { "usage.dayBefore" } else { &days });
        let percent = words.whole_percent(change.abs());
        let key = if change.abs() < 0.005 {
            "usage.same"
        } else if change > 0.0 {
            "usage.more"
        } else {
            "usage.less"
        };
        detail = format!("{detail} · {}", words.fill(key, &[("percent", &percent), ("period", period)]));
    }
    let mut y = area.y + 94.0;
    y += ui.rise(time, 2, |ui| ui.paragraph(&detail, area.x, y, area.w, BODY, ui.theme.muted)) + 4.0;
    if cost {
        y += ui.paragraph(words.t("usage.costNote"), area.x, y, area.w, BODY, ui.theme.muted) + 4.0;
    }
    y + 22.0 + forecast(ui, state, cost, area.x, y + 22.0, area.w)
}

/// Perkiraan total hari ini. Tidak tampil sebelum riwayatnya cukup, atau saat ada saringan.
fn forecast(ui: &mut Ui, state: &State, cost: bool, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let filtered =
        state.day.is_some() || state.tool.is_some() || state.project.is_some() || state.model.is_some();
    let known = state.forecasts.as_ref().filter(|_| !filtered);
    let Some(guess) = known.and_then(|known| if cost { known.cost_today } else { known.tokens_today }) else {
        return 0.0;
    };
    let [expected, low, high] =
        [guess.expected, guess.low, guess.high].map(|value| amount(words, value, cost));
    let text = words.fill("forecast.today", &[("expected", &expected), ("low", &low), ("high", &high)]);
    ui.icon(Icon::Sparkles, Rect::new(x, y + 1.0, 14.0, 14.0), 14.0, ui.theme.muted);
    let height = ui.paragraph(&text, x + 22.0, y, w - 22.0, SMALL, ui.theme.muted);
    let area = Rect::new(x, y, w, height);
    let hovered = ui.over(area);
    let press = super::super::ui::Press { hovered, ..Default::default() };
    ui.tip(id("cara memperkirakan"), press, words.t("forecast.how"), area);
    height + 24.0
}

/// Daftar alat sekaligus legenda grafik. Klik untuk menyaring seluruh halaman.
fn tools(ui: &mut Ui, state: &mut State, summary: &Summary, cost: bool, area: Rect, time: f64) -> f32 {
    let words = ui.words;
    let mut y = area.y;
    for (index, group) in summary.tools.iter().enumerate() {
        let active = state.tool.as_ref() == Some(&group.tool);
        let name = tool_name(&group.tool);
        let row = Rect::new(area.x - 12.0, y, area.w + 24.0, 60.0);
        let share = words.percent(group.totals.tokens as f64 / summary.totals.tokens as f64);
        let share = words.fill("usage.share", &[("percent", &share)]);
        let sessions = words.fill("usage.sessions", &[("count", &words.number(group.sessions))]);
        let main = amount(words, value(&group.totals, cost), cost);
        let other = amount(words, value(&group.totals, !cost), !cost);
        let clicked = ui.rise(time, index + 2, |ui| {
            let key = id(("alat", &group.tool));
            let label = format!("{name}, {main}, {share}, {sessions}, {other}");
            let press = ui.press(key, row, 8.0, Node::new(Role::Button, label).toggled(active));
            let tip = if active {
                words.t("usage.showAll").to_owned()
            } else {
                words.fill("usage.only", &[("tool", name)])
            };
            ui.tip(key, press, &tip, row);
            ui.wash(row, 8.0, ui.theme.sunken, if active { 1.0 } else { press.glow });
            ui.fill(Rect::new(area.x, y + 14.0, 10.0, 10.0), 5.0, tool_color(&group.tool, ui.theme));
            let top = Rect::new(area.x + 20.0, y + 8.0, area.w - 20.0, 23.0);
            ui.left(name, top, NAME, ui.theme.ink);
            ui.right(&main, top, NAME, ui.theme.ink);
            let below = top.moved(0.0, 22.0);
            let room = area.w - 30.0 - ui.width(&other, BODY);
            ui.left(&format!("{share} · {sessions}"), Rect { w: room, ..below }, BODY, ui.theme.muted);
            ui.right(&other, below, BODY, ui.theme.muted);
            press.clicked
        });
        if clicked {
            state.show_tool((!active).then(|| group.tool.clone()));
        }
        y += 64.0;
    }
    y
}

fn standouts(ui: &mut Ui, state: &mut State, summary: &Summary, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let found = insights::find(summary);
    if found.is_empty() {
        return y;
    }
    let named = |path: &str| {
        let name = folder_name(path);
        if name.is_empty() { words.t("breakdown.noProject").to_owned() } else { name.to_owned() }
    };
    ui.heading(words.t("insight.title"), x, y, w);
    let mut y = y + 26.0;
    let count = found.len();
    for (index, insight) in found.into_iter().enumerate() {
        let (text, action, day, project) = match insight {
            Insight::Spike { start, tokens, usual } => {
                let (tokens, usual) = (words.compact(tokens), words.compact(usual));
                let values = [("day", words.weekday(start)), ("tokens", tokens), ("usual", usual)];
                let values = values.each_ref().map(|(name, value)| (*name, value.as_str()));
                (words.fill("insight.spike", &values), "insight.openDay", iso_day(start).parse().ok(), None)
            }
            Insight::Cache { project, ratio, overall } => {
                let (ratio, overall) = (words.whole_percent(ratio), words.whole_percent(overall));
                let values = [("project", named(&project)), ("ratio", ratio), ("overall", overall)];
                let values = values.each_ref().map(|(name, value)| (*name, value.as_str()));
                (words.fill("insight.cache", &values), "insight.openProject", None, Some(project))
            }
            Insight::Session { project, share, tokens } => {
                let (share, tokens) = (words.whole_percent(share), words.compact(tokens));
                let values = [("project", named(&project)), ("share", share), ("tokens", tokens)];
                let values = values.each_ref().map(|(name, value)| (*name, value.as_str()));
                (words.fill("insight.session", &values), "insight.openProject", None, Some(project))
            }
        };
        let button = Button::new(words.t(action)).quiet();
        let wide = ui.button_width(&button);
        let room = (w - wide - 24.0).min(560.0);
        let height = ui.canvas.paragraph_height(&text, BODY, room);
        let row = (height + 20.0).max(44.0);
        ui.paragraph(&text, x, y + (row - height) / 2.0, room, BODY, ui.theme.ink);
        let useful = project.is_none() || state.project.is_none();
        if useful && ui.button(("menonjol", index), x + w - wide, y + (row - 32.0) / 2.0, wide, &button) {
            match day {
                Some(day) => state.show_day(Some(day)),
                None => state.show_project(project),
            }
        }
        y += row;
        if index + 1 < count {
            ui.rule(x, y, w);
        }
    }
    y + 40.0
}

/// Perkiraan biaya sampai akhir bulan, dari pemakaian bulan ini.
pub fn month_forecast(state: &State, spent: f64, now: i64) -> f64 {
    // Garis lurus hanya dipakai selama riwayatnya belum cukup untuk dipelajari.
    let straight = spent / month_share(now).max(1.0 / 31.0);
    let learned = state.forecasts.as_ref().and_then(|known| known.cost_month);
    spent.max(learned.unwrap_or(straight))
}

pub fn budget_color(theme: &Theme, spent: f64, forecast: f64, budget: f64) -> u32 {
    if spent >= budget {
        theme.bad_fill
    } else if forecast > budget {
        theme.warn_fill
    } else {
        theme.good_fill
    }
}

/// Hari yang tersisa bulan ini, termasuk hari ini.
pub fn days_left(now: i64) -> f64 {
    let today = Local.timestamp_millis_opt(now).earliest().unwrap_or_default().date_naive();
    let first = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
    (first + Months::new(1) - today).num_days().max(1) as f64
}

fn budget(ui: &mut Ui, state: &State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let Some(budget) = state.settings().monthly_budget else { return y };
    let Some(spent) = state.month_cost else {
        return list_skeleton(ui, Rect::new(x, y, w, 0.0), 1, false) + 28.0;
    };
    let forecast = month_forecast(state, spent, ui.now);
    let color = budget_color(ui.theme, spent, forecast, budget);
    let text =
        words.fill("budget.spent", &[("spent", &words.money(spent)), ("budget", &words.money(budget))]);
    let title = words.t("budget.title");
    ui.heading(title, x, y, w / 2.0);
    ui.right(&text, Rect::new(x, y, w, 22.0), BODY, ui.theme.ink);
    meter(ui, "anggaran", Rect::new(x, y + 30.0, w, 8.0), spent / budget * 100.0, color, title, &text);
    let key = if forecast > budget { "budget.over" } else { "budget.under" };
    let note = words.fill(key, &[("forecast", &words.money(forecast))]);
    y + 46.0 + ui.paragraph(&note, x, y + 46.0, w, BODY, ui.theme.muted) + 40.0
}

/// Bagian bulan ini yang sudah lewat, 0 sampai 1.
pub fn month_share(now: i64) -> f64 {
    let today = Local.timestamp_millis_opt(now).earliest().unwrap_or_default().date_naive();
    let first = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
    let (start, end) = (range::midnight(first), range::midnight(first + Months::new(1)));
    (now - start) as f64 / (end - start).max(1) as f64
}

fn totals(words: Words, summary: &Summary, cost: bool) -> Vec<(&'static str, String)> {
    let totals = &summary.totals;
    let savings = (words.t("totals.savings"), words.money(totals.savings));
    if !cost {
        return vec![
            (words.t("totals.requests"), words.number(totals.requests)),
            (words.t("totals.cached"), words.compact(totals.cache_read)),
            (words.t("totals.uncached"), words.compact(totals.input)),
            (words.t("totals.output"), words.compact(totals.output)),
            savings,
        ];
    }
    // Hari sebelum log pertama tidak ikut membagi rata-rata.
    let first = summary.buckets.iter().position(|bucket| !bucket.tools.is_empty()).unwrap_or(0);
    let days = if summary.hourly { 1 } else { (summary.buckets.len() - first).max(1) };
    vec![
        (words.t("totals.perDay"), words.money(totals.cost / days as f64)),
        (words.t("totals.perSession"), words.money(totals.cost / summary.sessions.max(1) as f64)),
        (words.t("totals.perMillion"), per_million(words, totals)),
        savings,
    ]
}

pub fn per_million(words: Words, totals: &Totals) -> String {
    let priced = totals.tokens - totals.unpriced_tokens;
    if priced > 0 { words.money(totals.cost / priced as f64 * 1e6) } else { "–".into() }
}

/// Satu warna bertingkat: ini bagian dari satu keseluruhan, bukan alat yang berbeda.
fn types(ui: &mut Ui, totals: &Totals, x: f32, y: f32, w: f32, time: f64) -> f32 {
    let words = ui.words;
    let parts = [
        ("types.input", totals.input, 1.0),
        ("types.cacheRead", totals.cache_read, 0.28),
        ("types.cacheWrite", totals.cache_write, 0.62),
        ("types.thinking", totals.thinking, 0.44),
        ("types.output", totals.output - totals.thinking, 0.8),
    ];
    ui.heading(words.t("types.title"), x, y, w);
    let used: Vec<_> = parts.iter().filter(|(_, tokens, _)| *tokens > 0).collect();
    let room = w - used.len().saturating_sub(1) as f32 * 2.0;
    let sum: i64 = used.iter().map(|(_, tokens, _)| tokens).sum();
    let bar = Rect::new(x, y + 34.0, w * ui.entered(time, 1), 10.0);
    ui.clipped(bar, |ui| {
        let mut left = x;
        for (index, (_, tokens, shade)) in used.iter().enumerate() {
            let wide = (*tokens as f32 / sum.max(1) as f32 * room).max(4.0);
            let color = mix(ui.theme.ink, *shade, ui.theme.bg);
            let radius: f32 = if index == 0 || index + 1 == used.len() { 5.0 } else { 0.0 };
            ui.fill(Rect::new(left, bar.y, wide, 10.0), radius.min(wide / 2.0), color);
            left += wide + 2.0;
        }
    });
    let (mut left, mut top) = (x, y + 56.0);
    for (key, tokens, shade) in parts {
        let (label, count) = (words.t(key), words.compact(tokens));
        let share = words.percent(tokens as f64 / totals.tokens.max(1) as f64);
        let widths = [ui.width(label, BODY), ui.width(&count, STRONG), ui.width(&share, BODY)];
        let wide = 18.0 + widths.iter().sum::<f32>() + 16.0;
        if left > x && left + wide > x + w {
            (left, top) = (x, top + 27.0);
        }
        ui.fill(Rect::new(left, top + 6.0, 10.0, 10.0), 3.0, mix(ui.theme.ink, shade, ui.theme.bg));
        let mut at = left + 18.0;
        ui.left(label, Rect::new(at, top, widths[0] + 1.0, 21.0), BODY, ui.theme.muted);
        at += widths[0] + 8.0;
        ui.left(&count, Rect::new(at, top, widths[1] + 1.0, 21.0), STRONG, ui.theme.ink);
        at += widths[1] + 8.0;
        ui.left(&share, Rect::new(at, top, widths[2] + 1.0, 21.0), BODY, ui.theme.muted);
        ui.say(Role::Label, &format!("{label}: {count}, {share}"), Rect::new(left, top, wide, 21.0));
        left += wide + 24.0;
    }
    top + 21.0
}
