//! Garis waktu sesi dalam satu hari. Sesi yang berjalan bersamaan terlihat bertumpuk.

use accesskit::Role;

use super::super::super::canvas::{Align, Rect};
use super::super::super::theme::{BODY, SMALL, tool_color};
use super::super::super::ui::{Node, Ui, id};
use super::super::super::words::folder_name;
use super::super::model::{State, View};
use super::super::parts::tool_name;
use super::{PADDING, card, period, title};
use crate::usage::summary::Summary;

pub const HEIGHT: f32 = 348.0;
const ROW: f32 = 40.0;
const NAME: f32 = 172.0;
const MARKS: usize = 6;

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, area: Rect, time: f64) {
    let words = ui.words;
    let line = &summary.timeline;
    card(ui, area);
    let heading = match state.day {
        Some(_) => words.fill("overview.sessionsOn", &[("day", &period(words, state))]),
        None => words.t("overview.sessions").to_owned(),
    };
    let wide = area.w - 2.0 * PADDING;
    if line.tracks.is_empty() {
        title(ui, &heading, words.t("overview.noSessions"), area, wide);
        return;
    }
    let values = [("count", &*line.sessions.to_string()), ("peak", &*line.peak.to_string())];
    title(ui, &heading, &words.fill("overview.sessionsHint", &values), area, wide);

    let lane = Rect::new(area.x + PADDING + NAME, area.y + 70.0, wide - NAME, 6.0 * ROW);
    let length = (line.end - line.start).max(1) as f32;
    let at = |moment: i64| lane.x + (moment - line.start) as f32 / length * lane.w;
    for mark in 0..=MARKS {
        let moment = line.start + (line.end - line.start) * mark as i64 / MARKS as i64;
        let x = at(moment);
        ui.fill(Rect::new(x, lane.y, 1.0, lane.h), 0.0, ui.theme.line);
        let (left, align) = match mark {
            0 => (x, Align::Left),
            MARKS => (x - 80.0, Align::Right),
            _ => (x - 40.0, Align::Center),
        };
        let place = Rect::new(left, lane.bottom() + 8.0, 80.0, 18.0);
        ui.text(&words.time(moment), place, SMALL, ui.theme.muted, align);
    }

    let mut chosen = None;
    let shown = Rect { w: NAME + PADDING + lane.w * ui.entered(time, 6), x: area.x, ..lane };
    for (index, track) in line.tracks.iter().enumerate() {
        let row = Rect::new(area.x + 8.0, lane.y + index as f32 * ROW, area.w - 16.0, ROW);
        let folder = folder_name(&track.project);
        let name = if folder.is_empty() { words.t("breakdown.noProject") } else { folder };
        let (first, last) = (track.spans[0].0, track.spans[track.spans.len() - 1].1);
        let tokens = words.compact(track.tokens);
        // Semua modelnya disebut di petunjuk, sedangkan barisnya cukup model utamanya.
        let models: Vec<_> =
            track.models.iter().map(|(name, tokens)| format!("{name} {}", words.compact(*tokens))).collect();
        let models = models.join(", ");
        let main = match track.models.as_slice() {
            [] => String::new(),
            [(name, _)] => name.clone(),
            [(name, _), rest @ ..] => format!("{name} +{}", rest.len()),
        };
        let detail = format!(
            "{} · {tokens} · {}–{} · {models}",
            tool_name(&track.tool),
            words.time(first),
            words.time(last)
        );
        let key = id(("garis sesi", &track.id));
        let press = ui.press(key, row, 6.0, Node::new(Role::Button, format!("{name}, {detail}")));
        ui.tip(key, press, &detail, row);
        ui.wash(row, 6.0, ui.theme.sunken, press.glow);
        let color = tool_color(&track.tool, ui.theme);
        ui.fill(Rect::new(area.x + PADDING, row.y + 11.0, 6.0, 6.0), 3.0, color);
        let place = Rect::new(area.x + PADDING + 14.0, row.y + 3.0, NAME - 26.0, 19.0);
        ui.left(name, place, BODY, ui.theme.ink);
        ui.left(&main, place.moved(0.0, 18.0), SMALL, ui.theme.muted);
        ui.fill(Rect::new(lane.x, row.y + 19.5, lane.w, 1.0), 0.0, ui.theme.line);
        ui.clipped(shown, |ui| {
            for (start, end) in &track.spans {
                // Potongan sesaat tetap terlihat, dan tidak keluar dari tepi kanannya.
                let wide = (at(*end) - at(*start)).max(4.0);
                let x = at(*start).min(lane.right() - wide);
                ui.fill(Rect::new(x, row.y + 14.0, wide, 12.0), 3.0, color);
            }
        });
        if press.clicked {
            chosen = Some((track.id.clone(), track.tool.clone()));
        }
    }
    if let Some((session, tool)) = chosen {
        state.show_session(session, tool);
    }
}

/// Pemakaian tanpa folder tidak bisa disaring menurut proyek, jadi alatnya yang dipakai.
pub fn open_project(state: &mut State, project: String, tool: String) {
    state.show_view(View::Tokens);
    if project.is_empty() {
        state.show_tool(Some(tool));
    } else {
        state.show_project(Some(project));
    }
}
