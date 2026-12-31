//! Empat angka utama dengan perubahannya dan garis kecil sepanjang rentang.

use accesskit::Role;

use super::super::super::canvas::{Ink, Rect};
use super::super::super::icons::Icon;
use super::super::super::theme::{Font, SMALL, SMALL_STRONG};
use super::super::super::ui::Ui;
use super::super::super::words::Words;
use super::super::chart::curve;
use super::super::insights::cache_ratio;
use super::super::usage::COMPARABLE;
use super::card;
use crate::usage::summary::{Summary, Totals};

pub const HEIGHT: f32 = 100.0;
const VALUE: Font = Font { size: 22.0, weight: 600 };

struct Figure {
    name: &'static str,
    value: String,
    note: String,
    /// Naik atau turun, beserta tulisannya.
    change: Option<(bool, String)>,
    /// Naiknya selalu kabar baik, jadi boleh diberi warna.
    is_better_higher: bool,
    series: Vec<f64>,
}

/// Perubahan yang akan tertulis 0 tidak ditampilkan.
const LEAST: f64 = 0.0005;

/// Perubahan dibanding periode sebelumnya. Kosong bila pembandingnya tidak layak dipakai.
fn change(words: Words, now: f64, before: f64) -> Option<(bool, String)> {
    let share = now / before - 1.0;
    (before > 0.0 && now < before * COMPARABLE && share.abs() >= LEAST)
        .then(|| (share >= 0.0, words.percent(share.abs())))
}

fn all(words: Words, summary: &Summary) -> [Figure; 4] {
    let (now, before) = (&summary.totals, &summary.previous);
    let buckets: Vec<Totals> = summary
        .buckets
        .iter()
        .map(|bucket| bucket.tools.values().fold(Totals::default(), Totals::plus))
        .collect();
    let series = |pick: fn(&Totals) -> f64| buckets.iter().map(pick).collect();
    // Hari sebelum log pertama tidak ikut membagi rata-rata.
    let first = buckets.iter().position(|one| one.tokens > 0).unwrap_or(0);
    let days = if summary.hourly { 1 } else { (buckets.len() - first).max(1) };
    let cached = cache_ratio(now);
    let points = (cached - cache_ratio(before)) * 100.0;
    let compared = |value: String| words.fill("overview.before", &[("value", &value)]);
    [
        Figure {
            name: words.t("breakdown.tokens"),
            value: words.compact(now.tokens),
            note: if before.tokens > 0 { compared(words.compact(before.tokens)) } else { String::new() },
            change: change(words, now.tokens as f64, before.tokens as f64),
            is_better_higher: false,
            series: series(|one| one.tokens as f64),
        },
        Figure {
            name: words.t("overview.cost"),
            value: words.money(now.cost),
            note: words.fill("overview.perDay", &[("value", &words.money(now.cost / days as f64))]),
            change: change(words, now.cost, before.cost),
            is_better_higher: false,
            series: series(|one| one.cost),
        },
        Figure {
            name: words.t("overview.cache"),
            value: words.percent(cached),
            note: words.fill("overview.saved", &[("value", &words.money(now.savings))]),
            change: (before.tokens > 0 && points.abs() >= LEAST * 100.0).then(|| {
                let size = words.percent(points.abs() / 100.0).replace('%', "");
                (points >= 0.0, words.fill("overview.points", &[("value", &size)]))
            }),
            // Selisih yang kecil bukan kabar baik maupun buruk.
            is_better_higher: points.abs() >= 1.0,
            series: series(cache_ratio),
        },
        Figure {
            name: words.t("totals.requests"),
            value: words.number(now.requests),
            note: words.fill("usage.sessions", &[("count", &words.number(summary.sessions))]),
            change: change(words, now.requests as f64, before.requests as f64),
            is_better_higher: false,
            series: series(|one| one.requests as f64),
        },
    ]
}

pub fn draw(ui: &mut Ui, summary: &Summary, area: Rect, time: f64) {
    card(ui, area);
    let wide = area.w / 4.0;
    for (index, figure) in all(ui.words, summary).into_iter().enumerate() {
        let cell = Rect::new(area.x + index as f32 * wide, area.y, wide, area.h);
        if index > 0 {
            ui.fill(Rect::new(cell.x, cell.y + 1.0, 1.0, cell.h - 2.0), 0.0, ui.theme.line);
        }
        ui.rise(time, index, |ui| draw_one(ui, &figure, cell, time));
    }
}

fn draw_one(ui: &mut Ui, figure: &Figure, cell: Rect, time: f64) {
    let theme = ui.theme;
    let inner = Rect::new(cell.x + 16.0, cell.y + 14.0, cell.w - 32.0, 18.0);
    ui.left(figure.name, inner, SMALL, theme.muted);
    let mut spoken = format!("{}: {}, {}", figure.name, figure.value, figure.note);
    if let Some((up, text)) = &figure.change {
        let color = match (figure.is_better_higher, up) {
            (false, _) => theme.muted,
            (true, true) => theme.good,
            (true, false) => theme.warn,
        };
        ui.right(text, inner, SMALL_STRONG, color);
        let left = inner.right() - ui.width(text, SMALL_STRONG) - 17.0;
        let icon = if *up { Icon::ArrowUpRight } else { Icon::ArrowDownRight };
        ui.icon(icon, Rect::new(left, inner.y + 2.0, 14.0, 14.0), 14.0, color);
        spoken = format!("{spoken}, {}{text}", if *up { "+" } else { "-" });
    }
    spark(ui, &figure.series, Rect::new(cell.x + cell.w * 0.56, cell.y + 42.0, cell.w * 0.44, 42.0), time);
    ui.left(&figure.value, Rect::new(inner.x, cell.y + 36.0, inner.w, 28.0), VALUE, theme.ink);
    ui.left(&figure.note, Rect::new(inner.x, cell.y + 68.0, cell.w * 0.52, 18.0), SMALL, theme.muted);
    ui.say(Role::Label, &spoken, cell);
}

fn spark(ui: &mut Ui, series: &[f64], area: Rect, time: f64) {
    let most = series.iter().copied().fold(0.0, f64::max);
    if most <= 0.0 || series.len() < 2 {
        return;
    }
    let step = (area.w - 16.0) / (series.len() - 1) as f32;
    let points: Vec<_> = series
        .iter()
        .enumerate()
        .map(|(index, value)| {
            (area.x + index as f32 * step, area.bottom() - (value / most) as f32 * (area.h - 2.0))
        })
        .collect();
    let line = curve(&points);
    let shown = Rect { y: area.y - 2.0, h: area.h + 4.0, w: area.w * ui.entered(time, 4), ..area };
    ui.clipped(shown, |ui| {
        let moved: Vec<_> = line.iter().map(|(x, y)| (*x, y + ui.shift)).collect();
        ui.canvas.area(&moved, area.bottom() + ui.shift, Ink(ui.theme.ink, 0.05 * ui.alpha));
        ui.faded(0.6, |ui| ui.line(&line, 1.25, ui.theme.ink));
    });
}
