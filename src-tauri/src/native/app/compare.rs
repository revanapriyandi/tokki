//! Perbandingan biaya bila pemakaian yang sama dikerjakan model lain.

use std::cmp::Ordering;

use accesskit::Role;

use super::super::canvas::Rect;
use super::super::theme::{BODY, STRONG};
use super::super::ui::{Choice, Ui};
use super::super::words::matches;
use super::model::State;
use super::parts::list_skeleton;
use crate::usage::pricing::normalize;
use crate::usage::summary::Summary;

const ROW: f32 = 40.0;
const VISIBLE: usize = 8;
const SHARES: [u32; 4] = [25, 50, 75, 100];

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    ui.heading(words.t("compare.title"), x, y, w);
    let y = y + 24.0;
    let y = y + ui.paragraph(words.t("compare.hint"), x, y, w, BODY, ui.theme.muted) + 14.0;

    let source = state.model.clone().or(state.compare_model.clone());
    let mut choices = vec![Choice::new(words.t("filter.allModels"))];
    choices.extend(summary.model_options.iter().map(Choice::new));
    let now = source.as_ref().and_then(|name| summary.model_options.iter().position(|one| one == name));
    let now = now.map_or(0, |index| index + 1);
    let label = words.t("compare.replace");
    let mut left = x;
    ui.left(label, Rect::new(left, y, 200.0, 32.0), BODY, ui.theme.ink);
    left += ui.width(label, BODY).ceil() + 10.0;
    // Bila halamannya sudah disaring menurut model, model itulah yang diganti.
    if let Some(model) = &state.model {
        let wide = ui.width(model, STRONG).ceil() + 1.0;
        ui.left(model, Rect::new(left, y, wide, 32.0), STRONG, ui.theme.ink);
        left += wide;
    } else {
        let wide = ui.picker_width(&choices, now, false);
        let area = Rect::new(left, y, wide, 32.0);
        if let Some(index) = ui.picker("model yang diganti", label, area, &choices, now, false) {
            state.compare_model = index.checked_sub(1).map(|index| summary.model_options[index].clone());
            state.load_comparison();
        }
        left += wide;
    }
    left += 16.0;
    let shares = SHARES.map(|share| format!("{share}%"));
    let at = SHARES.iter().position(|share| *share == state.compare_share);
    if let Some(index) = ui.segmented("bagian yang diganti", words.t("compare.share"), left, y, &shares, at) {
        state.compare_share = SHARES[index];
    }
    ui.search(
        "cari pembanding",
        words.t("compare.search"),
        x + w - 220.0,
        y,
        220.0,
        &mut state.compare_query,
    );
    let y = y + 48.0;

    let Some(found) = state.comparison.clone() else {
        return list_skeleton(ui, Rect::new(x, y, w, 0.0), 4, false);
    };
    let share = f64::from(state.compare_share) / 100.0;
    let current = summary.totals.cost;
    let swapped = |cost: f64| current - share * (found.actual - cost);
    let own = source.as_deref().map(normalize);
    let query = state.compare_query.trim();
    let shown: Vec<_> = found
        .candidates
        .iter()
        .filter(|one| Some(&one.model) != own.as_ref())
        .filter(|one| if query.is_empty() { one.used } else { matches(query, &[&one.model]) })
        .take(VISIBLE)
        .collect();
    let most = shown.iter().map(|one| swapped(one.cost)).fold(current, f64::max).max(1e-9);
    let mut y = row(ui, words.t("compare.now"), current, None, most, Rect::new(x, y, w, ROW));
    if shown.is_empty() {
        ui.rule(x, y, w);
        ui.left(words.t("compare.none"), Rect::new(x, y, w, ROW), BODY, ui.theme.muted);
        ui.say(Role::Label, words.t("compare.none"), Rect::new(x, y, w, ROW));
        return y + ROW;
    }
    for one in shown {
        let cost = swapped(one.cost);
        y = row(ui, &one.model, cost, Some(cost - current), most, Rect::new(x, y, w, ROW));
    }
    y
}

/// Mengembalikan tepi bawahnya.
fn row(ui: &mut Ui, name: &str, cost: f64, change: Option<f64>, most: f64, area: Rect) -> f32 {
    let words = ui.words;
    ui.rule(area.x, area.y, area.w);
    ui.left(name, Rect { w: area.w * 0.3, ..area }, STRONG, ui.theme.ink);
    let bar = Rect::new(area.x + area.w * 0.32, area.y + 17.0, area.w * 0.34, 6.0);
    ui.fill(bar, 3.0, ui.theme.sunken);
    let color = if change.is_none() { ui.theme.ink } else { ui.theme.activity };
    ui.fill(Rect { w: (bar.w * (cost / most) as f32).max(4.0), ..bar }, 3.0, color);
    let money = words.money(cost);
    ui.right(&money, Rect { w: area.w * 0.8, ..area }, BODY, ui.theme.ink);
    let mut spoken = format!("{name}: {money}");
    if let Some(change) = change {
        let cents = (change * 100.0).round();
        let (text, color) = match cents.partial_cmp(&0.0) {
            Some(Ordering::Less) => {
                (words.fill("compare.cheaper", &[("value", &words.money(-change))]), ui.theme.good)
            }
            Some(Ordering::Greater) => {
                (words.fill("compare.dearer", &[("value", &words.money(change))]), ui.theme.muted)
            }
            _ => (words.t("compare.same").to_owned(), ui.theme.muted),
        };
        ui.right(&text, area, BODY, color);
        spoken = format!("{spoken}, {text}");
    }
    ui.say(Role::Label, &spoken, area);
    area.bottom()
}
