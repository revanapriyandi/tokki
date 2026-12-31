//! Biaya bulan ini terhadap anggaran, beserta sisa per hari sampai akhir bulan.

use super::super::super::canvas::Rect;
use super::super::super::theme::{BODY, SMALL, STRONG, TITLE};
use super::super::super::ui::{Button, Ui};
use super::super::super::words::folder_name;
use super::super::model::{Dialog, State, Tab};
use super::super::parts::{meter, skeleton};
use super::super::project_budget;
use super::super::usage::{budget_color, days_left, month_forecast};
use super::{PADDING, card};

pub fn draw(ui: &mut Ui, state: &mut State, area: Rect) {
    let words = ui.words;
    card(ui, area);
    let (x, wide) = (area.x + PADDING, area.w - 2.0 * PADDING);
    let heading = words.t("budget.title");
    ui.heading(heading, x, area.y + 16.0, wide);
    let Some(spent) = state.month_cost else {
        skeleton(ui, &[Rect::new(x, area.y + 56.0, 160.0, 32.0), Rect::new(x, area.y + 136.0, wide, 8.0)]);
        return;
    };
    ui.left(&words.money(spent), Rect::new(x, area.y + 50.0, wide, 36.0), TITLE, ui.theme.ink);
    let mut end = area.y + 142.0;
    let action = if let Some(budget) = state.settings().monthly_budget {
        let forecast = month_forecast(state, spent, ui.now);
        let color = budget_color(ui.theme, spent, forecast, budget);
        let limit = words.money(budget);
        let text = words.fill("budget.spent", &[("spent", &words.money(spent)), ("budget", &limit)]);
        let line = Rect::new(x, area.y + 88.0, wide, 21.0);
        ui.left(&words.fill("overview.ofBudget", &[("budget", &limit)]), line, BODY, ui.theme.muted);
        ui.right(&words.whole_percent(spent / budget), line, STRONG, ui.theme.ink);
        let bar = Rect::new(x, area.y + 120.0, wide, 8.0);
        meter(ui, "anggaran ringkasan", bar, spent / budget * 100.0, color, heading, &text);
        let key = if forecast > budget { "budget.over" } else { "budget.under" };
        let note = words.fill(key, &[("forecast", &words.money(forecast))]);
        let mut y = area.y + 142.0;
        y += ui.paragraph(&note, x, y, wide, SMALL, ui.theme.muted) + 10.0;
        let left = budget - spent;
        if left > 0.0 {
            let days = days_left(ui.now);
            let daily = words.money(left / days);
            let key = if days > 1.0 { "overview.budgetLeft" } else { "overview.budgetToday" };
            let values = [("left", &*words.money(left)), ("daily", &*daily)];
            y += ui.paragraph(&words.fill(key, &values), x, y, wide, SMALL, ui.theme.ink);
        }
        end = y;
        "overview.changeBudget"
    } else {
        ui.paragraph(words.t("overview.noBudget"), x, area.y + 90.0, wide, BODY, ui.theme.muted);
        "overview.setBudget"
    };
    // Proyek yang paling dekat ke batasnya, sebanyak yang muat di atas tombolnya.
    for one in project_budget::all(state, ui.now) {
        end += 14.0;
        if end + 26.0 > area.bottom() - 60.0 {
            break;
        }
        let used = one.spent / one.budget;
        let line = Rect::new(x, end, wide, 18.0);
        let (name, percent) = (folder_name(&one.path), words.whole_percent(used));
        ui.left(name, Rect { w: wide - 60.0, ..line }, SMALL, ui.theme.ink);
        ui.right(&percent, line, SMALL, ui.theme.muted);
        let color = budget_color(ui.theme, one.spent, one.forecast, one.budget);
        let bar = Rect::new(x, end + 21.0, wide, 4.0);
        meter(ui, ("anggaran proyek ringkasan", &one.path), bar, used * 100.0, color, name, &percent);
        end += 26.0;
    }
    if ui.button("atur anggaran", x, area.bottom() - 52.0, 0.0, &Button::new(words.t(action))) {
        state.tab = Tab::Alerts;
        state.open(Some(Dialog::Settings));
    }
}
