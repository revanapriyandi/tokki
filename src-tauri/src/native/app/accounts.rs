//! Tab Koneksi: akun, alat AI yang terpasang, dan server lokal.

use accesskit::Role;

use super::super::canvas::Rect;
use super::super::icons::Icon;
use super::super::theme::{BODY, HEAD, SMALL, STRONG, TITLE};
use super::super::ui::{Button, Choice, Ui, id};
use super::super::words::matches;
use super::limit_math::{is_requested, window_name};
use super::model::{Command, Dialog, State};
use super::parts::{
    Cat, account_name, email, empty_state, facts, list_skeleton, notice, show_all, shown_count, tool_name,
};
use crate::accounts::Origin;
use crate::accounts::view::AccountView;
use crate::commands::Connections;
use crate::notify::is_current;
use crate::tools::server_key;

const VISIBLE: usize = 6;
/// Cek yang tidak terjawab dalam waktu ini dianggap selesai agar tombol tidak macet.
const CHECK_TIMEOUT: i64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Group {
    Ready,
    Attention,
    Idle,
}

/// Setiap status punya ikon dan teks sendiri, jadi tidak bergantung pada warna. Urutannya dipakai di daftar akun.
const STATUS: [(&str, Icon, Group); 11] = [
    ("connected", Icon::CircleCheck, Group::Ready),
    ("rateLimited", Icon::Hourglass, Group::Attention),
    ("rejected", Icon::Ban, Group::Attention),
    ("unreachable", Icon::CloudOff, Group::Attention),
    ("unreadable", Icon::CloudOff, Group::Attention),
    ("expired", Icon::KeyRound, Group::Attention),
    ("unchecked", Icon::CircleDashed, Group::Idle),
    ("pending", Icon::UserPlus, Group::Attention),
    ("declined", Icon::Unplug, Group::Idle),
    ("signedOut", Icon::CircleOff, Group::Idle),
    ("disabled", Icon::CircleOff, Group::Idle),
];

fn rank(account: &AccountView) -> usize {
    STATUS.iter().position(|(name, _, _)| *name == account.status).unwrap_or(STATUS.len() - 1)
}

fn group(account: &AccountView) -> Group {
    STATUS[rank(account)].2
}

/// Yang perlu tindakan tidak boleh tersembunyi di bagian yang terpotong.
fn urgency(account: &AccountView) -> usize {
    match group(account) {
        Group::Attention => 0,
        Group::Ready => 1,
        Group::Idle => 2,
    }
}

pub fn draw(ui: &mut Ui, state: &mut State, area: Rect) -> f32 {
    let words = ui.words;
    let (x, w) = (area.x, area.w);
    let mut y = area.y;
    if let Some(error) = state.accounts_error.clone() {
        let text = words.fill("app.failed", &[("error", &error)]);
        let (bottom, retry) = notice(ui, x, y, w, &text, Some(words.t("app.retry")));
        if retry {
            state.send(Command::LoadAccounts);
        }
        y = bottom + 24.0;
    }
    let Some(accounts) = state.accounts.clone() else {
        return if state.accounts_error.is_some() { y } else { list_skeleton(ui, area, 6, true) };
    };
    y = account_list(ui, state, &accounts, x, y, w) + 48.0;
    let Some(connections) = state.connections.clone() else {
        return list_skeleton(ui, Rect::new(x, y, w, 0.0), 3, false);
    };
    y = tools(ui, state, &connections, x, y, w) + 48.0;
    servers(ui, state, &connections, x, y, w)
}

fn account_list(ui: &mut Ui, state: &mut State, accounts: &[AccountView], x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let title = words.t("connections.accounts");
    let line = Rect::new(x, y, w, 36.0);
    ui.left(title, line, TITLE, ui.theme.ink);
    ui.say(Role::Heading, title, line);
    let add = Button::new(words.t("connections.add")).solid().icon(Icon::Plus);
    let wide = ui.button_width(&add);
    let hint = words.t("connections.accountsHint");
    let height = ui.paragraph(hint, x, y + 40.0, w - wide - 24.0, BODY, ui.theme.muted);
    if ui.button("hubungkan akun", x + w - wide, y + 26.0, wide, &add) {
        state.open(Some(Dialog::Connect));
    }
    let mut y = y + 56.0 + height;
    filters(ui, state, accounts, x, y, w);
    y += 48.0;

    let waiting = accounts.iter().filter(|account| account.status == "pending").count();
    if waiting > 0 {
        let text = words.fill("review.waiting", &[("count", &waiting.to_string())]);
        let (bottom, clicked) = notice(ui, x, y, w, &text, Some(words.t("review.open")));
        if clicked {
            state.open(Some(Dialog::Review));
        }
        y = bottom + 12.0;
    }
    let settings = state.settings();
    let metered = state.connections.as_ref().is_some_and(|connections| connections.metered);
    let paused = if !settings.auto_check {
        Some("connections.off")
    } else if settings.pause_on_metered && metered {
        Some("connections.metered")
    } else {
        None
    };
    if let Some(key) = paused {
        y = notice(ui, x, y, w, words.t(key), None).0 + 12.0;
    }

    let wanted = [None, Some(Group::Ready), Some(Group::Attention), Some(Group::Idle)][state.account_group];
    let mut found: Vec<&AccountView> = accounts
        .iter()
        .filter(|one| wanted.is_none_or(|wanted| group(one) == wanted))
        .filter(|one| state.account_tool.as_ref().is_none_or(|tool| one.tool == tool))
        .filter(|one| {
            matches(&state.account_query, &[&one.email, one.plan.as_deref().unwrap_or(""), one.source])
        })
        .collect();
    found.sort_by_key(|one| (!one.active, urgency(one), rank(one), one.tool));
    ui.rule(x, y, w);
    y += 1.0;
    let time = ui.scene(id("daftar akun"), (state.account_group, &state.account_tool));
    let shown = shown_count(state, "akun", found.len(), VISIBLE);
    for (index, account) in found.iter().take(shown).enumerate() {
        y = ui.rise(time, index, |ui| row(ui, state, account, paused.is_some(), x, y, w));
    }
    y = show_all(ui, state, "akun", found.len(), VISIBLE, x, y);
    if state.removed_accounts > 0 {
        let text = words.fill("connections.restore", &[("count", &state.removed_accounts.to_string())]);
        if ui.button("kembalikan akun", x, y + 8.0, 0.0, &Button::new(&text).quiet()) {
            state.send(Command::RestoreAccounts);
        }
        y += 40.0;
    }
    let place = Rect::new(x, y, w, 0.0);
    if accounts.is_empty() {
        let actions = [Button::new(words.t("connections.add")).solid()];
        let (title, hint) = (words.t("connections.empty"), words.t("connections.noAccounts"));
        let (bottom, clicked) = empty_state(ui, place, Cat::Calm, title, hint, &actions, false);
        if clicked.is_some() {
            state.open(Some(Dialog::Connect));
        }
        return bottom;
    }
    if found.is_empty() {
        let actions = [Button::new(words.t("usage.clearFilters"))];
        let title = words.t("connections.noneMatch");
        let (bottom, clicked) = empty_state(ui, place, Cat::Curious, title, "", &actions, true);
        if clicked.is_some() {
            (state.account_group, state.account_tool) = (0, None);
            state.account_query.clear();
        }
        return bottom;
    }
    y
}

fn filters(ui: &mut Ui, state: &mut State, accounts: &[AccountView], x: f32, y: f32, w: f32) {
    let words = ui.words;
    let count = |wanted: Group| accounts.iter().filter(|one| group(one) == wanted).count();
    let options = [
        ("connections.all", accounts.len()),
        ("connections.ready", count(Group::Ready)),
        ("connections.attention", count(Group::Attention)),
        ("connections.idle", count(Group::Idle)),
    ]
    .map(|(key, count)| format!("{} {count}", words.t(key)));
    let label = words.t("connections.filter");
    if let Some(index) = ui.segmented("saringan status", label, x, y, &options, Some(state.account_group)) {
        state.account_group = index;
    }
    let left = x + w - 208.0;
    ui.search("cari akun", words.t("filter.searchAccount"), left, y, 208.0, &mut state.account_query);
    let mut tools: Vec<&str> = Vec::new();
    for account in accounts {
        if !tools.contains(&account.tool) {
            tools.push(account.tool);
        }
    }
    let mut choices = vec![Choice::new(words.t("filter.allTools"))];
    choices.extend(tools.iter().map(|tool| Choice::new(tool_name(tool))));
    let now = state.account_tool.as_ref().and_then(|tool| tools.iter().position(|one| one == tool));
    let now = now.map_or(0, |index| index + 1);
    let wide = ui.picker_width(&choices, now, false);
    let area = Rect::new(left - wide - 8.0, y, wide, 32.0);
    if let Some(index) = ui.picker("saringan alat akun", words.t("filter.tool"), area, &choices, now, false) {
        state.account_tool = index.checked_sub(1).map(|index| tools[index].to_owned());
    }
}

/// Kunci API dan login lewat Tokki punya langkah perbaikan yang berbeda dari login bawaan.
fn hint_key(account: &AccountView) -> String {
    let status = account.status.as_str();
    match (account.origin, status) {
        _ if account.tool == "antigravity" && status == "connected" => "statusHint.connectedSaved".into(),
        (_, "signedOut") if account.source == "Claude Desktop" => "statusHint.signedOutDesktop".into(),
        (Origin::Key, "connected" | "rejected") => format!("statusHint.{status}Key"),
        (Origin::Login, "connected") if account.tool == "claude" => "statusHint.connectedRenewed".into(),
        (Origin::Login, "expired" | "rejected") => "statusHint.expiredLogin".into(),
        (Origin::Github, "connected") => "statusHint.connectedGithub".into(),
        (Origin::Github, "rejected" | "signedOut") => "statusHint.rejectedGithub".into(),
        _ => format!("statusHint.{status}"),
    }
}

fn row(ui: &mut Ui, state: &mut State, account: &AccountView, paused: bool, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let now = ui.now;
    let name = email(account, &settings);
    let room = w - 364.0 - 48.0;
    let (first, second) = (room / 2.6, room * 1.6 / 2.6);

    let left = x + first + 24.0 + 26.0;
    let time = match account.status.as_str() {
        "rateLimited" => account.next_at.map(|time| words.relative(time, now)),
        _ => account.expires_at.map(|time| words.date_time(time)),
    };
    let time = time.unwrap_or_default();
    let hint = words.fill(&hint_key(account), &[("source", account.source), ("time", &time)]);
    let height = ui.canvas.paragraph_height(&hint, SMALL, second - 26.0);
    let high = (24.0 + 21.0 + height).max(64.0);

    account_name(ui, account, &settings, x, y + (high - 39.0) / 2.0, first);
    let (status, icon, kind) = STATUS[rank(account)];
    let color = match (kind, status) {
        (Group::Ready, _) => ui.theme.good,
        (_, "rejected") => ui.theme.bad,
        (Group::Attention, _) => ui.theme.warn,
        (Group::Idle, _) => ui.theme.muted,
    };
    let top = y + (high - 21.0 - height) / 2.0;
    ui.icon(icon, Rect::new(left - 26.0, top + 2.0, 16.0, 16.0), 16.0, color);
    let title = words.t(&format!("status.{status}"));
    let mut extra = String::new();
    if let Some(time) = account.checked_at {
        extra +=
            &format!(" · {}", words.fill("connections.lastCheck", &[("time", &words.relative(time, now))]));
    }
    let automatic = !paused && account.auto_check && account.checkable;
    if let Some(time) = account.next_at.filter(|_| automatic || is_requested(account)) {
        let next = words.relative(time, now);
        let next = if time <= now {
            words.t("connections.soon").to_owned()
        } else {
            words.fill("connections.next", &[("time", &next)])
        };
        extra += &format!(" · {next}");
    }
    let wide = ui.width(title, STRONG);
    ui.left(title, Rect::new(left, top, second - 26.0, 21.0), STRONG, ui.theme.ink);
    ui.left(&extra, Rect::new(left + wide, top, second - 26.0 - wide, 21.0), SMALL, ui.theme.muted);
    ui.say(Role::Label, &format!("{title}{extra}"), Rect::new(left, top, second, 21.0));
    ui.paragraph(&hint, left, top + 21.0, second - 26.0, SMALL, ui.theme.muted);

    let middle = y + (high - 32.0) / 2.0;
    let mut right = x + w - 32.0;
    let key = format!("koneksi/{}", account.id);
    let open = state.opened.contains(&key);
    if ui.expand(("buka koneksi", &account.id), right, middle, open, &name) {
        state.toggle_row(&key);
    }
    right -= 36.0;
    let label = words.fill("connections.removeFor", &[("account", &name)]);
    let tip = words.t("connections.remove");
    if ui.icon_button(("hapus", &account.id), right, middle, Icon::Trash, &label, tip) {
        state.open(Some(Dialog::Remove(account.id.clone())));
    }
    // Untuk akun yang ditambahkan sendiri, memutuskan sama dengan menghapus.
    if account.allowed == Some(true) && account.origin == Origin::Detected {
        right -= 36.0;
        let label = words.fill("connections.disconnectFor", &[("account", &name)]);
        let tip = words.t("connections.disconnect");
        if ui.icon_button(("putuskan", &account.id), right, middle, Icon::Unplug, &label, tip) {
            state.open(Some(Dialog::Disconnect(account.id.clone())));
        }
    }
    // Tempat tombol Pakai selalu disediakan, supaya tombol lain sejajar di semua baris.
    let beside = right - ui.button_width(&Button::new(words.t("switch.short")).quiet()) - 4.0;
    if account.switchable {
        let tool = tool_name(account.tool);
        let label = words.fill("switch.for", &[("account", &name), ("tool", tool)]);
        let button = Button::new(words.t("switch.short")).quiet().spoken(&label);
        let wide = ui.button_width(&button);
        if ui.button(("ganti ke", &account.id), beside, middle, wide, &button) {
            state.open(Some(Dialog::Switch(account.id.clone())));
        }
    }
    right = beside - 124.0;
    main_action(ui, state, account, &name, right, middle);
    if account.allowed == Some(true) {
        let unusable =
            matches!(account.status.as_str(), "disabled" | "signedOut") || account.tool == "antigravity";
        let label = words.fill("connections.autoFor", &[("account", &name)]);
        let on = account.auto_check && !unusable;
        if ui.toggle(("otomatis", &account.id), right - 52.0, middle + 4.0, on, &label, unusable) {
            state.send(Command::SetAutoCheck(account.id.clone(), !account.auto_check));
        }
    }
    let mut bottom = y + high;
    if open {
        bottom = details(ui, account, x, bottom, w) + 12.0;
    }
    ui.rule(x, bottom, w);
    bottom + 1.0
}

/// Satu tindakan yang paling dibutuhkan akun pada keadaannya sekarang.
fn main_action(ui: &mut Ui, state: &mut State, account: &AccountView, name: &str, x: f32, y: f32) {
    let words = ui.words;
    let status = account.status.as_str();
    if account.allowed != Some(true) && matches!(status, "pending" | "declined") {
        let spoken = words.fill("connections.connectFor", &[("account", name)]);
        let button = Button::new(words.t("connections.connect")).spoken(&spoken);
        if ui.button(("sambungkan", &account.id), x, y, 112.0, &button) {
            state.send(Command::Decide { allowed: vec![account.id.clone()], declined: Vec::new() });
        }
        return;
    }
    if account.origin == Origin::Login && matches!(status, "expired" | "rejected" | "signedOut") {
        let spoken = words.fill("connections.signInFor", &[("account", name)]);
        let button = Button::new(words.t("connections.signIn")).spoken(&spoken);
        if ui.button(("masuk ulang", &account.id), x, y, 112.0, &button) {
            state.open(Some(Dialog::SignIn(account.id.clone())));
            let tool = account.tool.to_owned();
            (state.attempt.busy, state.attempt.waiting) = (true, Some(tool.clone()));
            state.send(Command::Login { tool, account: Some(account.id.clone()) });
        }
        return;
    }
    let now = ui.now;
    state.checking.retain(|(_, since)| now - since < CHECK_TIMEOUT);
    let checked = account.checked_at.unwrap_or(0);
    let busy = state.checking.iter().any(|(id, since)| *id == account.id && checked < *since);
    if busy {
        ui.wake = ui.wake.min(1.0);
    }
    let spoken = words.fill("connections.checkFor", &[("account", name)]);
    let text = words.t(if busy { "connections.checking" } else { "connections.check" });
    let button = Button::new(text).spoken(&spoken).busy(busy).disabled(!account.checkable);
    if ui.button(("cek", &account.id), x, y, 112.0, &button) {
        state.checking.push((account.id.clone(), now));
        state.send(Command::Check(Some(account.id.clone())));
    }
}

fn details(ui: &mut Ui, account: &AccountView, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let time = |time: Option<i64>| time.map_or("–".to_owned(), |time| words.date_time(time));
    let source = if account.source.is_empty() { words.t("origin.key") } else { account.source };
    let mut items = vec![
        (words.t("details.source").to_owned(), source.to_owned()),
        (words.t("details.plan").to_owned(), account.plan.clone().unwrap_or("–".into())),
        (words.t("details.expires").to_owned(), time(account.expires_at)),
        (words.t("details.checked").to_owned(), time(account.checked_at)),
    ];
    for limit in &account.limits {
        let text = if is_current(limit, ui.now) {
            let used = words.fill("limits.used", &[("percent", &words.whole_percent(limit.used / 100.0))]);
            let resets =
                limit.resets_at.map(|time| words.fill("limits.resets", &[("time", &words.date_time(time))]));
            [Some(used), resets].into_iter().flatten().collect::<Vec<_>>().join(". ")
        } else {
            words.t("limits.stale").to_owned()
        };
        items.push((window_name(words, limit), text));
    }
    let known = id(("tinggi koneksi", &account.id));
    let height = ui.remembered(known, 120.0);
    ui.fill(Rect::new(x, y, w, height), 8.0, ui.theme.sunken);
    let bottom = facts(ui, x + 16.0, y + 16.0, w - 32.0, &items) + 16.0;
    ui.remember(known, bottom - y);
    bottom
}

fn tools(ui: &mut Ui, state: &mut State, connections: &Connections, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let title = words.t("connections.tools");
    ui.heading(title, x, y, w);
    let after = x + ui.width(title, HEAD) + 6.0;
    ui.left(&connections.tools.len().to_string(), Rect::new(after, y, 40.0, 22.0), BODY, ui.theme.muted);
    let mut y = y + 34.0;
    ui.rule(x, y, w);
    let columns = (((w + 32.0) / 292.0) as usize).max(1);
    let wide = (w + 32.0) / columns as f32 - 32.0;
    let time = ui.scene(id("daftar alat"), ());
    let shown = shown_count(state, "alat", connections.tools.len(), VISIBLE);
    let listed: Vec<_> = connections.tools.iter().map(|tool| (state.is_off(tool.key), tool)).collect();
    for (row, group) in listed[..shown].chunks(columns).enumerate() {
        for (column, (is_off, tool)) in group.iter().enumerate() {
            let left = x + column as f32 * (wide + 32.0);
            ui.rise(time, row * columns + column, |ui| {
                let (key, color) = if *is_off {
                    ("connections.offTool", ui.theme.muted)
                } else if tool.installed {
                    ("connections.installed", ui.theme.good)
                } else {
                    ("connections.leftover", ui.theme.muted)
                };
                if source_button(ui, tool.key, tool.name, *is_off, left + wide - 32.0, y + 16.0) {
                    state.set_source(tool.key, *is_off);
                    if *is_off && tool.tracked {
                        state.send(Command::Rescan);
                    }
                }
                let ink = if *is_off { ui.theme.muted } else { ui.theme.ink };
                let shift =
                    if ui.logo(tool.key, Rect::new(left, y, 20.0, 63.0), 20.0, ink) { 32.0 } else { 0.0 };
                let line = Rect::new(left + shift, y + 12.0, wide - 40.0 - shift, 21.0);
                ui.left(tool.name, line, STRONG, if *is_off { ui.theme.muted } else { ui.theme.ink });
                ui.right(words.t(key), line, SMALL, color);
                let used = tool.last_used.map(|time| words.relative(time, ui.now));
                let used = used.map(|time| words.fill("connections.lastUsed", &[("time", &time)]));
                let tracked = tool.tracked.then(|| {
                    words.t(if *is_off { "connections.untracked" } else { "connections.tracked" }).to_owned()
                });
                let note = [tracked, used].into_iter().flatten().collect::<Vec<_>>().join(" · ");
                let note = if note.is_empty() { tool.location.clone() } else { note };
                let below = Rect::new(left + shift, y + 33.0, wide - 40.0 - shift, 18.0);
                ui.left(&note, below, SMALL, ui.theme.muted);
                let whole = Rect::new(left, y, wide - 40.0, 63.0);
                ui.say(Role::Label, &format!("{}: {}. {note}", tool.name, words.t(key)), whole);
                let press = super::super::ui::Press { hovered: ui.over(whole), ..Default::default() };
                ui.tip(id(("letak alat", tool.name)), press, &tool.location, whole);
                ui.rule(left, y + 63.0, wide);
            });
        }
        y += 64.0;
    }
    show_all(ui, state, "alat", connections.tools.len(), VISIBLE, x, y)
}

/// Memutuskan yang tersambung, atau menambahkan yang sudah diputuskan. Bisa dibalik, jadi tanpa konfirmasi.
fn source_button(ui: &mut Ui, key: &str, name: &str, is_off: bool, x: f32, y: f32) -> bool {
    let words = ui.words;
    let (icon, label, tip) = if is_off {
        (Icon::Plus, "connections.addTool", "connections.addAgain")
    } else {
        (Icon::Unplug, "connections.disconnectFor", "connections.disconnect")
    };
    let label = words.fill(label, &[("account", name)]);
    ui.icon_button(("sumber alat", key), x, y, icon, &label, words.t(tip))
}

fn servers(ui: &mut Ui, state: &mut State, connections: &Connections, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    ui.heading(words.t("connections.servers"), x, y, w);
    let height = ui.paragraph(words.t("connections.serversHint"), x, y + 24.0, w, BODY, ui.theme.muted);
    let (mut left, mut top) = (x, y + 36.0 + height);
    for server in &connections.servers {
        let key = server_key(server.port);
        let is_off = state.is_off(&key);
        let status = words.t(match (is_off, server.online) {
            (true, _) => "connections.offTool",
            (_, true) => "connections.online",
            _ => "connections.offline",
        });
        let note =
            format!("{status} · {}", words.fill("connections.port", &[("port", &server.port.to_string())]));
        let wide = 26.0 + ui.width(server.name, STRONG).max(ui.width(&note, SMALL)).ceil();
        if left > x && left + wide + 40.0 > x + w {
            (left, top) = (x, top + 51.0);
        }
        let (icon, color) = if server.online && !is_off {
            (Icon::CircleCheck, ui.theme.good)
        } else {
            (Icon::Circle, ui.theme.muted)
        };
        ui.icon(icon, Rect::new(left, top, 16.0, 39.0), 16.0, color);
        ui.left(server.name, Rect::new(left + 26.0, top, wide, 21.0), STRONG, ui.theme.ink);
        ui.left(&note, Rect::new(left + 26.0, top + 21.0, wide, 18.0), SMALL, ui.theme.muted);
        ui.say(Role::Label, &format!("{}: {note}", server.name), Rect::new(left, top, wide, 39.0));
        if source_button(ui, &key, server.name, is_off, left + wide + 4.0, top + 3.0) {
            state.set_source(&key, is_off);
            state.send(Command::LoadConnections);
        }
        left += wide + 60.0;
    }
    top + 39.0
}
