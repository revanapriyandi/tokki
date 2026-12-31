//! Gelembung info di atas maskot: pemakaian 24 jam terakhir dan limit akun yang diikutinya.

use std::cell::RefCell;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use accesskit::Role;
use tauri::AppHandle;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
    VK_CONTROL, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::super::app::access::Bridge;
use super::super::app::limit_math::{highest, window_name};
use super::super::app::parts::{level, meter, tool_name};
use super::super::canvas::{Canvas, Ink, Rect};
use super::super::desktop::{self, Item};
use super::super::icons::Icon;
use super::super::theme::{BODY, FIGURE, SMALL, SMALL_STRONG, Theme};
use super::super::ui::{Button, FieldOptions, Input, Key, Node, Request, Ui, id, keys};
use super::super::view::{MARGIN, spring};
use super::super::words::{Words, matches};
use super::Mood;
use super::orders::Order;
use super::window::{Data, ROWS, theme_of};
use crate::paths::now_ms;
use crate::state::Destination;
use crate::{mascot, taskbar, tray};

pub const CLASS: PCWSTR = w!("TokkiMascotInfo");
const WM_REQUEST: u32 = WM_APP + 1;
const FRAME: usize = 1;
const FRAME_MS: u32 = 15;
const WIDTH: f32 = 288.0;
const PAD: f32 = 16.0;
const RADIUS: f32 = 16.0;
/// Jarak ke kepala maskot.
const GAP: f32 = 6.0;
const OPENING: f32 = 0.2;
/// Windows bisa menolak memberi fokus, lalu langsung melaporkannya hilang. Itu bukan klik di luar.
const SETTLE: Duration = Duration::from_millis(400);

static REQUESTS: Mutex<Vec<Request>> = Mutex::new(Vec::new());
/// Ikon desktop yang baru selesai dibaca.
static ITEMS: Mutex<Option<Vec<Item>>> = Mutex::new(None);

thread_local! {
    static BUBBLE: RefCell<Option<Bubble>> = const { RefCell::new(None) };
}

#[derive(Debug, Clone, PartialEq)]
enum Action {
    Close,
    /// Membuka atau menutup daftar perintah.
    Orders,
    Limits,
    Connections,
    Open,
    Hide,
    /// Pengaturan maskot, untuk menyalakan AI-nya.
    Settings,
    Send(Order),
}

struct Bubble {
    app: AppHandle,
    window: HWND,
    ui: Ui,
    input: Input,
    access: Bridge,
    data: Data,
    at: (i32, i32),
    opened: Instant,
    beside: Beside,
    orders: Option<Orders>,
    surrogate: Option<u16>,
}

/// Daftar perintah yang menggantikan isi gelembungnya.
#[derive(Default)]
struct Orders {
    query: String,
    /// Kosong selama ikon desktop masih dibaca.
    items: Option<Vec<Item>>,
    can_restore: bool,
}

/// Letak kepala maskot dan batas layarnya, dalam piksel.
#[derive(Clone, Copy)]
pub struct Beside {
    pub mascot: RECT,
    pub work: RECT,
    pub scale: f32,
}

pub fn is_open() -> bool {
    BUBBLE.with(|slot| slot.try_borrow().is_ok_and(|slot| slot.is_some()))
}

/// Hanya alat berlangganan ini yang limitnya bisa dibaca dari akunnya.
fn has_limits(tool: &str) -> bool {
    ["claude", "codex", "copilot"].contains(&tool)
}

/// Tinggi nama dan ucapan maskotnya.
const SPEECH: f32 = 50.0;

/// Nama maskot dan ucapannya menurut keadaan akun. Gambar pengguna tidak punya nama.
fn spoken(data: &Data) -> Option<(&'static str, &'static str)> {
    let words = Words::new(&data.settings.language);
    let kind = &data.settings.mascot_kind;
    let state = match data.mood {
        Mood::Critical => "critical",
        Mood::Warn => "warn",
        _ if data.is_working() => "working",
        Mood::Sleep => "sleep",
        Mood::Calm => "calm",
    };
    let (name, says) = (format!("mascotName.{kind}"), format!("mascotSays.{kind}.{state}"));
    words.has(&name).then(|| (words.t(&name), words.t(&says)))
}

const FIELD: f32 = 36.0;
const LINE: f32 = 36.0;
/// Baris perintah dan berkas yang tampil sekaligus.
const LINES: usize = 5;

fn height(data: &Data, has_orders: bool) -> f32 {
    if has_orders {
        return PAD + 32.0 + 10.0 + FIELD + 8.0 + LINES as f32 * LINE + PAD - 4.0;
    }
    let shown = data.shown_limits();
    let middle = if shown == 0 { 21.0 } else { shown as f32 * 42.0 - 12.0 };
    PAD + spoken(data).map_or(0.0, |_| SPEECH) + 44.0 + 12.0 + middle + 16.0 + 32.0 + 8.0 + 32.0 + PAD
}

/// Di atas maskot, atau di bawahnya bila tidak muat. Hasilnya sudut kiri atas jendelanya.
pub fn spot(beside: Beside, size: (i32, i32)) -> (i32, i32) {
    let Beside { mascot, work, scale } = beside;
    let pixels = |value: f32| (value * scale).round() as i32;
    let spare = pixels(MARGIN);
    let limit = |value: i32, start: i32, end: i32| value.clamp(start, end.max(start));
    let x = (mascot.left + mascot.right - size.0) / 2;
    let above = mascot.top - pixels(GAP) - size.1 + spare;
    let y = if above + spare >= work.top { above } else { mascot.bottom + pixels(GAP) - spare };
    (
        limit(x, work.left - spare, work.right - size.0 + spare),
        limit(y, work.top - spare, work.bottom - size.1 + spare),
    )
}

/// Langsung ke daftar perintahnya, untuk membalas ucapan maskot.
pub fn answer() {
    with_bubble(|bubble| {
        if bubble.orders.is_none() {
            bubble.toggle_orders();
        }
    });
    render();
}

pub fn open(app: &AppHandle, owner: HWND, data: Data, beside: Beside) -> windows::core::Result<()> {
    super::speech::close();
    let scale = beside.scale;
    let pixels = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
    let size = (pixels(WIDTH), pixels(height(&data, false)));
    let canvas = Canvas::new(size.0, size.1, scale)?.with_app_font();
    let ui = Ui::new(canvas, theme_of(&data.settings), Words::new(&data.settings.language));
    unsafe {
        let class = WNDCLASSW { lpfnWndProc: Some(handle), lpszClassName: CLASS, ..Default::default() };
        // Pendaftaran kedua gagal tanpa akibat, karena kelasnya sudah ada.
        RegisterClassW(&class);
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let window =
            CreateWindowExW(style, CLASS, w!("Tokki"), WS_POPUP, 0, 0, 1, 1, Some(owner), None, None, None)?;
        let target = window.0 as isize;
        let ask = move |request| {
            REQUESTS.lock().unwrap().push(request);
            PostMessageW(Some(HWND(target as _)), WM_REQUEST, WPARAM(0), LPARAM(0)).ok();
        };
        let bubble = Bubble {
            app: app.clone(),
            window,
            ui,
            input: Input::default(),
            access: Bridge::new(window, Box::new(ask)),
            data,
            at: spot(beside, size),
            opened: Instant::now(),
            beside,
            orders: None,
            surrogate: None,
        };
        BUBBLE.with(|slot| *slot.borrow_mut() = Some(bubble));
        render();
        ShowWindow(window, SW_SHOWNOACTIVATE).ok().ok();
        SetForegroundWindow(window).ok().ok();
    }
    Ok(())
}

pub fn close() {
    // Dilepas dulu, karena menghancurkan jendela langsung memanggil penangannya.
    if let Some(bubble) = BUBBLE.with(|slot| slot.try_borrow_mut().ok()?.take()) {
        let window = bubble.window;
        drop(bubble);
        unsafe { DestroyWindow(window) }.ok();
    }
}

/// Isinya berubah selama gelembungnya terbuka. Jumlah barisnya menentukan tinggi, jadi letaknya ikut dihitung.
pub fn refresh(data: Data, beside: Beside) {
    BUBBLE.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else { return };
        let Some(bubble) = slot.as_mut() else { return };
        bubble.beside = beside;
        bubble.ui.theme = theme_of(&data.settings);
        bubble.ui.words = Words::new(&data.settings.language);
        bubble.data = data;
        bubble.fit();
    });
    render();
}

impl Bubble {
    /// Menyamakan ukuran dan letaknya dengan isi yang sekarang.
    fn fit(&mut self) {
        let scale = self.beside.scale;
        let pixels = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
        let size = (pixels(WIDTH), pixels(height(&self.data, self.orders.is_some())));
        if size != self.ui.canvas.size() || scale != self.ui.canvas.scale() {
            let Ok(empty) = Canvas::new(1, 1, scale) else { return };
            let canvas = std::mem::replace(&mut self.ui.canvas, empty);
            let Ok(canvas) = canvas.resized(size.0, size.1, scale) else { return };
            self.ui.canvas = canvas;
        }
        self.at = spot(self.beside, size);
        self.ui.dirty = true;
    }

    fn toggle_orders(&mut self) {
        if self.orders.take().is_none() {
            self.orders = Some(Orders { can_restore: desktop::can_restore(), ..Orders::default() });
            self.ui.focus_to(QUERY);
            let target = self.window.0 as isize;
            std::thread::spawn(move || {
                let items = desktop::items().unwrap_or_else(|error| {
                    eprintln!("ikon desktop tidak terbaca: {error}");
                    Vec::new()
                });
                *ITEMS.lock().unwrap() = Some(items);
                unsafe { PostMessageW(Some(HWND(target as _)), WM_REQUEST, WPARAM(0), LPARAM(0)) }.ok();
            });
        }
        self.fit();
    }
}

const QUERY: &str = "perintah maskot";

/// Perintah dan berkas di desktop. Enter menjalankan baris pertama.
fn draw_orders(ui: &mut Ui, data: &Data, orders: &mut Orders, panel: Rect) -> Option<Action> {
    let (theme, words) = (ui.theme, ui.words);
    let (x, wide) = (panel.x + PAD, panel.w - 2.0 * PAD);
    let mut action = None;
    let back = words.t("orders.back");
    if ui.key(keys::ESCAPE) || ui.icon_button("kembali", x - 8.0, panel.y + PAD, Icon::ArrowLeft, back, "") {
        return Some(Action::Orders);
    }
    ui.heading(words.t("orders.title"), x + 30.0, panel.y + PAD + 5.0, wide - 30.0);
    let mut y = panel.y + PAD + 42.0;
    let label = words.t("orders.search");
    let options = FieldOptions { placeholder: label, icon: Some(Icon::Search), ..Default::default() };
    let edited = ui.field(QUERY, label, Rect::new(x, y, wide, FIELD), &mut orders.query, &options);
    y += FIELD + 8.0;
    let send = Action::Send;
    let mut choices = vec![(words.t("orders.tidy").to_owned(), Icon::Sparkles, send(Order::Tidy))];
    if orders.can_restore {
        choices.push((words.t("orders.restore").to_owned(), Icon::RefreshCw, send(Order::Restore)));
    }
    choices.push((words.t("orders.showDesktop").to_owned(), Icon::Minus, send(Order::ShowDesktop)));
    let query = orders.query.trim().to_owned();
    let files = orders.items.iter().flatten().map(|item| {
        (
            words.fill("orders.open", &[("name", &item.name)]),
            Icon::ArrowUpRight,
            send(Order::Open(item.clone())),
        )
    });
    choices.extend(files);
    choices.retain(|(label, ..)| matches(&query, &[label]));
    // Mengobrol selalu ada di baris terakhir, dan menjadi baris pertama bila tidak ada perintah yang cocok.
    choices.truncate(LINES - 1);
    let name = spoken(data).map_or(words.t("orders.mascot"), |(name, _)| name);
    let has_ai = data.settings.mascot_ai != "off";
    choices.push(if !has_ai {
        (words.fill("orders.turnOn", &[("name", name)]), Icon::Settings, Action::Settings)
    } else if query.is_empty() {
        (words.fill("orders.talk", &[("name", name)]), Icon::Cat, Action::Orders)
    } else {
        let ask = words.fill("orders.ask", &[("name", name), ("text", &query)]);
        (ask, Icon::Cat, send(Order::Ask(query.clone())))
    });
    for (index, (label, icon, then)) in choices.into_iter().enumerate() {
        // Petunjuk saja: obrolannya diketik di isian di atas.
        if then == Action::Orders {
            let line = Rect::new(x, y, wide, LINE);
            ui.icon(icon, Rect { w: 18.0, ..line }, 16.0, theme.muted);
            ui.left(&label, Rect::new(x + 28.0, y, wide - 28.0, LINE), SMALL, theme.muted);
            ui.say(Role::Label, &label, line);
            continue;
        }
        let row = Rect::new(x - 6.0, y, wide + 12.0, LINE);
        let press = ui.press(id(("perintah", index)), row, 8.0, Node::new(Role::Button, label.as_str()));
        // Baris yang dijalankan Enter ditandai selama pengguna mengetik.
        let is_first = index == 0 && !query.is_empty();
        ui.wash(row, 8.0, theme.sunken, press.glow.max(if is_first { 1.0 } else { 0.0 }));
        ui.icon(icon, Rect::new(x, y, 18.0, LINE), 16.0, theme.muted);
        ui.left(&label, Rect::new(x + 28.0, y, wide - 28.0, LINE), BODY, theme.ink);
        if press.clicked || (is_first && edited.submitted) {
            action = Some(then);
        }
        y += LINE;
    }
    action
}

fn draw(ui: &mut Ui, data: &Data, orders: &mut Option<Orders>) -> Option<Action> {
    let theme: &Theme = ui.theme;
    let words = ui.words;
    let panel = Rect::new(MARGIN, MARGIN, WIDTH, height(data, orders.is_some()));
    ui.canvas.clear();
    let dark = if theme.is_dark { 0.45 } else { 0.22 };
    ui.canvas.shadow(panel.moved(0.0, 2.0), RADIUS, MARGIN - 2.0, Ink(0, dark));
    ui.canvas.fill(panel, RADIUS, Ink(theme.raised, 1.0));
    ui.canvas.stroke(panel, RADIUS, 1.0, Ink(theme.line, 1.0));

    if let Some(orders) = orders {
        return draw_orders(ui, data, orders, panel);
    }
    let mut action = None;
    let (x, wide) = (panel.x + PAD, panel.w - 2.0 * PAD);
    let mut y = panel.y + PAD;
    if ui.key(keys::ESCAPE) {
        action = Some(Action::Close);
    }
    let shut = words.t("app.close");
    if ui.icon_button("tutup info", panel.right() - 40.0, panel.y + 8.0, Icon::X, shut, "") {
        action = Some(Action::Close);
    }
    if let Some((name, says)) = spoken(data) {
        let line = Rect::new(x, y - 2.0, wide - 36.0, 20.0);
        ui.left(name, line, SMALL_STRONG, theme.ink);
        ui.left(says, Rect { w: wide, ..line.moved(0.0, 18.0) }, SMALL, theme.muted);
        ui.say(Role::Label, &format!("{name}: {says}"), Rect { h: 38.0, ..line });
        ui.rule(x, y + 40.0, wide);
        y += SPEECH;
    }
    let (tokens, cost) = (words.compact(data.tokens), words.money(data.cost));
    let line = Rect::new(x, y - 2.0, wide - 36.0, 28.0);
    ui.left(&tokens, line, FIGURE, theme.ink);
    let used = ui.width(&tokens, FIGURE) + 6.0;
    let rest = Rect::new(x + used, y + 3.0, line.w - used, 21.0);
    ui.left(words.t("mascot.today"), rest, BODY, theme.muted);
    ui.left(&cost, Rect::new(x, y + 26.0, wide, 18.0), SMALL, theme.muted);
    let spoken = format!("{tokens} {}, {cost}", words.t("mascot.today"));
    ui.say(Role::Label, &spoken, Rect::new(x, y, wide - 36.0, 44.0));
    y += 56.0;

    let now = ui.now;
    let limits = data.accounts.iter().filter_map(|account| Some((account, highest(account, now)?)));
    let mut shown = 0;
    for (account, limit) in limits.take(ROWS) {
        let name = format!("{}, {}", tool_name(account.tool), window_name(words, limit).to_lowercase());
        let used = words.whole_percent(limit.used / 100.0);
        let area = Rect::new(x, y, wide, 30.0);
        let node = Node::new(Role::Button, format!("{name}: {used}")).hint(words.t("view.limits"));
        let press = ui.press(id(("limit", &account.id)), area.grown(6.0), 8.0, node);
        ui.wash(area.grown(6.0), 8.0, theme.sunken, press.glow);
        ui.left(&name, Rect::new(x, y, wide - 48.0, 18.0), SMALL_STRONG, theme.ink);
        ui.right(&used, Rect::new(x, y, wide, 18.0), SMALL, theme.ink);
        let bar = Rect::new(x, y + 22.0, wide, 6.0);
        meter(ui, &account.id, bar, limit.used, level(limit.used, &data.settings, theme), &name, &used);
        if press.clicked {
            action = Some(Action::Limits);
        }
        shown += 1;
        y += 42.0;
    }
    // Alatnya bekerja, tetapi akunnya belum disambungkan. Dikatakan apa adanya, bukan diganti limit alat lain.
    for tool in data.unknown.iter().take(ROWS - shown) {
        let name = tool_name(tool);
        let note = words.t(if has_limits(tool) { "mascot.unlinked" } else { "mascot.unlimited" });
        let area = Rect::new(x, y, wide, 30.0);
        let press = ui.press(
            id(("alat", tool)),
            area.grown(6.0),
            8.0,
            Node::new(Role::Button, format!("{name}: {note}")),
        );
        ui.wash(area.grown(6.0), 8.0, theme.sunken, press.glow);
        ui.left(name, Rect::new(x, y - 2.0, wide, 18.0), SMALL_STRONG, theme.ink);
        ui.left(note, Rect::new(x, y + 15.0, wide, 18.0), SMALL, theme.muted);
        if press.clicked {
            action = Some(Action::Connections);
        }
        shown += 1;
        y += 42.0;
    }
    if shown == 0 {
        let line = Rect::new(x, y, wide, 21.0);
        ui.left(words.t("mascot.noAccounts"), line, BODY, theme.muted);
        ui.say(Role::Label, words.t("mascot.noAccounts"), line);
    }

    let y = panel.bottom() - PAD - 32.0;
    let ask = Button::new(words.t("orders.title")).icon(Icon::Sparkles);
    if ui.button("suruh maskot", x, y - 40.0, wide, &ask) {
        action = Some(Action::Orders);
    }
    let hide = Button::new(words.t("mascot.hide")).quiet();
    let side = ui.button_width(&hide);
    if ui.button("buka tokki", x, y, wide - side - 8.0, &Button::new(words.t("mascot.open"))) {
        action = Some(Action::Open);
    }
    if ui.button("sembunyikan", x + wide - side, y, side, &hide) {
        action = Some(Action::Hide);
    }
    action
}

fn render() {
    let after = BUBBLE.with(|slot| {
        let mut slot = slot.try_borrow_mut().ok()?;
        let Bubble { app, window, ui, input, access, data, at, opened, orders, .. } = slot.as_mut()?;
        if let (Some(orders), Some(items)) = (orders.as_mut(), ITEMS.lock().unwrap().take()) {
            orders.items = Some(items);
        }
        let mut taken = std::mem::take(input);
        (input.mouse, input.down) = (taken.mouse, taken.down);
        taken.requests = std::mem::take(&mut REQUESTS.lock().unwrap());
        ui.now = now_ms();
        ui.still = data.is_still();
        let mut action = None;
        let time = opened.elapsed().as_secs_f32();
        ui.frame(taken, f64::from(time), |ui| {
            let asked = draw(ui, data, orders);
            action = action.take().or(asked);
        });
        let shown = if ui.still { 1.0 } else { spring(time / OPENING) };
        let slide = ((1.0 - shown) * 8.0 * ui.canvas.scale()).round() as i32;
        ui.canvas.present(*window, Some((at.0, at.1 + slide)), shown).ok();
        unsafe {
            if ui.moving || shown < 1.0 {
                SetTimer(Some(*window), FRAME, FRAME_MS, None);
            } else {
                KillTimer(Some(*window), FRAME).ok();
            }
        }
        Some((app.clone(), action, access.update(ui)))
    });
    let Some((app, action, events)) = after else { return };
    if let Some(events) = events {
        events.raise();
    }
    let Some(action) = action else { return };
    if action == Action::Orders {
        with_bubble(Bubble::toggle_orders);
        return render();
    }
    close();
    match action {
        Action::Close | Action::Orders => {}
        Action::Send(order) => super::window::order(order),
        Action::Limits => tray::go(&app, Destination { view: "limits".into(), tool: None, day: None }),
        Action::Connections => {
            tray::go(&app, Destination { view: "connections".into(), tool: None, day: None });
        }
        Action::Open => tray::show(&app),
        Action::Settings => tray::go(&app, Destination { view: "mascot".into(), tool: None, day: None }),
        Action::Hide => mascot::mascot_dismiss(app),
    }
}

fn with_bubble<T>(work: impl FnOnce(&mut Bubble) -> T) -> Option<T> {
    BUBBLE.with(|slot| slot.try_borrow_mut().ok()?.as_mut().map(work))
}

fn mouse(at: Option<LPARAM>, change: impl FnOnce(&mut Input)) {
    with_bubble(|bubble| {
        let scale = bubble.ui.canvas.scale();
        let part = |value: isize| f32::from(value as u16 as i16) / scale;
        bubble.input.mouse = at.map(|at| (part(at.0 & 0xFFFF), part(at.0 >> 16 & 0xFFFF)));
        change(&mut bubble.input);
    });
    render();
}

extern "system" fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pass = || unsafe { DefWindowProcW(window, message, wparam, lparam) };
    match message {
        WM_TIMER | WM_REQUEST => render(),
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: window,
                dwHoverTime: 0,
            };
            unsafe { TrackMouseEvent(&mut track) }.ok();
            mouse(Some(lparam), |_| {});
        }
        WM_MOUSELEAVE => mouse(None, |_| {}),
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(window) };
            mouse(Some(lparam), |input| (input.pressed, input.down) = (true, true));
        }
        WM_LBUTTONUP => {
            unsafe { ReleaseCapture() }.ok();
            mouse(Some(lparam), |input| (input.released, input.down) = (true, false));
            // Jari yang diangkat tidak meninggalkan sorotan.
            if taskbar::is_touch() {
                mouse(None, |_| {});
            }
        }
        WM_KEYDOWN => {
            let held = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
            let (shift, ctrl) = (held(VK_SHIFT), held(VK_CONTROL));
            with_bubble(|bubble| {
                bubble.input.keys.push(Key { code: wparam.0 as u16, ctrl, shift });
            });
            render();
        }
        WM_CHAR => {
            with_bubble(|bubble| {
                let units = match bubble.surrogate.take() {
                    Some(first) => vec![first, wparam.0 as u16],
                    None => vec![wparam.0 as u16],
                };
                if units.len() == 1 && (0xD800..=0xDBFF).contains(&units[0]) {
                    bubble.surrogate = Some(units[0]);
                    return;
                }
                let text = String::from_utf16_lossy(&units);
                bubble.input.text.extend(text.chars().filter(|letter| !letter.is_control()));
            });
            render();
        }
        WM_SETCURSOR => {
            let shape = with_bubble(|bubble| match (bubble.ui.hand, bubble.ui.typing_cursor) {
                (_, true) => IDC_IBEAM,
                (true, _) => IDC_HAND,
                _ => IDC_ARROW,
            });
            unsafe { SetCursor(LoadCursorW(None, shape.unwrap_or(IDC_ARROW)).ok()) };
            return LRESULT(1);
        }
        WM_ACTIVATE => {
            let is_active = wparam.0 as u32 & 0xFFFF != WA_INACTIVE;
            let left = with_bubble(|bubble| {
                let events = bubble.access.focused(is_active);
                (events, !is_active && bubble.opened.elapsed() > SETTLE)
            });
            if let Some((events, is_left)) = left {
                if let Some(events) = events {
                    events.raise();
                }
                if is_left {
                    close();
                }
            }
        }
        WM_CLOSE => close(),
        WM_GETOBJECT => {
            let answer = with_bubble(|bubble| bubble.access.answer(&bubble.ui, wparam.0, lparam.0)).flatten();
            return answer.map_or_else(pass, LRESULT);
        }
        _ => return pass(),
    }
    LRESULT(0)
}

#[cfg(test)]
pub fn picture(
    data: &Data,
    scale: f32,
    query: Option<&str>,
) -> (Vec<u32>, (i32, i32), Vec<super::super::ui::Node>) {
    let pixels = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
    let mut orders = query.map(|query| Orders {
        query: query.into(),
        items: Some(vec![Item::sample("Laporan akhir.docx"), Item::sample("Foto keluarga")]),
        can_restore: true,
    });
    let canvas =
        Canvas::new(pixels(WIDTH), pixels(height(data, orders.is_some())), scale).unwrap().with_app_font();
    let mut ui = Ui::new(canvas, theme_of(&data.settings), Words::new(&data.settings.language));
    ui.still = true;
    for clock in [0.0, 5.0] {
        ui.frame(Input::default(), clock, |ui| {
            draw(ui, data, &mut orders);
        });
    }
    (ui.canvas.pixels().to_vec(), ui.canvas.size(), ui.nodes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bubble_stays_on_the_screen() {
        let work = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let mascot = |x: i32, y: i32| RECT { left: x, top: y, right: x + 160, bottom: y + 184 };
        let size = (312, 260);
        let beside = |x, y| spot(Beside { mascot: mascot(x, y), work, scale: 1.0 }, size);
        assert_eq!(beside(900, 800), (824, 800 - 6 - 260 + 12));
        // Di pojok, gelembungnya bergeser ke dalam layar.
        assert_eq!(beside(1760, 800).0, 1920 - 312 + 12);
        // Di tepi atas, gelembungnya pindah ke bawah maskot.
        assert_eq!(beside(900, 10).1, 194 + 6 - 12);
    }
}
