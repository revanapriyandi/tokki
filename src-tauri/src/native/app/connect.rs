//! Dialog menghubungkan akun: pilih AI-nya, lalu cara masuknya.

use accesskit::Role;

use super::super::canvas::{Font, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, DIALOG, HEAD, SMALL, STRONG};
use super::super::ui::{Button, FieldOptions, Node, Ui, id};
use super::super::words::{Words, matches};
use super::model::{Attempt, Command, Dialog, Secret, State};
use super::parts::{BRANDS, Brand, tool_name};
use crate::accounts::keys::CUSTOM;

const KNOWN: [&str; 14] = [
    "addressInvalid",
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
            state.key_url.clear();
            // Tidak ada lagi yang perlu dikerjakan di sini, jadi akunnya langsung terlihat.
            if state.dialog == Some(Dialog::Connect) {
                state.open(None);
                state.send(Command::LoadAccounts);
            }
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
    match state.brand {
        Some(brand) => ways(ui, state, brand, x, y, w),
        None => brands(ui, state, x, y, w),
    }
}

const COLUMNS: usize = 3;
const TILE: f32 = 56.0;

/// Aplikasi, penyedia di internet, lalu server di komputer sendiri.
fn group_of(brand: &Brand) -> usize {
    match (brand.is_app, brand.url.is_empty()) {
        (true, _) => 0,
        (_, true) => 1,
        _ => 2,
    }
}

/// Daftar semua AI. Setiap petak menyebut cara yang tersedia, jadi tidak ada langkah yang ternyata buntu.
fn brands(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let mut y = y + ui.paragraph(words.t("connect.pick"), x, y, w, BODY, ui.theme.muted) + 12.0;
    ui.search("cari ai", words.t("connect.search"), x, y, w, &mut state.brand_query);
    y += 48.0;
    let wide = (w - 8.0 * (COLUMNS - 1) as f32) / COLUMNS as f32;
    let mut found = 0;
    for (group, title) in ["connect.apps", "connect.providers", "connect.local"].into_iter().enumerate() {
        let offers = |brand: &Brand| {
            let ways = [
                (brand.login, "connect.byLogin"),
                (brand.key, "connect.byKey"),
                (brand.local, "connect.byLocal"),
            ];
            let ways = ways.iter().filter(|(way, _)| !way.is_empty()).map(|(_, key)| words.t(key));
            ways.collect::<Vec<_>>().join(", ")
        };
        let listed: Vec<_> = BRANDS
            .iter()
            .filter(|brand| group_of(brand) == group)
            .map(|brand| (brand, offers(brand)))
            .filter(|(brand, offer)| matches(&state.brand_query, &[brand.name, offer]))
            .collect();
        if listed.is_empty() {
            continue;
        }
        ui.heading(words.t(title), x, y, w);
        y += 30.0;
        for (index, (brand, offer)) in listed.iter().enumerate() {
            let area = Rect::new(
                x + (index % COLUMNS) as f32 * (wide + 8.0),
                y + (index / COLUMNS) as f32 * (TILE + 8.0),
                wide,
                TILE,
            );
            let node = Node::new(Role::Button, format!("{}: {offer}", brand.name));
            let press = ui.press(id(("ai", brand.name)), area, 8.0, node);
            ui.wash(area, 8.0, ui.theme.sunken, press.glow);
            ui.stroke(area, 8.0, ui.theme.line);
            let mark = Rect::new(area.x + 12.0, area.y, 24.0, TILE);
            if !ui.logo(brand.logo(), mark, 22.0, ui.theme.ink) {
                ui.icon(Icon::KeyRound, mark, 20.0, ui.theme.muted);
            }
            let line = |top: f32, high: f32| Rect::new(area.x + 48.0, area.y + top, wide - 60.0, high);
            ui.left(brand.name, line(9.0, 21.0), STRONG, ui.theme.ink);
            ui.left(offer, line(30.0, 18.0), SMALL, ui.theme.muted);
            if press.clicked {
                state.brand = Some(brand);
                state.key_url = brand.url.to_owned();
                state.attempt = Attempt::default();
            }
        }
        found += listed.len();
        y += listed.len().div_ceil(COLUMNS) as f32 * (TILE + 8.0) + 12.0;
    }
    if found == 0 {
        y += ui.paragraph(words.t("palette.empty"), x, y, w, BODY, ui.theme.muted);
    }
    y
}

/// Semua cara menghubungkan satu AI.
fn ways(ui: &mut Ui, state: &mut State, brand: &'static Brand, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let busy = state.attempt.busy;
    let back = Button::new(words.t("connect.allBrands")).quiet().icon(Icon::ArrowLeft).disabled(busy);
    if ui.button("semua ai", x - 8.0, y, 0.0, &back) {
        (state.brand, state.attempt) = (None, Attempt::default());
        (state.key, state.key_name) = Default::default();
        state.key_url.clear();
    }
    let mark = Rect::new(x, y + 44.0, 24.0, 26.0);
    let shift = if ui.logo(brand.logo(), mark, 24.0, ui.theme.ink) { 34.0 } else { 0.0 };
    let line = Rect::new(x + shift, y + 44.0, w - shift, 26.0);
    ui.left(brand.name, line, DIALOG, ui.theme.ink);
    ui.say(Role::Heading, brand.name, line);
    let mut y = y + 84.0;
    let mut is_first = true;
    let mut next = |ui: &mut Ui, y: f32| if std::mem::take(&mut is_first) { y } else { split(ui, x, y, w) };

    if brand.login == "github" {
        y = next(ui, y);
        y = section(ui, words.t("connect.browser"), words.t("github.hint"), x, y, w);
        y = github(ui, state, x, y, w);
    } else if !brand.login.is_empty() {
        let tool = brand.login;
        y = next(ui, y);
        let hint = words.fill("connect.browserHint", &[("tool", tool_name(tool))]);
        y = section(ui, words.t("connect.browser"), &hint, x, y, w);
        if let Some(tool) = state.attempt.waiting.clone() {
            y = waiting(ui, state, &tool, x, y, w);
        } else {
            let button = Button::new(words.t("connect.signIn")).solid().disabled(busy);
            let wide = ui.button_width(&button);
            if ui.button(("masuk", tool), x, y, wide, &button) {
                state.attempt = Attempt { busy: true, waiting: Some(tool.into()), ..Default::default() };
                state.send(Command::Login { tool: tool.into(), account: None });
            }
            let file = Button::new(words.t("connect.pickFile")).disabled(busy);
            if ui.button(("berkas", tool), x + wide + 8.0, y, 0.0, &file) {
                state.attempt = Attempt { busy: true, ..Default::default() };
                state.send(Command::File(tool.into()));
            }
            y += 32.0;
        }
    }
    if !brand.key.is_empty() {
        y = next(ui, y);
        let is_custom = brand.key == CUSTOM;
        let hint = words.t(match (is_custom, brand.url.is_empty()) {
            (false, _) => "connect.keyHint",
            (true, true) => "connect.customHint",
            (true, false) => "connect.localHint",
        });
        y = section(ui, words.t("connect.key"), hint, x, y, w);
        y = key_form(ui, state, brand.key, x, y, w);
    }
    if !brand.local.is_empty() {
        y = next(ui, y);
        let hint = match brand.local {
            "antigravity" => words.t("connect.localLimits").to_owned(),
            tool => words.fill("connect.localUsage", &[("tool", tool_name(tool))]),
        };
        y = section(ui, words.t("connect.byLocal"), &hint, x, y, w) - 12.0;
    }
    y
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

fn key_form(ui: &mut Ui, state: &mut State, provider: &str, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let half = (w - 12.0) / 2.0;
    let right = x + half + 12.0;
    let is_custom = provider == CUSTOM;
    let mut y = y;
    let mut sent = false;
    if is_custom {
        let area = Rect::new(x, y, w, 18.0);
        ui.left(words.t("connect.address"), area, SMALL, ui.theme.muted);
        let options =
            FieldOptions { placeholder: "https://api.contoh.id/v1", most: 300, ..Default::default() };
        let area = Rect::new(x, y + 20.0, w, 32.0);
        sent =
            ui.field("alamat api", words.t("connect.address"), area, &mut state.key_url, &options).submitted;
        y += 64.0;
    }
    let label = |ui: &mut Ui, key: &str, x: f32| {
        ui.left(words.t(key), Rect::new(x, y, half, 18.0), SMALL, ui.theme.muted);
    };
    label(
        ui,
        if state.brand.is_some_and(|brand| !brand.url.is_empty()) {
            "connect.secretOptional"
        } else {
            "connect.secret"
        },
        x,
    );
    label(ui, "connect.name", right);
    // Namanya boleh kosong. Nomor berikutnya mencegah kunci lama tertimpa.
    let gateway = state.brand.filter(|brand| !brand.url.is_empty());
    let mut suggested = String::new();
    for number in 1.. {
        suggested = match gateway {
            Some(brand) if number == 1 => brand.name.to_owned(),
            Some(brand) => format!("{} {number}", brand.name),
            None => words.fill("connect.keyName", &[("number", &number.to_string())]),
        };
        let id = format!("{provider}:{suggested}");
        if !state.accounts.iter().flat_map(|all| all.iter()).any(|account| account.id == id) {
            break;
        }
    }
    let options = FieldOptions { password: true, ..Default::default() };
    let area = Rect::new(x, y + 20.0, half, 32.0);
    let secret = ui.field("kunci api", words.t("connect.secret"), area, &mut state.key, &options);
    let options = FieldOptions { placeholder: &suggested, most: 60, ..Default::default() };
    let area = Rect::new(right, y + 20.0, half, 32.0);
    let named = ui.field("nama kunci", words.t("connect.name"), area, &mut state.key_name, &options);
    let empty =
        gateway.is_none() && state.key.trim().is_empty() || is_custom && state.key_url.trim().is_empty();
    let mut button = Button::new(words.t("connect.save")).busy(state.attempt.busy).disabled(empty);
    if state.brand.is_some_and(|brand| brand.login.is_empty()) {
        button = button.solid();
    }
    let clicked = ui.button("simpan kunci", x, y + 64.0, 0.0, &button);
    if (clicked || sent || secret.submitted || named.submitted) && !empty && !state.attempt.busy {
        state.attempt = Attempt { busy: true, ..Default::default() };
        let name = if state.key_name.trim().is_empty() { suggested } else { state.key_name.clone() };
        // Server lokal umumnya tidak memeriksa kunci, jadi cukup diisi kata yang jelas bukan rahasia.
        let key = if state.key.trim().is_empty() { "lokal".to_owned() } else { state.key.clone() };
        let url = is_custom.then(|| state.key_url.clone());
        state.send(Command::Key { tool: provider.into(), name, key: Secret(key), url });
    }
    y + 96.0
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
