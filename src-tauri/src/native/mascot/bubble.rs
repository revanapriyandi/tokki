//! Gelembung info di atas maskot: pemakaian 24 jam terakhir dan limit akun yang diikutinya.

use std::cell::RefCell;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use accesskit::Role;
use tauri::AppHandle;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::super::app::access::Bridge;
use super::super::app::limit_math::{highest, window_name};
use super::super::app::parts::{level, meter, tool_name};
use super::super::canvas::{Canvas, Ink, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, FIGURE, SMALL, SMALL_STRONG, Theme};
use super::super::ui::{Button, Input, Key, Node, Request, Ui, id, keys};
use super::super::view::{MARGIN, spring};
use super::super::words::Words;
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

thread_local! {
    static BUBBLE: RefCell<Option<Bubble>> = const { RefCell::new(None) };
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    Close,
    Limits,
    Connections,
    Open,
    Hide,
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

fn height(data: &Data) -> f32 {
    let shown = data.shown_limits();
    let middle = if shown == 0 { 21.0 } else { shown as f32 * 42.0 - 12.0 };
    PAD + 44.0 + 12.0 + middle + 16.0 + 32.0 + PAD
}

/// Di atas maskot, atau di bawahnya bila tidak muat. Hasilnya sudut kiri atas jendelanya.
fn spot(beside: Beside, size: (i32, i32)) -> (i32, i32) {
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

pub fn open(app: &AppHandle, owner: HWND, data: Data, beside: Beside) -> windows::core::Result<()> {
    let scale = beside.scale;
    let pixels = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
    let size = (pixels(WIDTH), pixels(height(&data)));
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
        let pixels = |value: f32| ((value + 2.0 * MARGIN) * beside.scale).round() as i32;
        let size = (pixels(WIDTH), pixels(height(&data)));
        if size != bubble.ui.canvas.size() || beside.scale != bubble.ui.canvas.scale() {
            let Ok(empty) = Canvas::new(1, 1, beside.scale) else { return };
            let canvas = std::mem::replace(&mut bubble.ui.canvas, empty);
            let Ok(canvas) = canvas.resized(size.0, size.1, beside.scale) else { return };
            bubble.ui.canvas = canvas;
        }
        bubble.at = spot(beside, size);
        bubble.ui.theme = theme_of(&data.settings);
        bubble.ui.words = Words::new(&data.settings.language);
        bubble.data = data;
    });
    render();
}

fn draw(ui: &mut Ui, data: &Data) -> Option<Action> {
    let theme: &Theme = ui.theme;
    let words = ui.words;
    let panel = Rect::new(MARGIN, MARGIN, WIDTH, height(data));
    ui.canvas.clear();
    let dark = if theme.is_dark { 0.45 } else { 0.22 };
    ui.canvas.shadow(panel.moved(0.0, 2.0), RADIUS, MARGIN - 2.0, Ink(0, dark));
    ui.canvas.fill(panel, RADIUS, Ink(theme.raised, 1.0));
    ui.canvas.stroke(panel, RADIUS, 1.0, Ink(theme.line, 1.0));

    let mut action = None;
    let (x, wide) = (panel.x + PAD, panel.w - 2.0 * PAD);
    let mut y = panel.y + PAD;
    if ui.key(keys::ESCAPE) {
        action = Some(Action::Close);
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
    let shut = words.t("app.close");
    if ui.icon_button("tutup info", panel.right() - 40.0, panel.y + 8.0, Icon::X, shut, "") {
        action = Some(Action::Close);
    }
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
        let Bubble { app, window, ui, input, access, data, at, opened } = slot.as_mut()?;
        let mut taken = std::mem::take(input);
        (input.mouse, input.down) = (taken.mouse, taken.down);
        taken.requests = std::mem::take(&mut REQUESTS.lock().unwrap());
        ui.now = now_ms();
        ui.still = data.is_still();
        let mut action = None;
        let time = opened.elapsed().as_secs_f32();
        ui.frame(taken, f64::from(time), |ui| {
            let asked = draw(ui, data);
            action = action.or(asked);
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
    close();
    match action {
        Action::Close => {}
        Action::Limits => tray::go(&app, Destination { view: "limits".into(), tool: None, day: None }),
        Action::Connections => {
            tray::go(&app, Destination { view: "connections".into(), tool: None, day: None });
        }
        Action::Open => tray::show(&app),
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
            let shift = unsafe { GetKeyState(i32::from(VK_SHIFT.0)) } < 0;
            with_bubble(|bubble| {
                bubble.input.keys.push(Key { code: wparam.0 as u16, ctrl: false, shift });
            });
            render();
        }
        WM_SETCURSOR => {
            let is_hand = with_bubble(|bubble| bubble.ui.hand) == Some(true);
            unsafe { SetCursor(LoadCursorW(None, if is_hand { IDC_HAND } else { IDC_ARROW }).ok()) };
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
pub fn picture(data: &Data, scale: f32) -> (Vec<u32>, (i32, i32), Vec<super::super::ui::Node>) {
    let pixels = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
    let canvas = Canvas::new(pixels(WIDTH), pixels(height(data)), scale).unwrap().with_app_font();
    let mut ui = Ui::new(canvas, theme_of(&data.settings), Words::new(&data.settings.language));
    ui.still = true;
    for clock in [0.0, 5.0] {
        ui.frame(Input::default(), clock, |ui| {
            draw(ui, data);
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
