//! Hal yang bisa diselesaikan pengguna sekarang, paling mendesak dulu.

use super::super::super::canvas::Rect;
use super::super::super::theme::{SMALL, STRONG};
use super::super::super::ui::{Button, Ui};
use super::super::super::words::{Words, folder_name};
use super::super::limit_math::{highest, runs_out_at, window_name};
use super::super::model::{Command, Dialog, State, View};
use super::super::parts::{Cat, email, empty_state, tool_name};
use super::super::project_budget;
use super::super::usage::{month_forecast, open_prices};
use super::{PADDING, card, title};
use crate::accounts::Origin;
use crate::accounts::view::AccountView;
use crate::usage::summary::Summary;
use accesskit::Role;

const ROW: f32 = 68.0;
/// Sisanya muncul setelah yang di atas selesai.
const VISIBLE: usize = 4;

#[derive(Clone)]
enum Act {
    Show(View),
    Open(Dialog),
    Prices,
    Decide(String, bool),
}

struct Item {
    title: String,
    note: String,
    /// Tindakan utamanya terakhir.
    actions: Vec<(&'static str, Act)>,
}

fn limit(words: Words, state: &State, account: &AccountView, now: i64) -> Option<Item> {
    let limit = highest(account, now)?;
    let points = account.history.get(&limit.window).map_or(&[][..], Vec::as_slice);
    let ends = runs_out_at(limit, now, points);
    let used = words.whole_percent(limit.used / 100.0);
    let (key, note) = if limit.used >= 100.0 {
        let resets = limit.resets_at.map(|time| words.relative(time, now));
        ("overview.full", resets.map(|time| words.fill("limits.resets", &[("time", &time)])))
    } else if limit.used >= state.settings().warn_percent {
        let note = match ends {
            Some(time) => words.fill("limits.runsOut", &[("time", &words.relative(time, now))]),
            None => words.fill("limits.used", &[("percent", &used)]),
        };
        ("overview.nearly", Some(note))
    } else {
        return None;
    };
    let names = [("tool", tool_name(account.tool)), ("window", &window_name(words, limit))];
    Some(Item {
        title: words.fill(key, &names),
        note: note.unwrap_or_default(),
        actions: vec![("overview.look", Act::Show(View::Limits))],
    })
}

fn pending(words: Words, state: &State) -> Vec<Item> {
    let found = state.pending();
    if found.len() > 1 {
        let count = found.len().to_string();
        return vec![Item {
            title: words.fill("overview.pendingMany", &[("count", &count)]),
            note: String::new(),
            actions: vec![("review.open", Act::Open(Dialog::Review))],
        }];
    }
    let ask = |account: &AccountView| Item {
        title: words.fill("overview.pending", &[("tool", tool_name(account.tool))]),
        note: email(account, &state.settings()),
        actions: vec![
            ("overview.decline", Act::Decide(account.id.clone(), false)),
            ("overview.allow", Act::Decide(account.id.clone(), true)),
        ],
    };
    found.iter().map(ask).collect()
}

fn expired(words: Words, state: &State, account: &AccountView) -> Item {
    let action = if account.origin == Origin::Login {
        ("connections.signIn", Act::Open(Dialog::SignIn(account.id.clone())))
    } else {
        ("overview.look", Act::Show(View::Connections))
    };
    Item {
        title: words.fill("overview.expired", &[("tool", tool_name(account.tool))]),
        note: email(account, &state.settings()),
        actions: vec![action],
    }
}

fn find(words: Words, state: &State, summary: &Summary, now: i64) -> Vec<Item> {
    let accounts = state.accounts.clone().unwrap_or_default();
    let used: Vec<_> = accounts.iter().filter(|one| one.active && one.allowed == Some(true)).collect();
    let mut found: Vec<Item> = used.iter().filter_map(|account| limit(words, state, account, now)).collect();
    found.extend(pending(words, state));
    for session in &state.sessions {
        let percent = session.live_percent(now).filter(|used| *used >= state.settings().warn_percent);
        let Some(percent) = percent else { continue };
        let folder = folder_name(&session.project);
        let name = if folder.is_empty() { tool_name(&session.tool) } else { folder };
        found.push(Item {
            title: words.fill("overview.context", &[("name", name)]),
            note: words.fill("limits.used", &[("percent", &words.whole_percent(percent / 100.0))]),
            actions: vec![("overview.look", Act::Show(View::Context))],
        });
    }
    let needs_login = |one: &&&AccountView| matches!(one.status.as_str(), "expired" | "rejected");
    found.extend(used.iter().filter(needs_login).map(|account| expired(words, state, account)));
    if let (Some(budget), Some(spent)) = (state.settings().monthly_budget, state.month_cost) {
        let forecast = month_forecast(state, spent, now);
        if forecast > budget {
            let values = [("forecast", &*words.money(forecast)), ("budget", &*words.money(budget))];
            found.push(Item {
                title: words.t("overview.overBudget").to_owned(),
                note: words.fill("overview.budgetHint", &values),
                actions: vec![("overview.look", Act::Show(View::Cost))],
            });
        }
    }
    for one in project_budget::all(state, now).into_iter().filter(|one| one.forecast > one.budget) {
        let values = [("forecast", &*words.money(one.forecast)), ("budget", &*words.money(one.budget))];
        found.push(Item {
            title: words.fill("projectBudget.over", &[("project", folder_name(&one.path))]),
            note: words.fill("overview.budgetHint", &values),
            actions: vec![("overview.look", Act::Show(View::Cost))],
        });
    }
    if summary.totals.unpriced_tokens > 0 {
        let tokens = words.compact(summary.totals.unpriced_tokens);
        found.push(Item {
            title: words.fill("overview.unpriced", &[("tokens", &tokens)]),
            note: words.t("overview.unpricedHint").to_owned(),
            actions: vec![("usage.setPrices", Act::Prices)],
        });
    }
    found
}

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, area: Rect) {
    let words = ui.words;
    let found = find(words, state, summary, ui.now);
    card(ui, area);
    let wide = area.w - 2.0 * PADDING;
    if found.is_empty() {
        ui.heading(words.t("overview.waiting"), area.x + PADDING, area.y + 16.0, wide);
        let place = Rect::new(area.x + PADDING, area.y + 40.0, wide, 0.0);
        let (text, hint) = (words.t("overview.clear"), words.t("overview.clearHint"));
        empty_state(ui, place, Cat::Calm, text, hint, &[], true);
        return;
    }
    let count = words.fill("overview.waitingCount", &[("count", &found.len().to_string())]);
    title(ui, words.t("overview.waiting"), &count, area, wide);
    let mut chosen = None;
    for (index, item) in found.iter().take(VISIBLE).enumerate() {
        let y = area.y + 68.0 + index as f32 * ROW;
        if index > 0 {
            ui.rule(area.x + PADDING, y, wide);
        }
        if let Some(act) = row(ui, item, Rect::new(area.x + PADDING, y, wide, ROW)) {
            chosen = Some(act);
        }
    }
    match chosen {
        Some(Act::Show(view)) => state.show_view(view),
        Some(Act::Open(dialog)) => state.open(Some(dialog)),
        Some(Act::Prices) => open_prices(state),
        Some(Act::Decide(id, true)) => {
            state.send(Command::Decide { allowed: vec![id], declined: Vec::new() });
        }
        Some(Act::Decide(id, false)) => {
            state.send(Command::Decide { allowed: Vec::new(), declined: vec![id] });
        }
        None => {}
    }
}

fn row(ui: &mut Ui, item: &Item, area: Rect) -> Option<Act> {
    let words = ui.words;
    let line = Rect::new(area.x, area.y + 7.0, area.w, 21.0);
    ui.left(&item.title, line, STRONG, ui.theme.ink);
    ui.say(Role::Label, &format!("{}. {}", item.title, item.note), line);
    let mut right = area.right();
    let mut chosen = None;
    for (index, (key, act)) in item.actions.iter().enumerate().rev() {
        let spoken = format!("{}: {}", words.t(key), item.title);
        let mut button = Button::new(words.t(key)).spoken(&spoken);
        if index > 0 {
            button = button.solid();
        }
        let wide = ui.button_width(&button);
        right -= wide;
        if ui.button(("menunggu", &item.title, key), right, area.y + 30.0, wide, &button) {
            chosen = Some(act.clone());
        }
        right -= 8.0;
    }
    let note = Rect::new(area.x, area.y + 37.0, (right - area.x).max(0.0), 18.0);
    ui.left(&item.note, note, SMALL, ui.theme.muted);
    chosen
}
