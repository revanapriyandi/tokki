//! Dialog menghubungkan akun: GitHub, login resmi, kunci API, dan berkas login.

use accesskit::Role;

use super::super::canvas::{Align, Font, Rect};
use super::super::theme::{BODY, DIALOG, HEAD, SMALL};
use super::super::ui::{Button, Choice, FieldOptions, Ui};
use super::super::words::Words;
use super::model::{Attempt, Command, Secret, State};
use super::parts::{KEY_PROVIDERS, LOGIN_TOOLS, tool_name};

const KNOWN: [&str; 13] = [
    "cliMissing",
    "loginIncomplete",
    "fileUnreadable",
    "keyInvalid",
    "otherAccount",
    "loginBusy",
    "loginMissing",
    "currentUnknown",
    "systemStore",
    "writeFailed",
    "githubDenied",
    "githubUnreachable",
    "vaultFailed",
];

/// Mencatat hasil satu cara menghubungkan akun. `Ok(false)` berarti pengguna membatalkan.
pub fn finish(state: &mut State, tool: &str, result: Result<bool, String>) {
    let words = Words::new(&state.settings().language);
    let page = std::mem::take(&mut state.attempt.page);
    state.attempt = Attempt { page, ..Default::default() };
    match result {
        Ok(true) => {
            state.attempt.message = words.t("connect.done").to_owned();
            // Kunci tidak dibiarkan tersisa di layar setelah tersimpan.
            (state.key, state.key_name) = Default::default();
        }
        Err(error) if error != "cancelled" => {
            let key = if KNOWN.contains(&error.as_str()) { error.as_str() } else { "other" };
            let values = [("tool", tool_name(tool)), ("error", error.as_str())];
            state.attempt.message = words.fill(&format!("connectError.{key}"), &values);
            state.attempt.failed = true;
        }
        _ => {}
    }
}

/// Judul dan penjelasan satu bagian. Judul kosong berarti cukup penjelasannya. Mengembalikan letak isinya.
pub fn section(ui: &mut Ui, title: &str, hint: &str, x: f32, y: f32, w: f32) -> f32 {
    if title.is_empty() {
        return y + ui.paragraph(hint, x, y, w, BODY, ui.theme.muted) + 16.0;
    }
    let line = Rect::new(x, y, w, 22.0);
    ui.left(title, line, HEAD, ui.theme.ink);
    ui.say(Role::Heading, title, line);
    if hint.is_empty() {
        return y + 34.0;
    }
    y + 26.0 + ui.paragraph(hint, x, y + 26.0, w, BODY, ui.theme.muted) + 12.0
}

pub fn draw(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let mut y = y;
    if !state.attempt.message.is_empty() {
        let text = state.attempt.message.clone();
        let height = ui.canvas.paragraph_height(&text, BODY, w - 32.0) + 20.0;
        let area = Rect::new(x, y, w, height);
        ui.fill(area, 8.0, ui.theme.sunken);
        ui.stroke(area, 8.0, if state.attempt.failed { ui.theme.bad } else { ui.theme.line });
        ui.paragraph(&text, x + 16.0, y + 10.0, w - 32.0, BODY, ui.theme.ink);
        ui.nodes.pop();
        ui.status("hasil hubungkan", &text, area);
        y += height + 20.0;
    }
    let busy = state.attempt.busy;

    y = section(ui, words.t("github.title"), words.t("github.hint"), x, y, w);
    y = github(ui, state, x, y, w);
    y = split(ui, x, y, w);

    y = section(ui, words.t("connect.login"), words.t("connect.loginHint"), x, y, w);
    let mut left = x;
    for tool in LOGIN_TOOLS {
        let text = words.fill("connect.loginWith", &[("tool", tool_name(tool))]);
        let button = Button::new(&text).disabled(busy);
        let wide = ui.button_width(&button);
        if ui.button(("masuk", tool), left, y, wide, &button) {
            state.attempt = Attempt { busy: true, waiting: Some(tool.into()), ..Default::default() };
            state.send(Command::Login { tool: tool.into(), account: None });
        }
        left += wide + 8.0;
    }
    y += 32.0;
    if let Some(tool) = state.attempt.waiting.clone() {
        y = waiting(ui, state, &tool, x, y + 16.0, w);
    }
    y = split(ui, x, y, w);

    y = section(ui, words.t("connect.key"), words.t("connect.keyHint"), x, y, w);
    y = key_form(ui, state, x, y, w);
    y = split(ui, x, y, w);

    y = section(ui, words.t("connect.file"), words.t("connect.fileHint"), x, y, w);
    let mut left = x;
    for tool in LOGIN_TOOLS {
        let text = words.fill("connect.fileFor", &[("tool", tool_name(tool))]);
        let button = Button::new(&text).disabled(busy);
        let wide = ui.button_width(&button);
        if ui.button(("berkas", tool), left, y, wide, &button) {
            state.attempt = Attempt { busy: true, ..Default::default() };
            state.send(Command::File(tool.into()));
        }
        left += wide + 8.0;
    }
    y + 32.0
}

pub fn split(ui: &mut Ui, x: f32, y: f32, w: f32) -> f32 {
    ui.rule(x, y + 20.0, w);
    y + 41.0
}

/// Login perangkat: pengguna memasukkan kode di GitHub, Tokki menunggu persetujuannya.
fn github(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let Some(code) = state.attempt.github.clone() else {
        let button = Button::new(words.t("github.signIn")).solid().disabled(state.attempt.busy);
        if ui.button("masuk github", x, y, 0.0, &button) {
            state.attempt = Attempt { busy: true, ..Default::default() };
            state.send(Command::GithubStart);
        }
        return y + 32.0;
    };
    let panel = Rect::new(x, y, w, 172.0);
    ui.fill(panel, 12.0, ui.theme.sunken);
    let left = x + 16.0;
    ui.paragraph(words.t("github.enter"), left, y + 16.0, w - 32.0, BODY, ui.theme.ink);
    let place = Rect::new(left, y + 44.0, w - 32.0, 40.0);
    ui.left(&code, place, Font { size: 30.0, weight: 600 }, ui.theme.ink);
    ui.status("kode github", &code, place);
    let open = Button::new(words.t("github.copyOpen")).solid();
    let wide = ui.button_width(&open);
    if ui.button("salin kode", left, y + 94.0, wide, &open) {
        state.send(Command::Copy(code));
        state.send(Command::GithubOpen);
    }
    if ui.button(
        "batal github",
        left + wide + 8.0,
        y + 94.0,
        0.0,
        &Button::new(words.t("connections.cancel")),
    ) {
        state.send(Command::GithubCancel);
    }
    ui.paragraph(words.t("github.waiting"), left, y + 138.0, w - 32.0, BODY, ui.theme.muted);
    panel.bottom()
}

/// Login OAuth yang ditunggu di browser, dengan jalan keluar bila browsernya tidak terbuka.
pub fn waiting(ui: &mut Ui, state: &mut State, tool: &str, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let with_code = tool == "claude";
    let failed = with_code && state.attempt.code_failed;
    let height = 92.0 + if with_code { 66.0 } else { 0.0 } + if failed { 22.0 } else { 0.0 };
    ui.fill(Rect::new(x, y, w, height), 12.0, ui.theme.sunken);
    let (left, room) = (x + 16.0, w - 32.0);
    let line = Rect::new(left, y + 14.0, room, 21.0);
    ui.left(words.t("connect.waiting"), line, BODY, ui.theme.ink);
    ui.status("menunggu login", words.t("connect.waiting"), line);
    let text = words.t(if state.attempt.copied { "connect.copied" } else { "connect.copyPage" });
    let copy = Button::new(text).disabled(state.attempt.page.is_empty());
    let wide = ui.button_width(&copy);
    if ui.button("salin tautan", left, y + 44.0, wide, &copy) {
        state.attempt.copied = true;
        let page = state.attempt.page.clone();
        state.send(Command::Copy(page));
    }
    if ui.button("batal login", left + wide + 8.0, y + 44.0, 0.0, &Button::new(words.t("connections.cancel")))
    {
        state.send(Command::LoginCancel);
    }
    if with_code {
        let label = words.t("connect.code");
        ui.left(label, Rect::new(left, y + 86.0, room, 18.0), SMALL, ui.theme.muted);
        let send = Button::new(words.t("connect.sendCode")).disabled(state.login_code.trim().is_empty());
        let wide = ui.button_width(&send);
        let area = Rect::new(left, y + 106.0, room - wide - 8.0, 32.0);
        let edited = ui.field("kode login", label, area, &mut state.login_code, &FieldOptions::default());
        let clicked = ui.button("kirim kode", area.right() + 8.0, area.y, wide, &send);
        if (clicked || edited.submitted) && !state.login_code.trim().is_empty() {
            let code = std::mem::take(&mut state.login_code);
            state.send(Command::LoginCode(code.trim().to_owned()));
        }
        if failed {
            ui.paragraph(words.t("connectError.codeInvalid"), left, y + 144.0, room, SMALL, ui.theme.bad);
        }
    }
    y + height
}

fn key_form(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let half = (w - 12.0) / 2.0;
    let right = x + half + 12.0;
    let label = |ui: &mut Ui, key: &str, x: f32, y: f32| {
        ui.text(words.t(key), Rect::new(x, y, half, 18.0), SMALL, ui.theme.muted, Align::Left);
    };
    label(ui, "connect.provider", x, y);
    label(ui, "connect.name", right, y);
    let choices: Vec<_> = KEY_PROVIDERS.iter().map(|tool| Choice::new(tool_name(tool))).collect();
    let area = Rect::new(x, y + 20.0, half, 32.0);
    if let Some(index) =
        ui.picker("penyedia", words.t("connect.provider"), area, &choices, state.provider, false)
    {
        state.provider = index;
    }
    let options =
        FieldOptions { placeholder: words.t("connect.namePlaceholder"), most: 60, ..Default::default() };
    let area = Rect::new(right, y + 20.0, half, 32.0);
    ui.field("nama kunci", words.t("connect.name"), area, &mut state.key_name, &options);
    label(ui, "connect.secret", x, y + 64.0);
    let options = FieldOptions { password: true, ..Default::default() };
    let area = Rect::new(x, y + 84.0, w, 32.0);
    let edited = ui.field("kunci api", words.t("connect.secret"), area, &mut state.key, &options);
    let empty = state.key.trim().is_empty() || state.key_name.trim().is_empty();
    let button = Button::new(words.t("connect.save")).busy(state.attempt.busy).disabled(empty);
    let clicked = ui.button("simpan kunci", x, y + 128.0, 0.0, &button);
    if (clicked || edited.submitted) && !empty && !state.attempt.busy {
        state.attempt = Attempt { busy: true, ..Default::default() };
        state.send(Command::Key {
            tool: KEY_PROVIDERS[state.provider].into(),
            name: state.key_name.clone(),
            key: Secret(state.key.clone()),
        });
    }
    y + 160.0
}

/// Isi dialog login ulang satu akun.
pub fn sign_in(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    if let Some(tool) = state.attempt.waiting.clone() {
        return waiting(ui, state, &tool, x, y, w);
    }
    let text = state.attempt.message.clone();
    let color = if state.attempt.failed { ui.theme.bad } else { ui.theme.ink };
    y + ui.paragraph(&text, x, y, w, Font { size: BODY.size, ..DIALOG }, color)
}
