//! Tab Limit.

use accesskit::Role;

use super::super::canvas::{Align, Ink, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, SMALL_STRONG, STRONG, TITLE};
use super::super::ui::{Button, Node, Press, Ui, id};
use super::limit_math::{elapsed, highest, is_requested, runs_out_at, window_name};
use super::model::{Command, Dialog, State, View};
use super::parts::{
    BRANDS, Cat, account_name, email, empty_state, level, list_skeleton, live_dot, meter, notice, tool_name,
};
use crate::accounts::Origin;
use crate::accounts::view::AccountView;
use crate::db::accounts::Limit;
use crate::db::settings::Settings;
use crate::notify::is_current;

const VISIBLE: usize = 3;

/// Alat berlangganan yang sedang bekerja, tetapi akunnya belum disambungkan.
fn unlinked(state: &State, accounts: &[AccountView], now: i64) -> Vec<String> {
    let live = state.live_now(now).into_iter().map(|one| one.tool);
    live.filter(|tool| ["claude", "codex", "copilot"].contains(&tool.as_str()))
        .filter(|tool| {
            !accounts.iter().any(|one| one.tool == *tool && one.active && one.allowed == Some(true))
        })
        .collect()
}

pub fn draw(ui: &mut Ui, state: &mut State, area: Rect) -> f32 {
    let words = ui.words;
    let mut y = area.y;
    if let Some(error) = state.accounts_error.clone() {
        let text = words.fill("app.failed", &[("error", &error)]);
        let (bottom, retry) = notice(ui, area.x, y, area.w, &text, Some(words.t("app.retry")));
        if retry {
            state.send(Command::LoadAccounts);
        }
        y = bottom + 24.0;
    }
    let Some(accounts) = state.accounts.clone() else {
        return if state.accounts_error.is_some() { y } else { list_skeleton(ui, area, 6, true) };
    };
    let now = ui.now;
    for tool in unlinked(state, &accounts, now) {
        let text = words.fill("limits.unlinked", &[("tool", tool_name(&tool))]);
        let (bottom, clicked) = notice(ui, area.x, y, area.w, &text, Some(words.t("connections.connect")));
        if clicked {
            // Akun yang sudah ditemukan cukup disetujui. Selain itu, pengguna masuk dulu.
            match accounts.iter().find(|one| one.tool == tool && one.active) {
                Some(one) if matches!(one.status.as_str(), "pending" | "declined") => {
                    state.send(Command::Decide { allowed: vec![one.id.clone()], declined: Vec::new() });
                }
                _ => {
                    state.open(Some(Dialog::Connect));
                    state.brand = BRANDS.iter().find(|brand| brand.logo() == tool);
                }
            }
        }
        y = bottom + 16.0;
    }
    let top_use = |account: &AccountView| highest(account, now).map_or(-1.0, |limit| limit.used);
    let mut known: Vec<&AccountView> = accounts
        .iter()
        .filter(|one| one.allowed == Some(true) && one.limits.iter().any(|limit| is_current(limit, now)))
        .collect();
    known.sort_by(|a, b| top_use(b).total_cmp(&top_use(a)));
    let checkable = accounts.iter().any(|account| account.checkable);
    if known.is_empty() {
        let mut actions = Vec::new();
        if checkable {
            actions.push(Button::new(words.t("limits.checkAll")));
        }
        actions.push(Button::new(words.t("limits.openConnections")).solid());
        let (title, hint) = (words.t("limits.empty"), words.t("limits.emptyHint"));
        let place = Rect::new(area.x, y, area.w, 0.0);
        let (bottom, clicked) = empty_state(ui, place, Cat::Calm, title, hint, &actions, false);
        match clicked {
            Some(0) if checkable => state.send(Command::Check(None)),
            Some(_) => state.show_view(View::Connections),
            None => {}
        }
        return bottom;
    }

    let live: Vec<String> = state.live_now(now).into_iter().map(|one| one.tool).collect();
    let is_live = |account: &AccountView| live.iter().any(|tool| tool == account.tool);
    let hidden = accounts
        .iter()
        .filter(|one| one.allowed == Some(true) && one.origin != Origin::Key)
        .filter(|one| !known.iter().any(|other| other.id == one.id))
        .count();
    let queued = accounts.iter().filter(|account| is_requested(account)).count();
    // Kalimat utama tetap tentang akun yang paling mendesak, bukan yang paling baru dipakai.
    let top = known.iter().copied().find(|account| account.active).unwrap_or(known[0]);
    y = headline(ui, state, top, checkable, queued, hidden, Rect::new(area.x, y, area.w, 0.0));

    let time = ui.scene(id("halaman limit"), ());
    // Akun yang alatnya sedang bekerja didahulukan.
    let mut in_use: Vec<_> = known.iter().copied().filter(|account| account.active).collect();
    in_use.sort_by_key(|account| !is_live(account));
    if !in_use.is_empty() {
        ui.heading(words.t("limits.inUse"), area.x, y, area.w);
        y += 34.0;
        let columns = (((area.w + 12.0) / 392.0) as usize).max(1);
        let wide = (area.w + 12.0) / columns as f32 - 12.0;
        for (row, group) in in_use.chunks(columns).enumerate() {
            let key = id(("tinggi kartu", row));
            let height = ui.remembered(key, 220.0);
            let mut tallest: f32 = 0.0;
            for (column, account) in group.iter().enumerate() {
                let card = Rect::new(area.x + column as f32 * (wide + 12.0), y, wide, height);
                let bottom = ui.rise(time, row * columns + column, |ui| {
                    self::card(ui, state, account, is_live(account), card)
                });
                tallest = tallest.max(bottom - y);
            }
            ui.remember(key, tallest);
            y += tallest + 12.0;
        }
        y += 24.0;
    }
    let others: Vec<_> = known.iter().copied().filter(|account| !account.active).collect();
    rest(ui, state, &others, area.x, y, area.w)
}

fn headline(
    ui: &mut Ui,
    state: &mut State,
    top: &AccountView,
    checkable: bool,
    queued: usize,
    hidden: usize,
    area: Rect,
) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let text = match highest(top, ui.now) {
        None => words.t("limits.none").to_owned(),
        Some(limit) if limit.used < settings.warn_percent => {
            let key = if top.active { "limits.calm" } else { "limits.calmAll" };
            words.fill(key, &[("percent", &words.whole_percent(settings.warn_percent / 100.0))])
        }
        Some(limit) => {
            let (window, percent) =
                (window_name(words, limit).to_lowercase(), words.whole_percent(limit.used / 100.0));
            words.fill(
                "limits.highest",
                &[("tool", tool_name(top.tool)), ("window", &window), ("percent", &percent)],
            )
        }
    };
    let button = Button::new(words.t("limits.checkAll")).disabled(!checkable);
    let wide = ui.button_width(&button);
    let room = (area.w - wide - 24.0).min(672.0);
    let height = ui.canvas.paragraph_height(&text, TITLE, room);
    ui.paragraph(&text, area.x, area.y, room, TITLE, ui.theme.ink);
    if let Some(node) = ui.nodes.last_mut() {
        node.role = Role::Heading;
    }
    let mut y = area.y + height + 6.0;
    let note = if queued > 0 {
        words.fill("limits.queued", &[("count", &queued.to_string())])
    } else if hidden > 0 {
        words.fill("limits.hidden", &[("count", &hidden.to_string())])
    } else {
        String::new()
    };
    if !note.is_empty() {
        let line = Rect::new(area.x, y, room, 21.0);
        ui.left(&note, line, BODY, ui.theme.muted);
        ui.status("antrean cek", &note, line);
        y += 21.0;
    }
    if ui.button("cek semua", area.right() - wide, (y - 32.0).max(area.y), wide, &button) {
        state.send(Command::Check(None));
    }
    y + 36.0
}

/// Kartu akun yang sedang dipakai. Tingginya mengikuti kartu tertinggi di barisnya.
fn card(ui: &mut Ui, state: &mut State, account: &AccountView, live: bool, area: Rect) -> f32 {
    let hovered = ui.over(area);
    let glow = ui.ease(id(("kartu", &account.id)), if hovered { 1.0 } else { 0.0 }, 14.0);
    if glow > 0.01 {
        ui.shadow(area, 12.0, 18.0, 0.18 * glow);
    }
    ui.fill(area, 12.0, ui.theme.bg);
    ui.stroke(area, 12.0, super::super::theme::mix(ui.theme.edge, glow, ui.theme.line));
    let (x, w) = (area.x + 20.0, area.w - 40.0);
    let mut y = area.y + 20.0;
    if live {
        live_dot(ui, x + 4.0, y + 9.0);
        let text = ui.words.t("live.now");
        let line = Rect::new(x + 16.0, y, w, 18.0);
        ui.left(text, line, SMALL_STRONG, ui.theme.good);
        ui.say(Role::Label, text, line);
        y += 30.0;
    }
    account_limits(ui, state, account, x, y, w) + 20.0
}

fn account_limits(ui: &mut Ui, state: &mut State, account: &AccountView, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    account_name(ui, account, &settings, x, y, w);
    let mut y = y + 59.0;
    let key = format!("limit/{}", account.id);
    let open = state.opened.contains(&key);
    let shown = if open { account.limits.len() } else { account.limits.len().min(VISIBLE) };
    for limit in &account.limits[..shown] {
        let points = account.history.get(&limit.window).map_or(&[][..], Vec::as_slice);
        y = limit_meter(ui, &settings, account, limit, points, x, y, w) + 20.0;
    }
    let Some(latest) = account.limits.iter().max_by_key(|limit| limit.observed_at) else { return y };
    let origin = match latest.origin.as_str() {
        "log" => words.t("limits.fromLog"),
        "cache" => words.t("limits.fromCache"),
        _ => "",
    };
    let seen = words.fill("limits.observed", &[("time", &words.relative(latest.observed_at, ui.now))]);
    let text = format!("{seen} {origin}");
    let line = Rect::new(x, y, w, 18.0);
    ui.left(text.trim(), line, SMALL, ui.theme.muted);
    ui.say(Role::Label, text.trim(), line);
    if account.limits.len() > VISIBLE {
        let all = words.fill("breakdown.all", &[("count", &account.limits.len().to_string())]);
        let mut button =
            Button::new(if open { words.t("breakdown.less") } else { &all }).quiet().expanded(open);
        button.font = SMALL_STRONG;
        let wide = ui.button_width(&button);
        if ui.button(("semua limit", &account.id), x + w - wide + 8.0, y - 7.0, wide, &button) {
            state.toggle_row(&key);
        }
    }
    y + 18.0
}

#[allow(clippy::too_many_arguments)]
fn limit_meter(
    ui: &mut Ui,
    settings: &Settings,
    account: &AccountView,
    limit: &Limit,
    points: &[(i64, f64)],
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let words = ui.words;
    let now = ui.now;
    let current = is_current(limit, now);
    let passed = if current { elapsed(limit, now) } else { None };
    let ending = if current { runs_out_at(limit, now, points) } else { None };
    let color = level(limit.used, settings, ui.theme);
    let name = window_name(words, limit);
    let percent = words.whole_percent(limit.used / 100.0);
    let used = if current { words.fill("limits.used", &[("percent", &percent)]) } else { "–".into() };
    let line = Rect::new(x, y, w, 21.0);
    let room = w - ui.width(&used, STRONG) - 12.0;
    ui.left(&name, Rect { w: room, ..line }, STRONG, ui.theme.ink);
    ui.right(&used, line, STRONG, ui.theme.ink);
    let bar = Rect::new(x, y + 29.0, w, 8.0);
    let spoken = if current { used.as_str() } else { words.t("limits.stale") };
    let shown = if current { limit.used } else { 0.0 };
    meter(ui, (&account.id, &limit.window), bar, shown, color, &name, spoken);
    if let Some(passed) = passed.filter(|_| limit.used > 0.0) {
        let at = x + w * passed as f32;
        ui.fill(Rect::new(at - 1.0, bar.y - 4.0, 2.0, 16.0), 1.0, ui.theme.ink);
        let area = Rect::new(at - 6.0, bar.y - 6.0, 12.0, 20.0);
        let press = Press { hovered: ui.over(area), ..Default::default() };
        let text = words.fill("limits.elapsed", &[("percent", &words.whole_percent(passed))]);
        ui.tip(id(("waktu berjalan", &account.id, &limit.window)), press, &text, area);
    }
    let mut y = y + 45.0;
    if current && limit.minutes > 0 && points.len() > 1 && limit.resets_at.is_some() {
        y = trend(ui, limit, points, color, ending, x, y, w);
    }
    let note = if !current {
        words.t("limits.stale").to_owned()
    } else if limit.resets_at.is_none() {
        if limit.used > 0.0 { String::new() } else { words.t("limits.notStarted").to_owned() }
    } else if limit.used >= 100.0 {
        words.t("limits.full").to_owned()
    } else if let Some(time) = ending {
        words.fill("limits.runsOut", &[("time", &words.date_time(time))])
    } else if passed.is_some() && limit.used > 0.0 {
        words.t("limits.enough").to_owned()
    } else {
        String::new()
    };
    let urgent = ending.is_some() || current && limit.used >= 100.0;
    let (font, ink) = if urgent { (SMALL_STRONG, ui.theme.bad) } else { (SMALL, ui.theme.muted) };
    let resets = limit.resets_at.filter(|_| current);
    let resets = resets.map(|time| words.fill("limits.resets", &[("time", &words.date_time(time))]));
    let resets = resets.unwrap_or_default();
    let widths = (ui.width(&note, font), ui.width(&resets, SMALL));
    // Dua kalimat yang tidak muat sebaris ditulis di baris terpisah, bukan dipotong.
    let stacked = !note.is_empty() && !resets.is_empty() && widths.0 + widths.1 + 16.0 > w;
    ui.left(&note, Rect::new(x, y, w, 18.0), font, ink);
    let second = Rect::new(x, if stacked { y + 18.0 } else { y }, w, 18.0);
    ui.text(&resets, second, SMALL, ui.theme.muted, if stacked { Align::Left } else { Align::Right });
    let both = [note, resets].into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(". ");
    if !both.is_empty() {
        ui.say(Role::Label, &both, Rect::new(x, y, w, 18.0));
    }
    second.bottom()
}

/// Pemakaian sepanjang satu periode. Garis putus-putus adalah laju yang pas habis saat reset, dan garis tipis
/// adalah perkiraan bila laju terakhir berlanjut.
#[allow(clippy::too_many_arguments)]
fn trend(
    ui: &mut Ui,
    limit: &Limit,
    points: &[(i64, f64)],
    color: u32,
    ending: Option<i64>,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    const HEIGHT: f32 = 48.0;
    let Some(end) = limit.resets_at else { return y };
    let start = end - limit.minutes * 60_000;
    let now = ui.now;
    let at_x = |time: i64| x + ((time - start) as f64 / (end - start) as f64) as f32 * w;
    let at_y = |used: f64| y + HEIGHT - 2.0 - (used.min(100.0) / 100.0) as f32 * (HEIGHT - 4.0);
    let known: Vec<_> = points.iter().filter(|(time, _)| (start..=now).contains(time)).collect();
    let Some(first) = known.first() else { return y };
    let area = Rect::new(x, y, w, HEIGHT);
    if ui.is_visible(area) {
        ui.rule(x, y + HEIGHT - 1.0, w);
        let mut from = 0.0;
        while from < 1.0 {
            let to = (from + 4.0 / w).min(1.0);
            let rise = |share: f32| (x + share * w, at_y(f64::from(share) * 100.0));
            ui.line(&[rise(from), rise(to)], 1.0, ui.theme.edge);
            from += 8.0 / w;
        }
        // Limit hanya dicatat saat berubah, jadi nilainya tetap sampai titik berikutnya.
        let mut line = vec![(at_x(first.0), at_y(first.1))];
        for (time, used) in &known {
            let before = line[line.len() - 1].1;
            line.extend([(at_x(*time), before), (at_x(*time), at_y(*used))]);
        }
        line.push((at_x(now), line[line.len() - 1].1));
        ui.line(&line, 2.0, color);
        let tip = (at_x(now).min(x + w - 4.0), at_y(limit.used));
        if let Some(time) = ending {
            ui.line(&[(at_x(now), tip.1), (at_x(time), at_y(100.0))], 1.0, color);
        }
        ui.fill(Rect::new(tip.0 - 5.0, tip.1 - 5.0, 10.0, 10.0), 5.0, ui.theme.bg);
        let shift = ui.shift;
        ui.canvas.fill(Rect::new(tip.0 - 3.0, tip.1 - 3.0 + shift, 6.0, 6.0), 3.0, Ink(color, ui.alpha));
    }
    let text = ui.words.fill("limits.trend", &[("count", &known.len().to_string())]);
    ui.node(id(("tren", x as i32, y as i32)), area, Node::new(Role::Image, text));
    y + HEIGHT + 8.0
}

/// Akun yang belum terpakai sama sekali diringkas menjadi satu baris, karena isinya selalu 0%.
fn rest(ui: &mut Ui, state: &mut State, accounts: &[&AccountView], x: f32, y: f32, w: f32) -> f32 {
    if accounts.is_empty() {
        return y;
    }
    let words = ui.words;
    let now = ui.now;
    ui.heading(words.t("limits.others"), x, y, w);
    let mut y = y + 34.0;
    ui.rule(x, y, w);
    let open = state.show_all.contains("akun lain");
    let used = |account: &AccountView| highest(account, now).is_some_and(|limit| limit.used > 0.0);
    for account in accounts.iter().filter(|account| open || used(account)) {
        y = strip(ui, state, account, x, y, w);
    }
    let unused = accounts.iter().filter(|account| !used(account)).count();
    if unused > 0 {
        let text = words.fill("limits.unused", &[("count", &unused.to_string())]);
        let button = Button::new(if open { words.t("breakdown.less") } else { &text }).quiet().expanded(open);
        if ui.button("akun tak terpakai", x, y + 8.0, 0.0, &button) {
            state.toggle_all("akun lain");
        }
        y += 40.0;
    }
    y
}

/// Akun cadangan dalam satu baris. Semua limitnya terlihat setelah dibuka.
fn strip(ui: &mut Ui, state: &mut State, account: &AccountView, x: f32, y: f32, w: f32) -> f32 {
    let Some(limit) = highest(account, ui.now) else { return y };
    let words = ui.words;
    let settings = state.settings();
    let room = w - 176.0 - 76.0 - 72.0;
    let (first, second) = (room * 1.1 / 2.1, room / 2.1);
    account_name(ui, account, &settings, x, y + 10.0, first);
    let left = x + first + 24.0;
    let name = window_name(words, limit);
    let percent = words.whole_percent(limit.used / 100.0);
    let line = Rect::new(left, y + 16.0, second, 18.0);
    ui.left(&name, Rect { w: second - 48.0, ..line }, SMALL, ui.theme.muted);
    ui.right(&percent, line, SMALL_STRONG, ui.theme.ink);
    let color = level(limit.used, &settings, ui.theme);
    let bar = Rect::new(left, y + 38.0, second, 6.0);
    meter(ui, ("ringkas", &account.id), bar, limit.used, color, &name, &percent);
    if let Some(time) = limit.resets_at {
        let text = words.fill("limits.resets", &[("time", &words.relative(time, ui.now))]);
        let place = Rect::new(left + second + 24.0, y, 176.0, 60.0);
        ui.right(&text, place, SMALL, ui.theme.muted);
        ui.say(Role::Label, &text, place);
    }
    let shown = email(account, &settings);
    if account.switchable {
        let tool = tool_name(account.tool);
        let label = words.fill("switch.for", &[("account", &shown), ("tool", tool)]);
        let tip = words.fill("switch.use", &[("tool", tool)]);
        if ui.icon_button(("pakai", &account.id), x + w - 76.0, y + 14.0, Icon::ArrowRightLeft, &label, &tip)
        {
            state.open(Some(Dialog::Switch(account.id.clone())));
        }
    }
    let key = format!("akun/{}", account.id);
    let open = state.opened.contains(&key);
    if ui.expand(("buka akun", &account.id), x + w - 32.0, y + 14.0, open, &shown) {
        state.toggle_row(&key);
    }
    let mut bottom = y + 60.0;
    if open {
        let known = id(("tinggi akun", &account.id));
        let height = ui.remembered(known, 200.0);
        ui.fill(Rect::new(x, bottom, w, height), 12.0, ui.theme.sunken);
        let end = account_limits(ui, state, account, x + 20.0, bottom + 20.0, (w - 40.0).min(560.0)) + 20.0;
        ui.remember(known, end - bottom);
        bottom = end + 12.0;
    }
    ui.rule(x, bottom, w);
    bottom + 1.0
}
