//! Kartu besar: total token, porsi setiap alat, dan bola yang berputar ke alat yang disorot.

use accesskit::Role;

use super::super::super::canvas::Rect;
use super::super::super::theme::{BODY, Font, HUGE, SMALL, tool_color};
use super::super::super::ui::{Node, Ui, id};
use super::super::super::words::Words;
use super::super::model::{State, View};
use super::super::parts::tool_name;
use super::sessions::open_project;
use super::{PADDING, card, globe, period, title};
use crate::usage::summary::Summary;

pub const HEIGHT: f32 = 316.0;
/// Alat setelah ini digabung, supaya tiap bagian tetap terbaca.
const MOST: usize = 4;
/// Model yang disebut di bawah angka besarnya.
const MODELS: usize = 3;
const SHARE: Font = Font { size: 20.0, weight: 600 };

#[derive(Clone)]
pub struct Project {
    pub path: String,
    pub tool: String,
    pub tokens: i64,
}

pub struct Slice {
    /// Kosong untuk gabungan alat lain.
    pub tool: Option<String>,
    pub name: String,
    pub color: u32,
    pub tokens: i64,
    /// Tiap proyeknya, terbesar dulu.
    pub projects: Vec<Project>,
}

fn slices(ui: &Ui, summary: &Summary) -> Vec<Slice> {
    let tools: Vec<_> = summary.tools.iter().filter(|group| group.totals.tokens > 0).collect();
    let alone = if tools.len() > MOST { MOST - 1 } else { tools.len() };
    let projects = |among: &[&str]| {
        let found = summary.projects.iter().filter(|one| among.contains(&one.tool.as_str()));
        let project = |one: &crate::usage::summary::Group| Project {
            path: one.name.clone(),
            tool: one.tool.clone(),
            tokens: one.totals.tokens,
        };
        found.map(project).collect()
    };
    let mut all: Vec<Slice> = tools[..alone]
        .iter()
        .map(|group| Slice {
            tool: Some(group.tool.clone()),
            name: tool_name(&group.tool).to_owned(),
            color: tool_color(&group.tool, ui.theme),
            tokens: group.totals.tokens,
            projects: projects(&[&group.tool]),
        })
        .collect();
    let rest: Vec<&str> = tools[alone..].iter().map(|group| group.tool.as_str()).collect();
    if !rest.is_empty() {
        all.push(Slice {
            tool: None,
            name: ui.words.t("overview.others").to_owned(),
            color: ui.theme.edge,
            tokens: tools[alone..].iter().map(|group| group.totals.tokens).sum(),
            projects: projects(&rest),
        });
    }
    all
}

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, area: Rect, time: f64) {
    let words = ui.words;
    let slices = slices(ui, summary);
    let total = summary.totals.tokens.max(1);
    card(ui, area);
    let left = Rect::new(area.x + PADDING, area.y, area.w * 0.44 - PADDING, area.h);
    let legend = Rect::new(left.x - 8.0, area.bottom() - 98.0, left.w + 8.0, 82.0);
    let wide = legend.w / slices.len().max(1) as f32;
    let cell = |index: usize| Rect::new(legend.x + index as f32 * wide, legend.y, wide, legend.h);

    // Sorotan bertahan selama kursor masih di kartu, supaya bolanya sempat dilihat.
    let mut picked = state.slice.filter(|index| *index < slices.len() && ui.over(area));
    let mut presses = Vec::new();
    for (index, slice) in slices.iter().enumerate() {
        let share = words.percent(slice.tokens as f64 / total as f64);
        let label = format!("{}, {share}, {}", slice.name, words.compact(slice.tokens));
        let press = ui.press(id(("porsi", index)), cell(index), 8.0, Node::new(Role::Button, label));
        if press.hovered || press.focused && ui.focus_visible {
            picked = Some(index);
        }
        presses.push(press);
    }
    let bar = Rect::new(left.x, area.bottom() - 118.0, left.w, 8.0);
    let widths = widths(&slices, bar.w);
    let mut x = bar.x;
    for (index, wide) in widths.iter().enumerate() {
        if ui.over(Rect::new(x, bar.y - 8.0, *wide, 18.0)) {
            picked = Some(index);
        }
        x += wide + 2.0;
    }
    ui.dirty |= state.slice != picked;
    state.slice = picked;

    let opened = globe::draw(
        ui,
        &mut state.globe,
        &slices,
        picked,
        Rect::new(area.x + area.w * 0.46, area.y + 1.0, area.w * 0.54 - 1.0, area.h - 2.0),
        time,
    );
    title(ui, words.t("overview.byTool"), words.t("overview.byToolHint"), area, left.w);
    headline(ui, state, &slices, picked, total, left);

    let mut x = bar.x;
    for (index, (slice, wide)) in slices.iter().zip(widths).enumerate() {
        let strength = strength(ui, index, picked);
        let grown = ui.ease(id(("tebal porsi", index)), if picked == Some(index) { 14.0 } else { 8.0 }, 14.0);
        let shown = wide * ui.entered(time, index);
        let place = Rect::new(x, bar.y + (8.0 - grown) / 2.0, shown, grown);
        ui.wash(place, 3.0, slice.color, strength);
        x += wide + 2.0;
        let place = cell(index);
        ui.wash(place, 8.0, ui.theme.sunken, if picked == Some(index) { 1.0 } else { 0.0 });
        ui.faded(0.35 + 0.65 * strength, |ui| legend_text(ui, slice, total, place));
    }
    if let Some(project) = opened {
        open_project(state, project.path, project.tool);
    }
    if let Some(index) = presses.iter().position(|press| press.clicked) {
        state.show_view(View::Tokens);
        if let Some(tool) = slices[index].tool.clone() {
            state.show_tool(Some(tool));
        }
    }
}

/// Bagian terkecil tetap terlihat, dan jumlahnya tetap memenuhi batangnya.
fn widths(slices: &[Slice], room: f32) -> Vec<f32> {
    let room = room - 2.0 * slices.len().saturating_sub(1) as f32;
    let total: i64 = slices.iter().map(|slice| slice.tokens).sum();
    let raw: Vec<f32> =
        slices.iter().map(|one| (one.tokens as f32 / total.max(1) as f32 * room).max(6.0)).collect();
    let sum: f32 = raw.iter().sum();
    raw.into_iter().map(|wide| wide * room / sum.max(1.0)).collect()
}

/// Kepekatan sebuah bagian. Yang tidak disorot meredup.
pub fn strength(ui: &mut Ui, index: usize, picked: Option<usize>) -> f32 {
    let goal = if picked.is_none_or(|one| one == index) { 1.0 } else { 0.28 };
    ui.ease(id(("redup porsi", index)), goal, 10.0)
}

fn headline(ui: &mut Ui, state: &State, slices: &[Slice], picked: Option<usize>, total: i64, left: Rect) {
    let words = ui.words;
    let goal = picked.map_or(total, |index| slices[index].tokens);
    let moving = ui.ease(id("angka porsi"), goal as f32, 12.0);
    let settled = (f64::from(moving) - goal as f64).abs() < goal as f64 * 0.001;
    let text = words.compact(if settled { goal } else { moving as i64 });
    let place = Rect::new(left.x, left.y + 68.0, left.w, 64.0);
    ui.left(&text, place, HUGE, ui.theme.ink);
    let period = period(words, state);
    let line = match picked.map(|index| &slices[index]).or(slices.first().filter(|_| slices.len() == 1)) {
        Some(slice) => words.fill("overview.one", &[("tool", &slice.name), ("period", &period)]),
        None => {
            let count = state.summary.as_ref().map_or(0, |summary| summary.tools.len());
            words.fill("overview.all", &[("count", &count.to_string()), ("period", &period)])
        }
    };
    ui.left(&line, Rect::new(left.x, left.y + 136.0, left.w, 21.0), BODY, ui.theme.muted);
    ui.say(Role::Label, &format!("{} {line}", words.compact(goal)), place);
    if let Some(summary) = &state.summary {
        let models = models(words, summary, slices, picked, goal);
        let place = Rect::new(left.x, left.y + 160.0, left.w, 18.0);
        ui.left(&models, place, SMALL, ui.theme.muted);
        ui.say(Role::Label, &models, place);
    }
}

/// Model terbanyak dari bagian yang disorot, misalnya `claude-opus-5-6 82% · claude-haiku-5-5 12%`.
fn models(words: Words, summary: &Summary, slices: &[Slice], picked: Option<usize>, total: i64) -> String {
    let named = |tool: &str| slices.iter().any(|slice| slice.tool.as_deref() == Some(tool));
    let belongs = |tool: &str| match picked.map(|index| &slices[index].tool) {
        None => true,
        Some(Some(one)) => one == tool,
        Some(None) => !named(tool),
    };
    let found = summary.models.iter().filter(|model| belongs(&model.tool)).take(MODELS);
    let share = |tokens: i64| words.percent(tokens as f64 / total.max(1) as f64);
    let texts: Vec<_> = found.map(|model| format!("{} {}", model.name, share(model.totals.tokens))).collect();
    texts.join(" · ")
}

fn legend_text(ui: &mut Ui, slice: &Slice, total: i64, area: Rect) {
    let x = area.x + 8.0;
    let wide = area.w - 12.0;
    let share = ui.words.percent(slice.tokens as f64 / total as f64);
    ui.left(&share, Rect::new(x, area.y + 7.0, wide, 26.0), SHARE, ui.theme.ink);
    ui.fill(Rect::new(x, area.y + 41.0, 6.0, 6.0), 3.0, slice.color);
    ui.left(&slice.name, Rect::new(x + 11.0, area.y + 35.0, wide - 11.0, 18.0), SMALL, ui.theme.ink);
    let tokens = ui.words.compact(slice.tokens);
    ui.left(&tokens, Rect::new(x, area.y + 55.0, wide, 18.0), SMALL, ui.theme.muted);
}
