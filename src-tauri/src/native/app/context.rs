//! Tab Konteks: seberapa penuh konteks tiap sesi, dan memori yang dibaca alat AI.

use accesskit::Role;

use super::super::canvas::Rect;
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, STRONG};
use super::super::ui::{Button, FieldOptions, Node, Ui, id};
use super::super::words::{Words, folder_name, matches};
use super::model::{Command, Dialog, State};
use super::parts::{
    Cat, empty_state, level, list_skeleton, live_dot, meter, notice, show_all, shown_count, tool_name,
};
use crate::context::checkup::Issue;
use crate::context::memory::MemoryFile;
use crate::context::sessions::SessionContext;
use crate::context::talks::Talk;

const SESSION: f32 = 60.0;
const FILE: f32 = 56.0;
const VISIBLE: usize = 12;
const TALKS: usize = 6;

pub fn draw(ui: &mut Ui, state: &mut State, area: Rect) -> f32 {
    let words = ui.words;
    let mut y = area.y;
    if let Some(error) = state.context_error.clone() {
        let text = words.fill("app.failed", &[("error", &error)]);
        let (bottom, retry) = notice(ui, area.x, y, area.w, &text, Some(words.t("app.retry")));
        if retry {
            state.send(Command::LoadContext);
        }
        y = bottom + 24.0;
    }
    let Some(report) = state.context.clone() else {
        return if state.context_error.is_some() { y } else { list_skeleton(ui, area, 6, true) };
    };
    let button = Button::new(words.t("bubbles.open")).icon(Icon::Bubbles);
    let wide = ui.button_width(&button);
    if ui.button("buka peta gelembung", area.right() - wide, y, wide, &button) {
        state.open(Some(Dialog::Bubbles));
    }
    ui.heading(words.t("context.sessions"), area.x, y, area.w - wide - 16.0);
    y += 24.0;
    y += ui.paragraph(words.t("context.sessionsHint"), area.x, y, area.w - wide - 16.0, BODY, ui.theme.muted)
        + 12.0;
    let time = ui.scene(id("konteks sesi"), ());
    if report.sessions.is_empty() {
        let place = Rect::new(area.x, y, area.w, 0.0);
        y = empty_state(ui, place, Cat::Sleep, words.t("context.noSessions"), "", &[], true).0;
    } else {
        ui.rule(area.x, y, area.w);
        for (index, session) in report.sessions.iter().enumerate() {
            let row = Rect::new(area.x, y, area.w, SESSION);
            ui.rise(time, index, |ui| session_row(ui, state, session, row));
            y += SESSION;
            ui.rule(area.x, y, area.w);
        }
    }
    let y = talks(ui, state, Rect::new(area.x, y + 40.0, area.w, 0.0));
    files(ui, state, &report.files, Rect::new(area.x, y + 40.0, area.w, 0.0))
}

fn session_row(ui: &mut Ui, state: &mut State, session: &SessionContext, row: Rect) {
    let words = ui.words;
    let is_live = ui.now - session.last_used < super::model::LIVE_MS;
    let key = id(("buka sesi", &session.tool, &session.id));
    let spoken = words.fill("session.open", &[("project", folder_name(&session.project))]);
    let press = ui.press(key, row, 6.0, Node::new(Role::Button, spoken));
    ui.wash(row, 6.0, ui.theme.sunken, press.glow);
    if press.clicked {
        state.show_session(session.id.clone(), session.tool.clone());
    }
    ui.logo(&session.tool, Rect::new(row.x, row.y, 24.0, row.h), 22.0, ui.theme.ink);
    let left = row.x + 36.0;
    let half = row.w * 0.5 - 60.0;
    let name = folder_name(&session.project);
    let name = if name.is_empty() { words.t("breakdown.noProject") } else { name };
    let wide = ui.width(name, STRONG).min(half - 20.0);
    ui.left(name, Rect::new(left, row.y + 10.0, wide + 1.0, 21.0), STRONG, ui.theme.ink);
    if is_live {
        live_dot(ui, left + wide + 14.0, row.y + 21.0);
    }
    let when = words.relative(session.last_used, ui.now);
    let detail = format!("{} · {} · {when}", tool_name(&session.tool), session.model);
    ui.left(&detail, Rect::new(left, row.y + 31.0, half, 18.0), SMALL, ui.theme.muted);

    let right = Rect::new(row.x + row.w * 0.5, row.y + 10.0, row.w * 0.5, 21.0);
    let tokens = words.compact(session.tokens);
    let text = match session.window {
        Some(window) => words.fill("context.of", &[("tokens", &tokens), ("window", &words.compact(window))]),
        None => words.fill("context.tokens", &[("tokens", &tokens)]),
    };
    ui.left(&text, right, BODY, ui.theme.ink);
    ui.say(Role::Label, &format!("{name}, {detail}, {text}"), row);
    let Some(window) = session.window else {
        let place = Rect::new(right.x, row.y + 31.0, right.w, 18.0);
        ui.left(words.t("context.unknown"), place, SMALL, ui.theme.muted);
        return;
    };
    let used = session.tokens as f64 / window as f64;
    ui.right(&words.whole_percent(used), right, STRONG, ui.theme.ink);
    let color = level(used * 100.0, &state.settings(), ui.theme);
    let bar = Rect::new(right.x, row.y + 38.0, right.w, 6.0);
    meter(ui, ("konteks", &session.id), bar, used * 100.0, color, words.t("context.sessions"), &text);
}

/// Pencarian di dalam percakapan semua alat.
fn talks(ui: &mut Ui, state: &mut State, area: Rect) -> f32 {
    let words = ui.words;
    let (x, w) = (area.x, area.w);
    let mut y = area.y;
    ui.heading(words.t("talks.title"), x, y, w);
    y += 24.0;
    y += ui.paragraph(words.t("talks.hint"), x, y, w, BODY, ui.theme.muted) + 12.0;
    let label = words.t("talks.label");
    let options = FieldOptions { placeholder: label, icon: Some(Icon::Search), ..Default::default() };
    let button = Button::new(words.t("talks.search")).busy(state.is_searching);
    let wide = ui.button_width(&button);
    let field = Rect::new(x, y, (w - wide - 8.0).min(420.0), 32.0);
    let edited = ui.field("cari percakapan", label, field, &mut state.talk_query, &options);
    if ui.button("mulai cari percakapan", field.right() + 8.0, y, wide, &button) || edited.submitted {
        state.search_talks();
    }
    y += 44.0;
    let Some((query, found)) = state.talks.clone() else { return y - 12.0 };
    let note = match found.len() {
        0 => words.fill("talks.none", &[("query", &query)]),
        count => words.fill("talks.found", &[("count", &count.to_string()), ("query", &query)]),
    };
    let line = Rect::new(x, y, w, 21.0);
    ui.left(&note, line, BODY, ui.theme.muted);
    ui.status("hasil percakapan", &note, line);
    y += 30.0;
    if found.is_empty() {
        return y;
    }
    ui.rule(x, y, w);
    let time = ui.scene(id("hasil percakapan"), &query);
    let shown = shown_count(state, "percakapan", found.len(), TALKS);
    for (index, talk) in found.iter().take(shown).enumerate() {
        let row = Rect::new(x, y, w, SESSION);
        ui.rise(time, index, |ui| talk_row(ui, state, talk, row));
        y += SESSION;
        ui.rule(x, y, w);
    }
    show_all(ui, state, "percakapan", found.len(), TALKS, x, y)
}

fn talk_row(ui: &mut Ui, state: &mut State, talk: &Talk, row: Rect) {
    let words = ui.words;
    let name = match folder_name(&talk.project) {
        "" => words.t("breakdown.noProject"),
        name => name,
    };
    let who = words.t(if talk.mine { "talks.you" } else { "talks.ai" });
    let when = words.relative(talk.at, ui.now);
    let mut detail = format!("{} · {who} · {when}", tool_name(&talk.tool));
    if talk.count > 1 {
        detail += &format!(" · {}", words.fill("talks.messages", &[("count", &talk.count.to_string())]));
    }
    let node = Node::new(Role::Button, format!("{name}, {detail}, {}", talk.text));
    let press = ui.press(id(("percakapan", &talk.tool, &talk.session)), row, 6.0, node);
    ui.wash(row, 6.0, ui.theme.sunken, press.glow);
    ui.logo(&talk.tool, Rect::new(row.x, row.y, 24.0, row.h), 22.0, ui.theme.ink);
    let left = row.x + 36.0;
    let wide = ui.width(name, STRONG).ceil().min(row.w * 0.4);
    ui.left(name, Rect::new(left, row.y + 10.0, wide + 1.0, 21.0), STRONG, ui.theme.ink);
    let rest = Rect::new(left + wide + 10.0, row.y + 10.0, row.right() - left - wide - 18.0, 21.0);
    ui.left(&detail, rest, SMALL, ui.theme.muted);
    let line = Rect::new(left, row.y + 31.0, row.w - 44.0, 18.0);
    ui.left(&talk.text, line, SMALL, ui.theme.ink);
    if press.clicked {
        state.show_session(talk.session.clone(), talk.tool.clone());
    }
}

fn files(ui: &mut Ui, state: &mut State, files: &[MemoryFile], area: Rect) -> f32 {
    let words = ui.words;
    let (x, w) = (area.x, area.w);
    let mut y = area.y;
    ui.heading(words.t("context.memory"), x, y, w);
    y += 24.0;
    y += ui.paragraph(words.t("context.memoryHint"), x, y, w, BODY, ui.theme.muted) + 16.0;
    let count = |wanted: usize| files.iter().filter(|file| is_kind(file, wanted)).count();
    let options = ["connections.all", "context.instructions", "context.memories", "context.untidy"];
    let mut kind = 0;
    let options = options.map(|key| {
        kind += 1;
        format!("{} {}", words.t(key), count(kind - 1))
    });
    let label = words.t("context.kind");
    if let Some(index) = ui.segmented("jenis memori", label, x, y, &options, Some(state.memory_kind)) {
        state.memory_kind = index;
    }
    let left = x + w - 240.0;
    if ui.search("cari memori", words.t("context.search"), left, y, 240.0, &mut state.memory_query) {
        state.send(Command::SearchMemory(state.memory_query.clone()));
    }
    y += 48.0;

    let found: Vec<&MemoryFile> = files
        .iter()
        .filter(|file| is_kind(file, state.memory_kind))
        .filter(|file| {
            matches(&state.memory_query, &[&file.name, &file.project, tool_name(&file.tool)])
                || hit(state, file).is_some()
        })
        .collect();
    if found.is_empty() {
        let place = Rect::new(x, y, w, 0.0);
        return empty_state(ui, place, Cat::Curious, words.t("context.noFiles"), "", &[], true).0;
    }
    ui.rule(x, y, w);
    let time = ui.scene(id("daftar memori"), state.memory_kind);
    for (index, file) in found.iter().take(shown_count(state, "memori", found.len(), VISIBLE)).enumerate() {
        y = ui.rise(time, index, |ui| file_row(ui, state, file, x, y, w));
    }
    show_all(ui, state, "memori", found.len(), VISIBLE, x, y)
}

fn is_kind(file: &MemoryFile, kind: usize) -> bool {
    match kind {
        0 => true,
        3 => !file.issues.is_empty(),
        _ => file.is_memory == (kind == 2),
    }
}

/// Cuplikan isi berkas untuk kata yang sedang dicari.
fn hit<'a>(state: &'a State, file: &MemoryFile) -> Option<&'a str> {
    let (query, hits) = &state.memory_hits;
    let found = hits.iter().find(|hit| hit.path == file.path)?;
    (!query.is_empty() && *query == state.memory_query).then_some(found.text.as_str())
}

fn issue_text(words: Words, issue: Issue) -> &'static str {
    words.t(match issue {
        Issue::Large => "context.large",
        Issue::Copy => "context.copy",
        Issue::Stale => "context.stale",
    })
}

fn file_row(ui: &mut Ui, state: &mut State, file: &MemoryFile, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    if !ui.logo(&file.tool, Rect::new(x, y, 24.0, FILE), 22.0, ui.theme.ink) {
        ui.icon(Icon::UsersRound, Rect::new(x, y, 24.0, FILE), 18.0, ui.theme.muted);
    }
    let room = w - 36.0 - 200.0;
    let line = Rect::new(x + 36.0, y + 8.0, room, 21.0);
    ui.left(&file.name, line, STRONG, ui.theme.ink);
    let tool = if file.tool.is_empty() { words.t("context.shared") } else { tool_name(&file.tool) };
    let place =
        if file.project.is_empty() { words.t("context.everywhere") } else { folder_name(&file.project) };
    let when = words.relative(file.modified, ui.now);
    let detail = format!("{tool} · {place} · {when}");
    let below = line.moved(0.0, 21.0);
    let issues: Vec<_> = file.issues.iter().map(|issue| issue_text(words, *issue)).collect();
    let issues = issues.join(", ");
    let mut left = below.x;
    if !issues.is_empty() {
        let wide = ui.width(&issues, SMALL).ceil();
        ui.left(&issues, Rect { w: wide + 1.0, ..below }, SMALL, ui.theme.warn);
        left += wide + 10.0;
    }
    let shown = hit(state, file).map_or_else(|| detail.clone(), |text| format!("{place} · {text}"));
    ui.left(&shown, Rect { x: left, w: below.right() - left, ..below }, SMALL, ui.theme.muted);
    let tokens = words.fill("context.about", &[("tokens", &words.compact(file.tokens as i64))]);
    ui.right(&tokens, Rect::new(x, y, w - 44.0, FILE), BODY, ui.theme.ink);
    ui.say(Role::Label, &format!("{}, {issues} {shown}, {tokens}", file.name), line);
    let open = state.memory_open.as_ref().is_some_and(|(path, _)| *path == file.path);
    if ui.expand(("buka memori", &file.path), x + w - 32.0, y + 12.0, open, &file.name) {
        state.toggle_memory(&file.path);
    }
    let mut bottom = y + FILE;
    if open {
        bottom = preview(ui, state, x + 36.0, bottom, w - 36.0) + 16.0;
    }
    ui.rule(x, bottom, w);
    bottom + 1.0
}

fn preview(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let Some((path, shown)) = state.memory_open.clone() else { return y };
    let (text, truncated) = match &shown {
        None => (words.t("app.loading").to_owned(), false),
        Some(Err(error)) => (words.fill("app.failed", &[("error", error)]), false),
        Some(Ok(preview)) => (preview.text.clone(), preview.truncated),
    };
    let height = ui.canvas.paragraph_height(&text, BODY, w - 32.0);
    ui.fill(Rect::new(x, y, w, height + 32.0), 8.0, ui.theme.sunken);
    ui.paragraph(&text, x + 16.0, y + 16.0, w - 32.0, BODY, ui.theme.ink);
    let y = y + height + 40.0;
    let button = Button::new(words.t("context.reveal")).icon(Icon::FolderOpen);
    let wide = ui.button_width(&button);
    if ui.button("letak memori", x, y, wide, &button) {
        state.send(Command::RevealMemory(path));
    }
    if truncated {
        let place = Rect::new(x + wide + 12.0, y, w - wide - 12.0, 32.0);
        ui.left(words.t("context.truncated"), place, SMALL, ui.theme.muted);
    }
    y + 32.0
}
