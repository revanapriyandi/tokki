//! Semua dialog dan palet perintah.

use accesskit::Role;

use super::super::canvas::{Align, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, DIALOG, SMALL, STRONG};
use super::super::ui::{Button, FieldOptions, Node, Ui, id, keys};
use super::super::words::{folder_name, matches};
use super::bubbles;
use super::connect;
use super::header::show_usage;
use super::model::{Command, Dialog, RANGES, State, View};
use super::parts::{Cat, account_name, email, empty_state, tool_name};
use super::session;
use crate::accounts::Origin;
use crate::db::settings::Settings;

const HEADER: f32 = 57.0;

pub fn draw(ui: &mut Ui, state: &mut State) {
    let Some(dialog) = state.dialog.clone().filter(|dialog| *dialog != Dialog::Settings) else { return };
    let words = ui.words;
    let mut close = match &dialog {
        Dialog::Palette => palette(ui, state),
        Dialog::Settings => false,
        Dialog::Reset => reset(ui, state),
        Dialog::Shortcuts => sheet(ui, "pintasan", words.t("shortcuts.title"), 460.0, shortcuts),
        Dialog::Connect => sheet(ui, "hubungkan", words.t("connect.title"), 660.0, |ui, x, y, w| {
            connect::draw(ui, state, x, y, w)
        }),
        Dialog::Review => {
            sheet(ui, "tinjau", words.t("review.title"), 620.0, |ui, x, y, w| review(ui, state, x, y, w))
        }
        Dialog::SignIn(account) => {
            let tool = state.account(account).map_or("", |account| account.tool);
            let title = words.fill("connect.loginWith", &[("tool", tool_name(tool))]);
            sheet(ui, "masuk ulang", &title, 520.0, |ui, x, y, w| connect::sign_in(ui, state, x, y, w))
        }
        Dialog::Switch(account) => switch(ui, state, account),
        Dialog::Disconnect(account) => disconnect(ui, state, account),
        Dialog::Remove(account) => remove(ui, state, account),
        Dialog::Update => update(ui, state),
        Dialog::Bubbles => sheet(ui, "peta gelembung", words.t("bubbles.title"), 1040.0, |ui, x, y, w| {
            bubbles::draw(ui, state, x, y, w)
        }),
        Dialog::Session(..) => {
            let title = session::name(words, state);
            sheet(ui, "sesi", &title, 820.0, |ui, x, y, w| session::draw(ui, state, x, y, w))
        }
    };
    // Dialog tanpa akunnya lagi, misalnya setelah akunnya dihapus.
    if let Dialog::Switch(account) | Dialog::Disconnect(account) | Dialog::Remove(account) = &dialog {
        close |= state.account(account).is_none();
    }
    // Login ulang yang berhasil atau dibatalkan tidak menyisakan apa pun untuk dibaca.
    let finished = matches!(dialog, Dialog::SignIn(_)) && !state.attempt.busy && !state.attempt.failed;
    if (close || finished) && state.dialog.as_ref() == Some(&dialog) {
        state.open(None);
        ui.dirty = true;
    }
}

/// Dialog dengan judul dan isi yang bisa digulir. Tingginya mengikuti isinya.
fn sheet(
    ui: &mut Ui,
    name: &str,
    title: &str,
    width: f32,
    draw: impl FnOnce(&mut Ui, f32, f32, f32) -> f32,
) -> bool {
    let known = id(("tinggi dialog", name));
    let content = ui.remembered(known, 320.0);
    let height = (content + HEADER + 40.0).min(ui.size.1 * 0.88);
    let mut closed = false;
    let size = (width.min(ui.size.0 - 48.0), height);
    let dismissed = ui.modal(name, title, size, true, |ui, panel| {
        closed = title_row(ui, title, "", panel);
        let body = Rect::new(panel.x + 1.0, panel.y + HEADER, panel.w - 2.0, panel.h - HEADER - 1.0);
        let mut bottom = 0.0;
        ui.scroll(("isi", name), body, |ui, area| {
            bottom = draw(ui, area.x + 23.0, area.y + 20.0, area.w - 46.0) - area.y - 20.0;
            bottom + 40.0
        });
        ui.remember(known, bottom);
    });
    closed || dismissed
}

/// Judul, catatan, dan tombol tutup. Mengembalikan benar bila ditutup.
fn title_row(ui: &mut Ui, title: &str, note: &str, panel: Rect) -> bool {
    let line = Rect::new(panel.x + 24.0, panel.y, panel.w - 80.0, HEADER - 1.0);
    ui.left(title, line, DIALOG, ui.theme.ink);
    ui.say(Role::Heading, title, line);
    if !note.is_empty() {
        ui.text(note, Rect { w: panel.w - 80.0, ..line }, SMALL, ui.theme.muted, Align::Right);
        ui.status("catatan dialog", note, line);
    }
    ui.rule(panel.x + 1.0, panel.y + HEADER - 1.0, panel.w - 2.0);
    let close = ui.words.t("app.close");
    ui.icon_button(("tutup", title), panel.right() - 44.0, panel.y + 12.0, Icon::X, close, close)
}

pub fn shortcuts(ui: &mut Ui, x: f32, y: f32, w: f32) -> f32 {
    let rows: [(&[&str], &str); 16] = [
        (&["1", "2", "3", "4", "5", "6"], "shortcuts.views"),
        (&["[", "]"], "shortcuts.range"),
        (&["Ctrl", "K"], "palette.title"),
        (&["/"], "shortcuts.search"),
        (&["R"], "shortcuts.refresh"),
        (&["C"], "limits.checkAll"),
        (&["N"], "connections.add"),
        (&["E"], "breakdown.export"),
        (&["M"], "mascot.toggle"),
        (&["T"], "taskbar.toggle"),
        (&["U"], "updates.look"),
        (&[","], "shortcuts.settings"),
        (&["Tab"], "shortcuts.focus"),
        (&["Esc"], "shortcuts.back"),
        (&["Ctrl", "W"], "shortcuts.close"),
        (&["?"], "shortcuts.help"),
    ];
    let mut y = y;
    let shown = |key| key != "updates.look" || !crate::update::is_managed();
    for (names, key) in rows.into_iter().filter(|(_, key)| shown(*key)) {
        let text = ui.words.t(key);
        let line = Rect::new(x, y, w, 24.0);
        ui.left(text, line, BODY, ui.theme.ink);
        ui.say(Role::Label, &format!("{text}: {}", names.join(" ")), line);
        let mut right = x + w;
        for name in names.iter().rev() {
            let wide = (ui.width(name, SMALL) + 12.0).max(24.0);
            let place = Rect::new(right - wide, y, wide, 24.0);
            ui.stroke(place, 4.0, ui.theme.edge);
            ui.text(name, place, SMALL, ui.theme.ink, Align::Center);
            right -= wide + 4.0;
        }
        y += 36.0;
    }
    y - 12.0
}

/// Persetujuan pertama. Tidak ada akun yang dicek sebelum dipilih di sini.
fn review(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let accounts = state.pending();
    let settings = state.settings();
    let mut y = y + ui.paragraph(words.t("review.intro"), x, y, w, BODY, ui.theme.ink) + 6.0;
    y += ui.paragraph(words.t("review.promise"), x, y, w, BODY, ui.theme.muted) + 16.0;
    let chosen: Vec<String> =
        accounts.iter().filter(|one| !state.skipped.contains(&one.id)).map(|one| one.id.clone()).collect();
    let all = if chosen.len() == accounts.len() {
        Some(true)
    } else if chosen.is_empty() {
        Some(false)
    } else {
        None
    };
    let area = Rect::new(x, y, w, 28.0);
    if ui.checkbox("pilih semua", area, all, words.t("review.all")) {
        state.skipped.clear();
        if all == Some(true) {
            state.skipped.extend(accounts.iter().map(|one| one.id.clone()));
        }
    }
    ui.left(words.t("review.all"), Rect::new(x + 36.0, y, w, 28.0), STRONG, ui.theme.ink);
    y += 40.0;
    let list = Rect::new(x, y, w, (accounts.len() as f32 * 60.0).min(ui.size.1 * 0.4));
    ui.stroke(list, 8.0, ui.theme.line);
    ui.scroll("akun ditemukan", list.grown(-1.0), |ui, area| {
        for (index, account) in accounts.iter().enumerate() {
            let row = Rect::new(area.x, area.y + index as f32 * 60.0, area.w, 60.0);
            let on = !state.skipped.contains(&account.id);
            let label = email(account, &settings);
            let hit = Rect::new(row.x + 12.0, row.y, row.w - 24.0, 59.0);
            if ui.checkbox(("akun ditemukan", &account.id), hit, Some(on), &label)
                && !state.skipped.remove(&account.id)
            {
                state.skipped.insert(account.id.clone());
            }
            let source = ui.width(account.source, SMALL);
            account_name(ui, account, &settings, row.x + 48.0, row.y + 10.0, row.w - 84.0 - source);
            let place = Rect::new(row.x, row.y, row.w - 14.0, 59.0);
            ui.right(account.source, place, SMALL, ui.theme.muted);
            if index > 0 {
                ui.rule(row.x, row.y, row.w);
            }
        }
        accounts.len() as f32 * 60.0
    });
    y = list.bottom() + 16.0;
    if !state.review_error.is_empty() {
        let text = words.fill("connectError.other", &[("error", &state.review_error)]);
        y += ui.paragraph(&text, x, y, w, BODY, ui.theme.bad) + 12.0;
    }
    let everyone = || accounts.iter().map(|one| one.id.clone()).collect::<Vec<_>>();
    if ui.button("jangan sambungkan", x, y, 0.0, &Button::new(words.t("review.none")).quiet()) {
        state.send(Command::Decide { allowed: Vec::new(), declined: everyone() });
    }
    let text = words.fill("review.connect", &[("count", &chosen.len().to_string())]);
    let connect = Button::new(&text).solid().disabled(chosen.is_empty());
    let wide = ui.button_width(&connect);
    if ui.button("sambungkan terpilih", x + w - wide, y, wide, &connect) {
        let declined = everyone().into_iter().filter(|one| !chosen.contains(one)).collect();
        state.send(Command::Decide { allowed: chosen, declined });
    }
    let later = Button::new(words.t("review.later"));
    let left = x + w - wide - 8.0 - ui.button_width(&later);
    if ui.button("nanti saja", left, y, 0.0, &later) {
        state.open(None);
    }
    y + 32.0
}

/// Dialog konfirmasi. Batal difokus lebih dulu supaya Enter tidak langsung mengubah apa pun.
#[allow(clippy::too_many_arguments)]
fn confirm(
    ui: &mut Ui,
    name: &str,
    title: &str,
    body: &str,
    extra: Option<&str>,
    error: &str,
    action: &str,
    busy: bool,
) -> (bool, bool) {
    let words = ui.words;
    let width = 460.0;
    let room = width - 48.0;
    let title_height = ui.canvas.paragraph_height(title, DIALOG, room);
    let body_height = ui.canvas.paragraph_height(body, BODY, room);
    let extra_height = extra.map_or(0.0, |text| ui.canvas.paragraph_height(text, BODY, room - 32.0) + 32.0);
    let error_height =
        if error.is_empty() { 0.0 } else { ui.canvas.paragraph_height(error, BODY, room) + 12.0 };
    let height = 24.0 + title_height + 12.0 + body_height + extra_height + error_height + 20.0 + 32.0 + 24.0;
    let (mut accepted, mut cancelled) = (false, false);
    let dismissed = ui.modal(name, title, (width, height), !busy, |ui, panel| {
        let x = panel.x + 24.0;
        let mut y = panel.y + 24.0;
        y += ui.paragraph(title, x, y, room, DIALOG, ui.theme.ink) + 12.0;
        y += ui.paragraph(body, x, y, room, BODY, ui.theme.muted);
        if let Some(text) = extra {
            ui.fill(Rect::new(x, y + 12.0, room, extra_height - 12.0), 8.0, ui.theme.sunken);
            ui.paragraph(text, x + 16.0, y + 22.0, room - 32.0, BODY, ui.theme.ink);
            y += extra_height;
        }
        if !error.is_empty() {
            ui.paragraph(error, x, y + 12.0, room, BODY, ui.theme.bad);
        }
        let bottom = panel.bottom() - 56.0;
        let button = Button::new(action).solid().busy(busy);
        let wide = ui.button_width(&button);
        let cancel = Button::new(words.t("connections.cancel")).disabled(busy);
        let left = panel.right() - 24.0 - wide - 8.0 - ui.button_width(&cancel);
        cancelled = ui.button((name, "batal"), left, bottom, 0.0, &cancel);
        accepted = ui.button((name, "setuju"), panel.right() - 24.0 - wide, bottom, wide, &button);
    });
    (accepted, cancelled || dismissed)
}

/// Memilih akun yang dipakai Codex atau Claude Code. Selalu atas konfirmasi pengguna.
fn switch(ui: &mut Ui, state: &mut State, account: &str) -> bool {
    let Some(account) = state.account(account) else { return true };
    let words = ui.words;
    let (name, tool) = (email(&account, &state.settings()), tool_name(account.tool));
    let title = words.fill("switch.title", &[("account", &name), ("tool", tool)]);
    let body = words.fill("switch.effect", &[("tool", tool)]);
    let extra = words.fill("switch.closeFirst", &[("tool", tool)]);
    let error = if state.attempt.failed { state.attempt.message.clone() } else { String::new() };
    let action = words.t("switch.confirm");
    let (accepted, closed) =
        confirm(ui, "ganti akun", &title, &body, Some(&extra), &error, action, state.attempt.busy);
    if accepted {
        state.attempt.busy = true;
        state.send(Command::Switch { tool: account.tool.into(), account: account.id });
    }
    closed
}

/// Memutuskan akun meminta konfirmasi karena login atau kuncinya bisa ikut terhapus.
fn disconnect(ui: &mut Ui, state: &mut State, account: &str) -> bool {
    let Some(account) = state.account(account) else { return true };
    let words = ui.words;
    let name = email(&account, &state.settings());
    let title = words.fill("connections.disconnectTitle", &[("account", &name)]);
    let body = match account.origin {
        Origin::Detected => words.fill("connections.disconnectDetected", &[("source", account.source)]),
        Origin::File => words.t("connections.disconnectFile").to_owned(),
        _ => words.t("connections.disconnectOwn").to_owned(),
    };
    let action = words.t("connections.disconnect");
    let (accepted, closed) = confirm(ui, "putuskan akun", &title, &body, None, "", action, false);
    if accepted {
        state.send(Command::Disconnect(account.id));
    }
    accepted || closed
}

/// Menghapus akun dari daftar. Login di alat aslinya tidak disentuh, jadi masih bisa dikembalikan.
fn remove(ui: &mut Ui, state: &mut State, account: &str) -> bool {
    let Some(account) = state.account(account) else { return true };
    let words = ui.words;
    let name = email(&account, &state.settings());
    let title = words.fill("connections.removeTitle", &[("account", &name)]);
    let body = match account.origin {
        Origin::Detected => words.fill("connections.removeDetected", &[("source", account.source)]),
        Origin::File => words.t("connections.disconnectFile").to_owned(),
        _ => words.t("connections.disconnectOwn").to_owned(),
    };
    let action = words.t("connections.remove");
    let (accepted, closed) = confirm(ui, "hapus akun", &title, &body, None, "", action, false);
    if accepted {
        state.send(Command::Remove(account.id));
    }
    accepted || closed
}

/// Memasang versi baru dari dalam Tokki. Dialognya tetap terbuka sampai Tokki menutup dirinya untuk dipasang.
fn update(ui: &mut Ui, state: &mut State) -> bool {
    // Jendela yang baru dibuka dari menu tray belum memuat versinya.
    let Some(version) = state.updates.available.clone() else { return state.progress.is_some() };
    let words = ui.words;
    let title = words.fill("updates.install", &[("version", &version)]);
    let busy = state.updates.installing;
    let body = words.t(match (state.updates.installed, busy) {
        (false, _) => "updates.portable",
        (true, true) => "updates.installing",
        (true, false) => "updates.installBody",
    });
    let error = state.updates.error.map(|error| words.t(&format!("updateError.{error}"))).unwrap_or_default();
    let action = words.t(if state.updates.installed { "updates.installNow" } else { "updates.download" });
    let (accepted, closed) = confirm(ui, "pasang versi", &title, body, None, error, action, busy);
    if accepted {
        state.install_update();
    }
    closed || accepted && !state.updates.installed
}

/// Kembali ke halaman Pengaturan setelah dijawab.
fn reset(ui: &mut Ui, state: &mut State) -> bool {
    let words = ui.words;
    let (title, body) = (words.t("settings.resetTitle"), words.t("settings.resetBody"));
    let action = words.t("settings.reset");
    let (accepted, closed) = confirm(ui, "kembalikan bawaan", title, body, None, "", action, false);
    if accepted {
        state.change(|settings| {
            let (language, prices) = (settings.language.clone(), std::mem::take(&mut settings.prices));
            *settings = Settings { language, prices, ..Default::default() };
        });
    }
    if accepted || closed {
        state.dialog = Some(Dialog::Settings);
        ui.dirty = true;
    }
    false
}

#[derive(Clone)]
enum Act {
    View(View),
    Connect,
    CheckAll,
    Refresh,
    Export,
    Mascot,
    Taskbar,
    Theme(bool),
    Update,
    Settings,
    Shortcuts,
    Range(u64),
    Project(String),
}

struct Entry {
    label: String,
    hint: String,
    keys: &'static str,
    act: Act,
}

fn entries(ui: &Ui, state: &State) -> Vec<(&'static str, Vec<Entry>)> {
    let words = ui.words;
    let plain =
        |key: &str, keys, act| Entry { label: words.t(key).to_owned(), hint: String::new(), keys, act };
    let views = View::ALL
        .into_iter()
        .zip(["1", "2", "3", "4", "5", "6"])
        .map(|(view, key)| plain(&format!("view.{}", view.name()), key, Act::View(view)));
    let mut actions = vec![
        plain("connections.add", "N", Act::Connect),
        plain("limits.checkAll", "C", Act::CheckAll),
        plain("app.refresh", "R", Act::Refresh),
        plain("breakdown.export", "E", Act::Export),
        plain("mascot.toggle", "M", Act::Mascot),
        plain("taskbar.toggle", "T", Act::Taskbar),
        plain("updates.look", "U", Act::Update),
        plain(
            if ui.theme.is_dark { "theme.toLight" } else { "theme.toDark" },
            "",
            Act::Theme(ui.theme.is_dark),
        ),
        plain("app.settings", ",", Act::Settings),
        plain("app.shortcuts", "?", Act::Shortcuts),
    ];
    actions.retain(|entry| !matches!(entry.act, Act::Update) || !crate::update::is_managed());
    let ranges = RANGES.map(|days| plain(&format!("range.{days}"), "", Act::Range(days)));
    let projects = state.summary.iter().flat_map(|summary| &summary.project_options).map(|path| Entry {
        label: folder_name(path).to_owned(),
        hint: path.clone(),
        keys: "",
        act: Act::Project(path.clone()),
    });
    vec![
        (words.t("view.label"), views.collect()),
        (words.t("palette.actions"), actions),
        (words.t("filter.range"), ranges.into()),
        (words.t("filter.project"), projects.collect()),
    ]
}

fn palette(ui: &mut Ui, state: &mut State) -> bool {
    let words = ui.words;
    let mut groups = entries(ui, state);
    for (_, entries) in &mut groups {
        entries.retain(|entry| matches(&state.palette_query, &[&entry.label, &entry.hint]));
    }
    groups.retain(|(_, entries)| !entries.is_empty());
    let count: usize = groups.iter().map(|(_, entries)| entries.len()).sum();
    let height = (ui.size.1 * 0.6).min(560.0);
    let mut chosen = None;
    let size = (560.0, height);
    let dismissed = ui.modal("palet", words.t("palette.title"), size, true, |ui, panel| {
        let area = Rect::new(panel.x, panel.y, panel.w, 48.0);
        let hint = words.t("palette.placeholder");
        let options = FieldOptions { placeholder: hint, bare: true, ..Default::default() };
        let edited =
            ui.field("cari perintah", words.t("palette.title"), area, &mut state.palette_query, &options);
        if edited.changed {
            state.palette_cursor = 0;
            ui.scroll_to_top("isi palet");
        }
        ui.rule(panel.x + 1.0, panel.y + 48.0, panel.w - 2.0);
        let mut moved = false;
        if count > 0 {
            if ui.key(keys::DOWN) {
                (state.palette_cursor, moved) = ((state.palette_cursor + 1) % count, true);
            }
            if ui.key(keys::UP) {
                (state.palette_cursor, moved) = ((state.palette_cursor + count - 1) % count, true);
            }
        }
        let list = Rect::new(panel.x + 6.0, panel.y + 54.0, panel.w - 12.0, panel.h - 60.0);
        if count == 0 {
            empty_state(ui, list, Cat::Curious, words.t("palette.empty"), "", &[], true);
            return;
        }
        let mut target = None;
        ui.scroll("isi palet", list, |ui, area| {
            let mut y = area.y;
            let mut index = 0;
            for (title, entries) in &groups {
                ui.left(title, Rect::new(area.x + 12.0, y, area.w, 30.0), SMALL, ui.theme.muted);
                y += 30.0;
                for entry in entries {
                    let row = Rect::new(area.x, y, area.w, 36.0);
                    let key = id(("perintah", title, &entry.label, &entry.hint));
                    let node = Node::new(Role::ListBoxOption, entry.label.clone()).hint(entry.hint.clone());
                    let press = ui.press(key, row, 6.0, node.toggled(index == state.palette_cursor));
                    if press.clicked || edited.submitted && index == state.palette_cursor {
                        chosen = Some(entry.act.clone());
                    }
                    let current = index == state.palette_cursor;
                    if current {
                        target = Some(row);
                        ui.fill(row, 6.0, if ui.theme.is_dark { ui.theme.selected } else { ui.theme.sunken });
                    }
                    ui.wash(row, 6.0, ui.theme.sunken, press.glow * if current { 0.0 } else { 1.0 });
                    let wide = ui.width(&entry.label, BODY);
                    ui.left(&entry.label, Rect::new(row.x + 12.0, y, wide + 1.0, 36.0), BODY, ui.theme.ink);
                    let left = row.x + 24.0 + wide;
                    let hint = Rect::new(left, y, (row.right() - left - 48.0).max(0.0), 36.0);
                    ui.left(&entry.hint, hint, SMALL, ui.theme.muted);
                    ui.right(entry.keys, Rect { w: row.w - 12.0, ..row }, SMALL, ui.theme.muted);
                    y += 36.0;
                    index += 1;
                }
            }
            y - area.y
        });
        if let Some(row) = target.filter(|_| moved) {
            ui.scroll_into("isi palet", list, row);
        }
    });
    if let Some(act) = chosen {
        state.open(None);
        run(state, act);
        ui.dirty = true;
        return false;
    }
    dismissed
}

fn run(state: &mut State, act: Act) {
    match act {
        Act::View(view) => state.show_view(view),
        Act::Connect => state.open(Some(Dialog::Connect)),
        Act::CheckAll => state.send(Command::Check(None)),
        Act::Refresh => state.refresh(),
        Act::Export => {
            let filter = state.filter();
            state.exporting = true;
            state.send(Command::Export(filter));
        }
        Act::Mascot => state.send(Command::ToggleMascot),
        Act::Taskbar => state.change(|settings| settings.taskbar = !settings.taskbar),
        Act::Update => state.seek_update(),
        Act::Theme(is_dark) => state.toggle_theme(is_dark),
        Act::Settings => state.open(Some(Dialog::Settings)),
        Act::Shortcuts => state.open(Some(Dialog::Shortcuts)),
        Act::Range(days) => {
            show_usage(state);
            state.show_days(days);
        }
        Act::Project(path) => {
            show_usage(state);
            state.show_project(Some(path));
        }
    }
}
