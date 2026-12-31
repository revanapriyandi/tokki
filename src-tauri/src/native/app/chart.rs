//! Grafik pemakaian, bentuk tabelnya, dan pola jam tersibuk.

use accesskit::Role;
use chrono::{Local, TimeZone};

use super::super::canvas::{Align, Ink, Rect};
use super::super::theme::{BODY, SMALL, STRONG, mix, tool_color};
use super::super::ui::{Node, Ui, id, keys};
use super::super::view::spring;
use super::super::words::iso_day;
use super::model::State;
use super::parts::{USAGE_TOOLS, link, tool_name};
use super::usage::{amount, value};
use crate::usage::summary::Summary;

const HEIGHT: f32 = 330.0;
const TOP: f32 = 12.0;
const RIGHT: f32 = 8.0;
const BOTTOM: f32 = 28.0;
const LEFT: f32 = 64.0;

/// Skala sumbu dengan angka bulat, misalnya 0, 2, 4, 6.
pub fn ticks(most: f64) -> Vec<f64> {
    if most <= 0.0 {
        return vec![0.0, 1.0];
    }
    let rough = most / 4.0;
    let power = 10f64.powf(rough.log10().floor());
    let step =
        [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|size| size * power >= rough).unwrap_or(10.0) * power;
    (0..=(most / step).ceil() as usize).map(|index| index as f64 * step).collect()
}

/// Kurva halus yang tidak pernah melewati nilai aslinya, sama dengan `curveMonotoneX` milik D3.
pub fn curve(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let slope = |a: (f32, f32), b: (f32, f32)| if b.0 > a.0 { (b.1 - a.1) / (b.0 - a.0) } else { 0.0 };
    let last = points.len() - 1;
    let mut tangents = vec![0.0; points.len()];
    for index in 1..last {
        let (before, after) = (points[index - 1], points[index + 1]);
        let (h0, h1) = (points[index].0 - before.0, after.0 - points[index].0);
        let (s0, s1) = (slope(before, points[index]), slope(points[index], after));
        let middle = (s0 * h1 + s1 * h0) / (h0 + h1).max(1e-6);
        let signs = if s0 == 0.0 || s1 == 0.0 { 0.0 } else { s0.signum() + s1.signum() };
        tangents[index] = signs * s0.abs().min(s1.abs()).min(0.5 * middle.abs());
    }
    tangents[0] = (3.0 * slope(points[0], points[1]) - tangents[1]) / 2.0;
    tangents[last] = (3.0 * slope(points[last - 1], points[last]) - tangents[last - 1]) / 2.0;
    let mut line = vec![points[0]];
    for index in 0..last {
        let (a, b) = (points[index], points[index + 1]);
        let wide = b.0 - a.0;
        let steps = ((wide / 3.0) as usize).clamp(1, 24);
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            let y = (2.0 * t3 - 3.0 * t2 + 1.0) * a.1
                + (t3 - 2.0 * t2 + t) * wide * tangents[index]
                + (3.0 * t2 - 2.0 * t3) * b.1
                + (t3 - t2) * wide * tangents[index + 1];
            line.push((a.0 + wide * t, y));
        }
    }
    line
}

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, cost: bool, area: Rect) -> f32 {
    let words = ui.words;
    let kind = if cost { "cost" } else { "tokens" };
    let title = words.t(&format!("chart.{kind}{}", if summary.hourly { "Hourly" } else { "Daily" }));
    ui.heading(title, area.x, area.y + 5.0, area.w - 200.0);
    let shapes = ["chart.asChart", "chart.asTable"].map(|key| words.t(key).to_owned());
    let x = area.right() - ui.segmented_width(&shapes);
    let now = Some(usize::from(state.as_table));
    if let Some(index) = ui.segmented("bentuk data", words.t("chart.display"), x, area.y, &shapes, now) {
        state.as_table = index == 1;
    }
    let place = Rect::new(area.x, area.y + 44.0, area.w, HEIGHT);
    let picked = if state.as_table {
        table(ui, summary, cost, place)
    } else {
        plot(ui, state, summary, cost, title, place)
    };
    if let Some(start) = picked.filter(|_| !summary.hourly) {
        state.hour = None;
        state.show_day(iso_day(start).parse().ok());
    }
    place.bottom()
}

fn used_tools(summary: &Summary) -> Vec<&'static str> {
    USAGE_TOOLS
        .into_iter()
        .filter(|tool| summary.buckets.iter().any(|bucket| bucket.tools.contains_key(*tool)))
        .collect()
}

fn plot(
    ui: &mut Ui,
    state: &mut State,
    summary: &Summary,
    cost: bool,
    title: &str,
    area: Rect,
) -> Option<i64> {
    let words = ui.words;
    let buckets = &summary.buckets;
    let last = buckets.len().checked_sub(1)?;
    let series: Vec<(&str, Vec<f64>)> = used_tools(summary)
        .into_iter()
        .map(|tool| {
            (
                tool,
                buckets.iter().map(|one| one.tools.get(tool).map_or(0.0, |all| value(all, cost))).collect(),
            )
        })
        .collect();
    let most = series.iter().flat_map(|(_, values)| values).copied().fold(0.0, f64::max);
    let scale = ticks(most);
    let top = scale[scale.len() - 1];
    let base = area.y + HEIGHT - BOTTOM;
    let step = (area.w - LEFT - RIGHT).max(0.0) / last.max(1) as f32;
    let at_x = |index: usize| area.x + LEFT + index as f32 * step;
    let at_y = |value: f64| base - (value / top) as f32 * (base - area.y - TOP);

    let key = id("grafik");
    let key_hint = words.t(if summary.hourly { "chart.hint" } else { "chart.hintDaily" });
    let shown = state.hour.map(|index| index.min(last));
    let name = |index: usize| {
        let start = buckets[index].start;
        if summary.hourly { words.date_time(start) } else { words.weekday(start) }
    };
    let index = shown.unwrap_or(last);
    let mut spoken = vec![name(index)];
    spoken.extend(
        series.iter().map(|(tool, all)| format!("{} {}", tool_name(tool), amount(words, all[index], cost))),
    );
    let mut node = Node::new(Role::Slider, format!("{title}. {key_hint}")).value(spoken.join(", "));
    node.range = Some([index as f64, 0.0, last as f64]);
    let press = ui.press(key, area, 6.0, node);
    ui.hand &= !(press.hovered && summary.hourly);
    let mut hour = if press.hovered {
        let offset = (ui.mouse().0 - area.x - LEFT) / step.max(0.001);
        Some((offset.round().max(0.0) as usize).min(last))
    } else if press.focused && ui.focus_visible {
        Some(index)
    } else {
        None
    };
    if press.focused {
        hour = steer(ui, index, last).or(hour);
    }
    state.hour = hour;

    for tick in &scale {
        let y = at_y(*tick);
        ui.rule(area.x + LEFT, y, area.w - LEFT - RIGHT);
        let text = if cost { words.money_axis(*tick) } else { words.compact(*tick as i64) };
        ui.right(&text, Rect::new(area.x, y - 9.0, LEFT - 10.0, 18.0), SMALL, ui.theme.muted);
    }
    let spacing = ((64.0 / step.max(1.0)).ceil() as usize).max(1);
    for index in (0..=last).filter(|index| (last - index) % spacing == 0) {
        let start = buckets[index].start;
        let text = if summary.hourly { words.time(start) } else { words.day(start) };
        let (left, align) = match index {
            _ if index == last => (at_x(index) - 80.0, Align::Right),
            0 => (at_x(index), Align::Left),
            _ => (at_x(index) - 40.0, Align::Center),
        };
        ui.text(&text, Rect::new(left, area.bottom() - 20.0, 80.0, 18.0), SMALL, ui.theme.muted, align);
    }

    // Terbuka dari kiri ke kanan, mengikuti arah waktu.
    let time = ui.scene(id("grafik terbuka"), (cost, buckets[0].start, buckets.len()));
    ui.moving |= time < 0.8;
    let reveal = spring((time / 0.8).min(1.0) as f32);
    ui.clipped(Rect::new(area.x, area.y - 4.0, LEFT + (area.w - LEFT) * reveal, HEIGHT), |ui| {
        for (tool, values) in &series {
            let color = tool_color(tool, ui.theme);
            let points: Vec<_> =
                values.iter().enumerate().map(|(index, one)| (at_x(index), at_y(*one))).collect();
            let line = curve(&points);
            let moved: Vec<_> = line.iter().map(|(x, y)| (*x, y + ui.shift)).collect();
            ui.canvas.area(&moved, base + ui.shift, Ink(color, 0.1 * ui.alpha));
            ui.line(&line, 2.0, color);
        }
    });
    if let Some(index) = hour {
        let x = at_x(index);
        ui.fill(Rect::new(x - 0.5, area.y + TOP, 1.0, base - area.y - TOP), 0.0, ui.theme.edge);
        for (tool, values) in &series {
            let y = at_y(values[index]);
            ui.fill(Rect::new(x - 5.5, y - 5.5, 11.0, 11.0), 5.5, ui.theme.bg);
            ui.fill(Rect::new(x - 3.5, y - 3.5, 7.0, 7.0), 3.5, tool_color(tool, ui.theme));
        }
        let rows: Vec<_> =
            series.iter().map(|(tool, values)| (*tool, amount(words, values[index], cost))).collect();
        let hint = (!summary.hourly).then(|| words.t("chart.clickHint"));
        bubble(ui, &name(index), &rows, hint, x, area);
    }
    press.clicked.then(|| buckets[hour.unwrap_or(index)].start)
}

/// Berpindah di antara titik grafik dengan papan ketik.
pub fn steer(ui: &mut Ui, from: usize, last: usize) -> Option<usize> {
    let moves = [
        (keys::LEFT, from.saturating_sub(1)),
        (keys::DOWN, from.saturating_sub(1)),
        (keys::RIGHT, (from + 1).min(last)),
        (keys::UP, (from + 1).min(last)),
        (keys::HOME, 0),
        (keys::END, last),
    ];
    let target = moves.into_iter().find_map(|(code, target)| ui.key(code).then_some(target))?;
    (ui.focus_visible, ui.dirty) = (true, true);
    Some(target)
}

pub fn bubble(ui: &mut Ui, title: &str, rows: &[(&str, String)], hint: Option<&str>, x: f32, area: Rect) {
    let mut wide = ui.width(title, SMALL).max(hint.map_or(0.0, |hint| ui.width(hint, SMALL)));
    for (tool, text) in rows {
        wide = wide.max(ui.width(text, STRONG) + ui.width(tool_name(tool), BODY) + 30.0);
    }
    let size =
        (wide.max(152.0) + 24.0, 40.0 + rows.len() as f32 * 21.0 + if hint.is_some() { 24.0 } else { 0.0 });
    // Pindah ke kiri garis agar tidak keluar dari grafik.
    let left = if x > area.x + area.w / 2.0 { x - size.0 - 12.0 } else { x + 12.0 };
    let panel = Rect::new(left, area.y + 12.0, size.0, size.1);
    ui.shadow(panel, 8.0, 18.0, 0.22);
    ui.fill(panel, 8.0, ui.theme.raised);
    ui.stroke(panel, 8.0, ui.theme.line);
    let mut y = panel.y + 8.0;
    ui.left(title, Rect::new(left + 12.0, y, size.0, 18.0), SMALL, ui.theme.muted);
    y += 24.0;
    for (tool, text) in rows {
        ui.fill(Rect::new(left + 12.0, y + 9.5, 12.0, 2.0), 1.0, tool_color(tool, ui.theme));
        let number = ui.width(text, STRONG);
        ui.left(text, Rect::new(left + 32.0, y, number + 1.0, 21.0), STRONG, ui.theme.ink);
        ui.left(tool_name(tool), Rect::new(left + 40.0 + number, y, size.0, 21.0), BODY, ui.theme.muted);
        y += 21.0;
    }
    if let Some(hint) = hint {
        ui.left(hint, Rect::new(left + 12.0, y + 4.0, size.0, 18.0), SMALL, ui.theme.muted);
    }
}

/// Angka yang sama sebagai tabel, terbaru di atas.
fn table(ui: &mut Ui, summary: &Summary, cost: bool, area: Rect) -> Option<i64> {
    let words = ui.words;
    let tools = used_tools(summary);
    let first = 190.0_f32.min(area.w * 0.4);
    let wide = (area.w - first - 8.0) / (tools.len() + 1) as f32;
    let column = |index: usize, y: f32| Rect::new(area.x + first + index as f32 * wide, y, wide - 4.0, 34.0);
    ui.left(words.t("chart.when"), Rect::new(area.x, area.y, first, 34.0), BODY, ui.theme.muted);
    for (index, tool) in tools.iter().enumerate() {
        ui.right(tool_name(tool), column(index, area.y), BODY, ui.theme.muted);
    }
    ui.right(words.t("chart.total"), column(tools.len(), area.y), BODY, ui.theme.muted);
    ui.rule(area.x, area.y + 33.0, area.w);
    let body = Rect::new(area.x, area.y + 34.0, area.w, area.h - 34.0);
    let mut picked = None;
    ui.scroll("tabel grafik", body, |ui, content| {
        for (row, bucket) in summary.buckets.iter().rev().enumerate() {
            let y = content.y + row as f32 * 34.0;
            let label =
                if summary.hourly { words.date_time(bucket.start) } else { words.weekday(bucket.start) };
            let place = Rect::new(area.x, y, first, 34.0);
            let values: Vec<f64> = tools
                .iter()
                .map(|tool| bucket.tools.get(*tool).map_or(0.0, |all| value(all, cost)))
                .collect();
            let total = amount(words, values.iter().sum(), cost);
            if summary.hourly {
                ui.left(&label, place, BODY, ui.theme.ink);
                ui.say(Role::Label, &format!("{label}: {total}"), place);
            } else if link(ui, ("hari", bucket.start), &label, place, true).clicked {
                picked = Some(bucket.start);
            }
            for (index, one) in values.iter().enumerate() {
                ui.right(&amount(words, *one, cost), column(index, y), BODY, ui.theme.ink);
            }
            ui.right(&total, column(tools.len(), y), STRONG, ui.theme.ink);
            ui.rule(area.x, y + 33.0, area.w);
        }
        summary.buckets.len() as f32 * 34.0
    });
    picked
}

/// Pola jam kerja: kapan token paling banyak terpakai dalam seminggu.
pub fn activity(ui: &mut Ui, summary: &Summary, cost: bool, x: f32, y: f32, w: f32, time: f64) -> f32 {
    let words = ui.words;
    let amount_of = |day: usize, hour: usize| {
        let cell = &summary.activity[day][hour];
        if cost { cell.cost } else { cell.tokens as f64 }
    };
    let cells = (0..summary.activity.len()).flat_map(|day| (0..24).map(move |hour| (day, hour)));
    let Some(busiest) =
        cells.max_by(|a, b| amount_of(a.0, a.1).total_cmp(&amount_of(b.0, b.1)).then(b.cmp(a)))
    else {
        return y;
    };
    let largest = amount_of(busiest.0, busiest.1);
    let (left, gap) = (x + 42.0, 2.0);
    let wide = (w - 42.0) / 24.0;
    let area = Rect::new(x, y + 34.0, w, 7.0 * 22.0 + 18.0);
    let mut hovered = None;
    // Tabel dibuka dari kiri ke kanan.
    let shown = Rect { w: w * ui.entered(time, 0), ..area };
    ui.clipped(shown, |ui| {
        for day in 0..summary.activity.len() {
            let top = area.y + day as f32 * 22.0;
            let name = words.weekday_short(clock_at(day, 0));
            ui.left(name, Rect::new(x, top, 40.0, 20.0), SMALL, ui.theme.muted);
            for hour in 0..24 {
                let cell = Rect::new(left + hour as f32 * wide, top, wide - gap, 20.0);
                let value = amount_of(day, hour);
                // Akar kuadrat membuat jam yang sepi tetap terbedakan dari jam kosong.
                let color = if value <= 0.0 {
                    ui.theme.sunken
                } else {
                    let strength = 0.18 + 0.82 * (value / largest).sqrt() as f32;
                    mix(ui.theme.activity, strength, ui.theme.bg)
                };
                ui.fill(cell, 3.0, color);
                if ui.over(cell) {
                    hovered = Some((day, hour));
                    ui.canvas.stroke(
                        cell.grown(1.0).moved(0.0, ui.shift),
                        4.0,
                        2.0,
                        Ink(ui.theme.ink, ui.alpha),
                    );
                }
            }
        }
        for hour in [0, 6, 12, 18, 23] {
            let place = Rect::new(left + hour as f32 * wide, area.bottom() - 18.0, 40.0, 18.0);
            ui.left(&format!("{hour:02}"), place, SMALL, ui.theme.muted);
        }
    });
    let (day, hour) = hovered.unwrap_or(busiest);
    let when = words.hour_of_week(clock_at(day, hour));
    let key = if hovered.is_some() { "activity.at" } else { "activity.busiest" };
    let text = words.fill(key, &[("time", &when), ("value", &amount(words, amount_of(day, hour), cost))]);
    let title = words.t("activity.title");
    ui.heading(title, x, y, w / 2.0);
    ui.right(&text, Rect::new(x, y, w, 22.0), BODY, ui.theme.muted);
    ui.node(id("jam tersibuk"), area, Node::new(Role::Image, format!("{title}. {text}")));
    area.bottom()
}

/// Senin, 1 Januari 2024 menjadi titik awal untuk menulis nama hari menurut bahasa.
fn clock_at(day: usize, hour: usize) -> i64 {
    let time = Local.with_ymd_and_hms(2024, 1, 1 + day as u32, hour as u32, 0, 0);
    time.earliest().map_or(0, |time| time.timestamp_millis())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_covers_the_largest_value_with_round_numbers() {
        assert_eq!(ticks(4.2e9), [0.0, 2e9, 4e9, 6e9]);
        assert_eq!(ticks(0.0), [0.0, 1.0]);
        assert!(*ticks(7.0).last().unwrap() >= 7.0);
    }

    #[test]
    fn the_curve_passes_every_point_and_never_overshoots() {
        let points = [(0.0, 10.0), (30.0, 10.0), (60.0, 90.0), (90.0, 0.0)];
        let line = curve(&points);
        assert!(points.iter().all(|point| line.contains(point)));
        assert!(line.iter().all(|(_, y)| (-0.01..=90.01).contains(y)));
    }
}
