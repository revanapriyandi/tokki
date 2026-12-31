//! Dialog perjalanan satu sesi: angka utamanya, isi konteks dari waktu ke waktu, dan modelnya.

use accesskit::Role;

use super::super::canvas::{Align, Ink, Rect};
use super::super::theme::{BODY, SMALL, STRONG, tool_color};
use super::super::ui::{Button, Node, Ui, id};
use super::super::words::{Words, folder_name};
use super::chart::{steer, ticks};
use super::model::{Command, State};
use super::overview::open_project;
use super::parts::{figures, list_skeleton, notice, tool_name};
use crate::usage::session::Detail;

const PLOT: f32 = 190.0;
const AXIS: f32 = 48.0;
const MODEL: f32 = 40.0;

/// Judul dialognya: nama folder proyeknya.
pub fn name(words: Words, state: &State) -> String {
    let folder = state.session.as_ref().map_or("", |detail| folder_name(&detail.project));
    if folder.is_empty() { words.t("breakdown.noProject").to_owned() } else { folder.to_owned() }
}

fn duration(words: Words, milliseconds: i64) -> String {
    let minutes = milliseconds / 60_000;
    let part = |key: &str, count: i64| words.fill(key, &[("count", &count.to_string())]);
    match (minutes / 60, minutes % 60) {
        (0, minutes) => part("unit.minutes", minutes),
        (hours, 0) => part("unit.hours", hours),
        (hours, minutes) => format!("{} {}", part("unit.hours", hours), part("unit.minutes", minutes)),
    }
}

pub fn draw(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    if let Some(error) = state.session_error.clone() {
        let text = words.fill("app.failed", &[("error", &error)]);
        let (bottom, retry) = notice(ui, x, y, w, &text, Some(words.t("app.retry")));
        if retry && let Some((session, tool)) = state.session_key() {
            state.send(Command::LoadSession(session, tool));
        }
        return bottom;
    }
    let Some(detail) = state.session.clone() else {
        return list_skeleton(ui, Rect::new(x, y, w, 0.0), 5, false);
    };
    let when = format!(
        "{} · {} – {}",
        tool_name(&detail.tool),
        words.date_time(detail.started_at),
        words.date_time(detail.ended_at)
    );
    let button = Button::new(words.t("session.openProject"));
    let wide = ui.button_width(&button);
    ui.left(&when, Rect::new(x, y, w - wide - 16.0, 32.0), BODY, ui.theme.muted);
    ui.say(Role::Label, &when, Rect::new(x, y, w - wide - 16.0, 32.0));
    if ui.button("buka proyek sesi", x + w - wide, y, wide, &button) {
        state.open(None);
        open_project(state, detail.project.clone(), detail.tool.clone());
    }
    let items = [
        (words.t("breakdown.tokens"), words.compact(detail.totals.tokens)),
        (words.t("overview.cost"), words.money(detail.totals.cost)),
        (words.t("totals.requests"), words.number(detail.totals.requests)),
        (words.t("session.active"), duration(words, detail.active_ms)),
        (words.t("session.compacted"), words.number(detail.compactions as i64)),
    ];
    let time = ui.scene(id("rincian sesi"), &detail.id);
    let y = figures(ui, x, y + 52.0, w, time, &items) + 32.0;
    ui.heading(words.t("session.context"), x, y, w);
    ui.paragraph(words.t("session.contextHint"), x, y + 24.0, w, SMALL, ui.theme.muted);
    let y = plot(ui, state, &detail, Rect::new(x, y + 56.0, w, PLOT)) + 32.0;
    models(ui, &detail, x, y, w, time)
}

fn plot(ui: &mut Ui, state: &mut State, detail: &Detail, area: Rect) -> f32 {
    let words = ui.words;
    let points = &detail.points;
    let Some(last) = points.len().checked_sub(1) else { return area.y };
    let scale = ticks(points.iter().map(|point| point.tokens).max().unwrap_or(0) as f64);
    let top = scale[scale.len() - 1];
    let plot = Rect::new(area.x + AXIS, area.y + 6.0, area.w - AXIS - 8.0, area.h - 34.0);
    for tick in &scale {
        let y = plot.bottom() - (tick / top) as f32 * plot.h;
        ui.rule(plot.x, y, plot.w);
        let place = Rect::new(area.x, y - 9.0, AXIS - 10.0, 18.0);
        ui.right(&words.compact(*tick as i64), place, SMALL, ui.theme.muted);
    }
    let step = plot.w / last.max(1) as f32;
    let at = |index: usize| {
        let high = (points[index].tokens as f64 / top) as f32 * plot.h;
        (plot.x + index as f32 * step, plot.bottom() - high)
    };
    let line: Vec<_> = (0..=last).map(at).collect();
    let color = tool_color(&detail.tool, ui.theme);
    let moved: Vec<_> = line.iter().map(|(x, y)| (*x, y + ui.shift)).collect();
    ui.canvas.area(&moved, plot.bottom() + ui.shift, Ink(color, 0.12 * ui.alpha));
    for (index, _) in points.iter().enumerate().filter(|(_, point)| point.compacted) {
        ui.fill(Rect::new(at(index).0 - 0.5, plot.y, 1.0, plot.h), 0.0, ui.theme.warn_fill);
    }
    ui.line(&line, 2.0, color);
    for (index, align) in [(0, Align::Left), (last, Align::Right)] {
        let place = Rect::new(plot.x, plot.bottom() + 8.0, plot.w, 18.0);
        ui.text(&words.date_time(points[index].at), place, SMALL, ui.theme.muted, align);
    }

    let shown = state.session_point.map_or(last, |index| index.min(last));
    let text = |index: usize| {
        let point = points[index];
        let mut text = format!("{}: {}", words.date_time(point.at), words.compact(point.tokens));
        if let Some(window) = detail.window {
            let used = words.whole_percent(point.tokens as f64 / window as f64);
            text += &format!(" ({used})");
        }
        if point.compacted {
            text += &format!(", {}", words.t("session.justCompacted"));
        }
        text
    };
    let label = format!("{}. {}", words.t("session.context"), words.t("chart.hint"));
    let mut node = Node::new(Role::Slider, label).value(text(shown));
    node.range = Some([shown as f64, 0.0, last as f64]);
    let press = ui.press(id("grafik sesi"), Rect { h: plot.h + 6.0, ..plot }, 6.0, node);
    ui.hand &= !press.hovered;
    let mut picked = if press.hovered {
        Some((((ui.mouse().0 - plot.x) / step.max(0.001)).round().max(0.0) as usize).min(last))
    } else {
        (press.focused && ui.focus_visible).then_some(shown)
    };
    if press.focused {
        picked = steer(ui, shown, last).or(picked);
    }
    state.session_point = picked;
    if let Some(index) = picked {
        let (x, y) = at(index);
        ui.fill(Rect::new(x - 5.5, y - 5.5, 11.0, 11.0), 5.5, ui.theme.raised);
        ui.fill(Rect::new(x - 3.5, y - 3.5, 7.0, 7.0), 3.5, color);
        let text = text(index);
        let wide = ui.width(&text, SMALL).ceil() + 20.0;
        let left = (x - wide / 2.0).clamp(plot.x, (plot.right() - wide).max(plot.x));
        let pill = Rect::new(left, (y - 36.0).max(plot.y), wide, 26.0);
        ui.shadow(pill, 6.0, 12.0, 0.2);
        ui.fill(pill, 6.0, ui.theme.raised);
        ui.stroke(pill, 6.0, ui.theme.line);
        ui.text(&text, pill, SMALL, ui.theme.ink, Align::Center);
    }
    area.bottom()
}

fn models(ui: &mut Ui, detail: &Detail, x: f32, y: f32, w: f32, time: f64) -> f32 {
    let words = ui.words;
    ui.heading(words.t("overview.models"), x, y, w);
    let mut y = y + 30.0;
    for (index, model) in detail.models.iter().enumerate() {
        ui.rule(x, y, w);
        let share = model.totals.tokens as f64 / detail.totals.tokens.max(1) as f64;
        let is_priced = model.totals.unpriced_tokens < model.totals.tokens;
        let cost =
            if is_priced { words.money(model.totals.cost) } else { words.t("breakdown.noPrice").to_owned() };
        let tokens = words.compact(model.totals.tokens);
        let line = Rect::new(x, y, w, MODEL);
        ui.left(&model.name, Rect { w: w * 0.4, ..line }, STRONG, ui.theme.ink);
        let bar = Rect::new(x + w * 0.42, y + 17.0, w * 0.2, 6.0);
        ui.fill(bar, 3.0, ui.theme.sunken);
        let wide = (bar.w * share as f32 * ui.entered(time, index)).max(4.0);
        ui.fill(Rect { w: wide, ..bar }, 3.0, tool_color(&detail.tool, ui.theme));
        ui.right(&tokens, Rect { w: w * 0.8, ..line }, BODY, ui.theme.ink);
        ui.right(&cost, line, BODY, if is_priced { ui.theme.ink } else { ui.theme.muted });
        ui.say(Role::Label, &format!("{}: {tokens}, {cost}", model.name), line);
        y += MODEL;
    }
    y
}
