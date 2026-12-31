//! Token sepanjang rentang sebagai batang bertumpuk menurut alat.

use accesskit::Role;

use super::super::super::canvas::{Align, Rect};
use super::super::super::theme::{SMALL, tool_color};
use super::super::super::ui::{Node, Ui, id};
use super::super::super::words::{Words, iso_day};
use super::super::chart::{bubble, steer, ticks};
use super::super::model::State;
use super::super::parts::tool_name;
use super::{PADDING, card, title};
use crate::usage::summary::Summary;

pub const HEIGHT: f32 = 352.0;
/// Rentang yang lebih panjang dari ini digabung per minggu, supaya batangnya tetap bisa disorot.
const MOST_DAYS: usize = 60;
const AXIS: f32 = 44.0;

pub struct Bar {
    pub start: i64,
    /// Token tiap alat, urut seperti `Summary::tools`.
    pub tokens: Vec<i64>,
}

/// Minggu terakhir selalu berakhir hari ini. Yang mungkin kurang dari tujuh hari hanya minggu pertama.
pub fn group(summary: &Summary) -> (Vec<Bar>, bool) {
    let weekly = summary.buckets.len() > MOST_DAYS;
    let size = if weekly { 7 } else { 1 };
    let sum = |days: &[crate::usage::summary::Bucket], tool: &str| {
        days.iter().filter_map(|day| day.tools.get(tool)).map(|totals| totals.tokens).sum()
    };
    let mut bars: Vec<Bar> = summary
        .buckets
        .rchunks(size)
        .map(|days| Bar {
            start: days[0].start,
            tokens: summary.tools.iter().map(|group| sum(days, &group.tool)).collect(),
        })
        .collect();
    bars.reverse();
    (bars, weekly)
}

fn name(words: Words, start: i64, hourly: bool, weekly: bool) -> String {
    match (hourly, weekly) {
        (true, _) => words.date_time(start),
        (_, true) => words.fill("overview.weekOf", &[("day", &words.day(start))]),
        _ => words.weekday(start),
    }
}

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, area: Rect, time: f64) {
    let words = ui.words;
    let (bars, weekly) = group(summary);
    let Some(last) = bars.len().checked_sub(1) else { return };
    let (heading, hint) = match (summary.hourly, weekly) {
        (true, _) => ("chart.tokensHourly", "overview.eachHour"),
        (_, true) => ("overview.weekly", "overview.eachWeek"),
        _ => ("chart.tokensDaily", "overview.eachDay"),
    };
    let heading = words.t(heading);
    card(ui, area);
    title(ui, heading, words.t(hint), area, area.w - 2.0 * PADDING);

    let plot = Rect::new(
        area.x + PADDING + AXIS,
        area.y + 76.0,
        area.w - 2.0 * PADDING - AXIS,
        area.h - 76.0 - 44.0,
    );
    let most = bars.iter().map(|bar| bar.tokens.iter().sum::<i64>()).max().unwrap_or(0);
    let scale = ticks(most as f64);
    let top = scale[scale.len() - 1];
    for tick in &scale {
        let y = plot.bottom() - (tick / top) as f32 * plot.h;
        ui.rule(plot.x, y, plot.w);
        let place = Rect::new(area.x + PADDING, y - 9.0, AXIS - 10.0, 18.0);
        ui.right(&words.compact(*tick as i64), place, SMALL, ui.theme.muted);
    }

    let step = plot.w / bars.len() as f32;
    let opens = !summary.hourly && !weekly;
    let at = state.hour.map_or(last, |index| index.min(last));
    let mut spoken = vec![name(words, bars[at].start, summary.hourly, weekly)];
    spoken.extend(
        summary
            .tools
            .iter()
            .zip(&bars[at].tokens)
            .map(|(group, tokens)| format!("{} {}", tool_name(&group.tool), words.compact(*tokens))),
    );
    let key_hint = words.t(if opens { "chart.hintDaily" } else { "chart.hint" });
    let mut node = Node::new(Role::Slider, format!("{heading}. {key_hint}")).value(spoken.join(", "));
    node.range = Some([at as f64, 0.0, last as f64]);
    let press = ui.press(id("batang ringkasan"), Rect { h: plot.h + 24.0, ..plot }, 6.0, node);
    ui.hand &= !(press.hovered && !opens);
    let mut picked = if press.hovered {
        Some((((ui.mouse().0 - plot.x) / step).max(0.0) as usize).min(last))
    } else {
        (press.focused && ui.focus_visible).then_some(at)
    };
    if press.focused {
        picked = steer(ui, at, last).or(picked);
    }
    state.hour = picked;

    let spacing = ((56.0 / step).ceil() as usize).max(1);
    for (index, bar) in bars.iter().enumerate() {
        let shown = ui.entered(time, 2 + index * 5 / bars.len());
        let goal = if picked.is_none_or(|one| one == index) { 1.0 } else { 0.32 };
        let strength = ui.ease(id(("redup batang", index)), goal, 16.0);
        let x = plot.x + index as f32 * step;
        ui.faded(strength, |ui| {
            column(ui, summary, bar, Rect::new(x, plot.y, step, plot.h), top, shown);
        });
        if (last - index).is_multiple_of(spacing) {
            let text = if summary.hourly { words.time(bar.start) } else { words.day(bar.start) };
            let middle = (x + step / 2.0).clamp(plot.x + 20.0, plot.right() - 20.0);
            let place = Rect::new(middle - 40.0, plot.bottom() + 8.0, 80.0, 18.0);
            ui.text(&text, place, SMALL, ui.theme.muted, Align::Center);
        }
    }
    if let Some(index) = picked {
        let used = summary.tools.iter().zip(&bars[index].tokens).filter(|(_, tokens)| **tokens > 0);
        let rows: Vec<_> =
            used.map(|(group, tokens)| (group.tool.as_str(), words.compact(*tokens))).collect();
        let title = name(words, bars[index].start, summary.hourly, weekly);
        let hint = opens.then(|| words.t("chart.clickHint"));
        bubble(ui, &title, &rows, hint, plot.x + (index as f32 + 0.5) * step, plot);
    }
    if press.clicked && opens {
        let start = bars[picked.unwrap_or(at)].start;
        state.hour = None;
        state.show_day(iso_day(start).parse().ok());
    }
}

/// Satu batang, alat terbesar di bawah. Celah setipis satu piksel memisahkan bagiannya.
pub fn column(ui: &mut Ui, summary: &Summary, bar: &Bar, area: Rect, top: f64, shown: f32) {
    let wide = (area.w * 0.74).min(36.0);
    let x = area.x + (area.w - wide) / 2.0;
    let mut y = area.bottom();
    for (group, tokens) in summary.tools.iter().zip(&bar.tokens) {
        let high = (*tokens as f64 / top) as f32 * area.h * shown;
        if high <= 0.0 {
            continue;
        }
        y -= high;
        let part = Rect::new(x, y, wide, (high - 1.0).max(0.75));
        ui.fill(part, 2.5_f32.min(part.h / 2.0), tool_color(&group.tool, ui.theme));
    }
}
