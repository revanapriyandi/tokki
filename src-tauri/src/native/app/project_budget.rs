//! Anggaran bulanan untuk proyek tertentu, disunting langsung di tab Biaya.

use accesskit::Role;

use super::super::canvas::Rect;
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, STRONG};
use super::super::ui::{Choice, FieldOptions, Ui};
use super::super::words::folder_name;
use super::model::{State, parse_number};
use super::parts::meter;
use super::usage::{budget_color, month_share};

const ROW: f32 = 76.0;

pub struct ProjectBudget {
    pub path: String,
    pub budget: f64,
    pub spent: f64,
    pub forecast: f64,
}

/// Yang paling dekat ke batasnya di urutan pertama.
pub fn all(state: &State, now: i64) -> Vec<ProjectBudget> {
    let share = month_share(now).max(1.0 / 31.0);
    let spent =
        |path: &str| state.project_costs.iter().find(|(name, _)| name == path).map_or(0.0, |one| one.1);
    let mut found: Vec<_> = state
        .settings()
        .project_budgets
        .iter()
        .map(|(path, budget)| {
            let spent = spent(path);
            ProjectBudget { path: path.clone(), budget: *budget, spent, forecast: spent / share }
        })
        .collect();
    found.sort_by(|a, b| (b.spent / b.budget).total_cmp(&(a.spent / a.budget)));
    found
}

pub fn draw(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    ui.heading(words.t("projectBudget.title"), x, y + 5.0, w - 240.0);
    let budgets = all(state, ui.now);
    let free: Vec<(String, f64)> = state
        .project_costs
        .iter()
        .filter(|(path, _)| budgets.iter().all(|one| one.path != *path))
        .cloned()
        .collect();
    let mut choices = vec![Choice::new(words.t("projectBudget.add"))];
    choices.extend(
        free.iter()
            .map(|(path, spent)| Choice { label: folder_name(path).to_owned(), hint: words.money(*spent) }),
    );
    let wide = ui.picker_width(&choices, 0, false);
    let area = Rect::new(x + w - wide, y, wide, 32.0);
    let picked = ui.picker("tambah anggaran proyek", words.t("projectBudget.add"), area, &choices, 0, false);
    if let Some((path, spent)) = picked.and_then(|index| free.get(index.wrapping_sub(1)).cloned()) {
        // Angka awalnya sedikit di atas perkiraan bulan ini, lalu disesuaikan pengguna.
        let forecast = spent / month_share(ui.now).max(1.0 / 31.0);
        let budget = (forecast * 1.2 / 10.0).ceil().max(1.0) * 10.0;
        state.change(|settings| {
            settings.project_budgets.insert(path, budget);
        });
    }
    let mut y = y + 44.0;
    if budgets.is_empty() {
        return y + ui.paragraph(words.t("projectBudget.empty"), x, y, w, BODY, ui.theme.muted) + 40.0;
    }
    for one in budgets {
        ui.rule(x, y, w);
        row(ui, state, &one, Rect::new(x, y, w, ROW));
        y += ROW;
    }
    ui.rule(x, y, w);
    y + 40.0
}

fn row(ui: &mut Ui, state: &mut State, one: &ProjectBudget, area: Rect) {
    let words = ui.words;
    let name = folder_name(&one.path);
    let right = area.right() - 164.0;
    let line = Rect::new(area.x, area.y + 8.0, right - area.x - 24.0, 21.0);
    ui.left(name, line, STRONG, ui.theme.ink);
    let money = [("spent", &*words.money(one.spent)), ("budget", &*words.money(one.budget))];
    let text = words.fill("budget.spent", &money);
    ui.right(&text, line, BODY, ui.theme.ink);
    let color = budget_color(ui.theme, one.spent, one.forecast, one.budget);
    let bar = Rect::new(line.x, area.y + 35.0, line.w, 6.0);
    meter(ui, ("anggaran proyek", &one.path), bar, one.spent / one.budget * 100.0, color, name, &text);
    let key = if one.forecast > one.budget { "budget.over" } else { "budget.under" };
    let note = words.fill(key, &[("forecast", &words.money(one.forecast))]);
    let place = Rect::new(line.x, area.y + 48.0, line.w, 18.0);
    ui.left(&note, place, SMALL, ui.theme.muted);
    ui.say(Role::Label, &note, place);

    let label = words.fill("projectBudget.for", &[("project", name)]);
    let draft = state.project_budget.as_ref().filter(|(path, _)| *path == one.path);
    let mut value = draft.map_or_else(|| one.budget.to_string(), |(_, text)| text.clone());
    let options = FieldOptions { numeric: true, align_right: true, most: 12, ..Default::default() };
    let place = Rect::new(right, area.y + 22.0, 112.0, 32.0);
    let edited = ui.field(("isi anggaran proyek", &one.path), &label, place, &mut value, &options);
    if edited.changed {
        state.project_budget = Some((one.path.clone(), value));
    }
    if edited.left || edited.submitted {
        keep(state);
    }
    let label = words.fill("projectBudget.remove", &[("project", name)]);
    let key = ("hapus anggaran proyek", &one.path);
    if ui.icon_button(key, area.right() - 36.0, area.y + 22.0, Icon::X, &label, &label) {
        state.project_budget = None;
        state.change(|settings| {
            settings.project_budgets.remove(&one.path);
        });
    }
}

/// Angka yang tidak sah dibuang, dan batas lamanya tetap berlaku.
fn keep(state: &mut State) {
    let Some((path, text)) = state.project_budget.take() else { return };
    let value = parse_number(&text).filter(|value| *value > 0.0);
    if let Some(value) = value.filter(|value| state.settings().project_budgets.get(&path) != Some(value)) {
        state.change(|settings| {
            settings.project_budgets.insert(path, value);
        });
    }
}
