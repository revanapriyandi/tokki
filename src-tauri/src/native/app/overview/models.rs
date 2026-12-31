//! Setiap model yang dipakai dalam rentang ini, dengan token, biaya, dan porsi cache-nya.

use accesskit::Role;

use super::super::super::canvas::Rect;
use super::super::super::theme::{BODY, SMALL, STRONG, tool_color};
use super::super::super::ui::{Node, Ui, id};
use super::super::insights::cache_ratio;
use super::super::model::{State, View};
use super::super::parts::{show_all, shown_count, tool_name};
use super::{PADDING, card, title};
use crate::usage::summary::{Group, Summary};

const TOP: f32 = 96.0;
const ROW: f32 = 48.0;
const VISIBLE: usize = 6;
const LIST: &str = "model ringkasan";

pub fn height(state: &State, summary: &Summary) -> f32 {
    let count = summary.models.len();
    let more = if count > VISIBLE { 40.0 } else { 0.0 };
    TOP + shown_count(state, LIST, count, VISIBLE) as f32 * ROW + more + 12.0
}

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, area: Rect, time: f64) {
    let words = ui.words;
    card(ui, area);
    let inner = Rect::new(area.x + PADDING, area.y, area.w - 2.0 * PADDING, area.h);
    let count = summary.models.len();
    let hint = words.fill("overview.modelsHint", &[("count", &words.number(count as i64))]);
    title(ui, words.t("overview.models"), &hint, area, inner.w);
    let columns = Columns::new(inner);
    let line = |place: Rect| Rect { y: area.y + TOP - 30.0, h: 24.0, ..place };
    for (key, place) in [
        ("breakdown.share", columns.share),
        ("breakdown.tokens", columns.tokens),
        ("breakdown.cost", columns.cost),
        ("breakdown.requests", columns.requests),
        ("details.cacheShare", columns.cache),
    ] {
        if key == "breakdown.share" {
            ui.left(words.t(key), line(place), SMALL, ui.theme.muted);
        } else {
            ui.right(words.t(key), line(place), SMALL, ui.theme.muted);
        }
    }
    let mut chosen = None;
    let shown = shown_count(state, LIST, count, VISIBLE);
    for (index, model) in summary.models.iter().take(shown).enumerate() {
        let y = area.y + TOP + index as f32 * ROW;
        ui.rule(inner.x, y, inner.w);
        if row(ui, summary, model, &columns, Rect::new(area.x + 8.0, y, area.w - 16.0, ROW), time, index) {
            chosen = Some((model.tool.clone(), model.name.clone()));
        }
    }
    show_all(ui, state, LIST, count, VISIBLE, inner.x - 8.0, area.y + TOP + shown as f32 * ROW);
    if let Some((tool, name)) = chosen {
        state.show_view(View::Tokens);
        state.tool = Some(tool);
        state.show_model(Some(name));
    }
}

struct Columns {
    name: Rect,
    share: Rect,
    tokens: Rect,
    cost: Rect,
    requests: Rect,
    cache: Rect,
}

impl Columns {
    fn new(area: Rect) -> Self {
        let at = |from: f32, to: f32| Rect::new(area.x + area.w * from, area.y, area.w * (to - from), 0.0);
        Self {
            name: at(0.0, 0.27),
            share: at(0.29, 0.5),
            tokens: at(0.5, 0.6),
            cost: at(0.6, 0.74),
            requests: at(0.74, 0.86),
            cache: at(0.86, 1.0),
        }
    }
}

fn row(
    ui: &mut Ui,
    summary: &Summary,
    model: &Group,
    columns: &Columns,
    row: Rect,
    time: f64,
    index: usize,
) -> bool {
    let words = ui.words;
    let totals = &model.totals;
    let share = totals.tokens as f64 / summary.totals.tokens.max(1) as f64;
    let percent = words.percent(share);
    let tokens = words.compact(totals.tokens);
    let is_priced = totals.unpriced_tokens < totals.tokens;
    let cost = if is_priced { words.money(totals.cost) } else { words.t("breakdown.noPrice").to_owned() };
    let requests = words.number(totals.requests);
    let cache = words.percent(cache_ratio(totals));
    let tool = tool_name(&model.tool);
    let spoken = format!("{}, {tool}, {percent}, {tokens}, {cost}, {requests}, {cache}", model.name);
    let key = id(("model ringkasan", &model.tool, &model.name));
    let press = ui.press(key, row, 6.0, Node::new(Role::Button, spoken));
    ui.wash(row, 6.0, ui.theme.sunken, press.glow);
    let color = tool_color(&model.tool, ui.theme);
    let line = |place: Rect, y: f32, h: f32| Rect { y: row.y + y, h, ..place };
    let name = Rect { x: columns.name.x + 16.0, w: columns.name.w - 16.0, ..columns.name };
    ui.fill(Rect::new(columns.name.x, row.y + 14.0, 8.0, 8.0), 4.0, color);
    ui.left(&model.name, line(name, 6.0, 21.0), STRONG, ui.theme.ink);
    ui.left(tool, line(name, 26.0, 18.0), SMALL, ui.theme.muted);

    let bar = Rect::new(columns.share.x, row.y + 21.0, columns.share.w - 72.0, 6.0);
    ui.fill(bar, 3.0, ui.theme.sunken);
    let wide = (bar.w * share as f32 * ui.entered(time, index)).max(4.0);
    ui.fill(Rect { w: wide, ..bar }, 3.0, color);
    let label = Rect::new(bar.right() + 10.0, row.y, 60.0, ROW);
    ui.left(&percent, label, BODY, ui.theme.ink);
    ui.right(&tokens, line(columns.tokens, 0.0, ROW), STRONG, ui.theme.ink);
    let faint = if is_priced { ui.theme.ink } else { ui.theme.muted };
    ui.right(&cost, line(columns.cost, 0.0, ROW), BODY, faint);
    ui.right(&requests, line(columns.requests, 0.0, ROW), BODY, ui.theme.ink);
    ui.right(&cache, line(columns.cache, 0.0, ROW), BODY, ui.theme.ink);
    press.clicked
}
