//! Jendela utama: bingkai tanpa bilah judul Windows, masukan, dan penyambung ke `State`.

use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use tauri::{AppHandle, Listener, Manager};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_USE_IMMERSIVE_DARK_MODE, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetDC, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    MonitorFromWindow, PAINTSTRUCT, ReleaseDC, ScreenToClient,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Controls::{MARGINS, WM_MOUSELEAVE};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent,
    VK_CONTROL, VK_SHIFT,
};
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, w};

use super::super::canvas::Canvas;
use super::super::theme::{DARK, LIGHT};
use super::super::ui::{Input, Key, Request, Ui, id};
use super::super::words::Words;
use super::header::{MAXIMIZE, TITLE_BAR};
use super::model::{Change, Command, State};
use super::{access, work};
use crate::paths::now_ms;
use crate::state::{
    ACCOUNTS_CHANGED, AppState, LOGIN_PAGE, MASCOT_CHANGED, NAVIGATE, SCAN_PROGRESS, SETTINGS_CHANGED,
    UPDATE_FOUND, USAGE_CHANGED,
};
use crate::tray::MainWindow;
use crate::{mascot, taskbar};

const CLASS: PCWSTR = w!("TokkiMain");
/// Hasil pekerjaan sudah ada di antrean.
const WM_CHANGE: u32 = WM_APP + 1;
/// Jendela diminta tampil di depan.
const WM_SHOW: u32 = WM_APP + 2;
const WM_REQUEST: u32 = WM_APP + 3;
const WM_MOUSELEAVE_FRAME: u32 = 0x02A2;
const FRAME: usize = 1;
const FRAME_MS: u32 = 10;
const SIZE: (f32, f32) = (1240.0, 860.0);
const LEAST: (f32, f32) = (1100.0, 640.0);
const NARROWEST: f32 = 1000.0;
/// Tebal tepi yang bisa ditarik untuk mengubah ukuran.
const EDGE: f32 = 6.0;
const WHEEL_STEP: f32 = 100.0;

/// Alamat jendela yang sedang terbuka.
static WINDOW: Mutex<Option<isize>> = Mutex::new(None);
/// Permintaan pembaca layar, yang datang dari thread lain.
static REQUESTS: Mutex<Vec<Request>> = Mutex::new(Vec::new());

thread_local! {
    static SCENE: RefCell<Option<Scene>> = const { RefCell::new(None) };
}

struct Scene {
    app: AppHandle,
    ui: Ui,
    state: State,
    input: Input,
    started: Instant,
    changes: Receiver<Change>,
    reply: Sender<Change>,
    access: access::Bridge,
    /// Tombol maksimalkan berada di wilayah bingkai supaya Windows menampilkan pilihan tata letaknya.
    on_frame: bool,
    surrogate: Option<u16>,
}

/// Bungkus supaya alamat jendela bisa dibawa ke thread lain. Hanya dipakai untuk mengirim pesan.
#[derive(Clone, Copy)]
struct Target(isize);

impl Target {
    fn post(self, message: u32) {
        unsafe { PostMessageW(Some(HWND(self.0 as _)), message, WPARAM(0), LPARAM(0)) }.ok();
    }
}

pub fn status() -> Option<MainWindow> {
    let window = HWND((*WINDOW.lock().unwrap())? as _);
    Some(unsafe {
        if IsIconic(window).as_bool() {
            MainWindow::Minimized
        } else if IsWindowVisible(window).as_bool() {
            MainWindow::Visible
        } else {
            MainWindow::Hidden
        }
    })
}

/// Membuka jendela, atau membawanya ke depan bila sudah ada.
pub fn open(app: &AppHandle, visible: bool) {
    let mut slot = WINDOW.lock().unwrap();
    if let Some(window) = *slot {
        if visible {
            // Tanpa izin ini Windows hanya mengedipkan ikonnya di taskbar.
            unsafe { AllowSetForegroundWindow(std::process::id()) }.ok();
            Target(window).post(WM_SHOW);
        }
        return;
    }
    let (sent, created) = channel();
    let handle = app.clone();
    std::thread::spawn(move || {
        if let Err(error) = run(&handle, visible, &sent) {
            eprintln!("jendela gagal dibuka: {error}");
        }
        drop(sent);
        SCENE.with(|scene| scene.borrow_mut().take());
        *WINDOW.lock().unwrap_or_else(|broken| broken.into_inner()) = None;
        if !crate::closes_to_tray(&handle) {
            handle.exit(0);
        }
        mascot::sync(&handle);
    });
    // Alamatnya dicatat di sini, jadi klik ganda di ikon tidak pernah membuat dua jendela.
    *slot = created.recv().ok();
}

/// Kembali ke tengah layar dengan ukuran semula.
pub fn reset_place() {
    let Some(window) = *WINDOW.lock().unwrap() else { return };
    let (x, y, width, height) = first_place();
    unsafe {
        let window = HWND(window as _);
        if IsZoomed(window).as_bool() || IsIconic(window).as_bool() {
            ShowWindowAsync(window, SW_RESTORE).ok().ok();
        }
        // Tidak menunggu, karena jendelanya milik thread lain.
        SetWindowPos(window, None, x, y, width, height, SWP_NOZORDER | SWP_ASYNCWINDOWPOS).ok();
    }
}

fn run(app: &AppHandle, visible: bool, created: &Sender<isize>) -> Result<(), Box<dyn std::error::Error>> {
    let window = unsafe {
        let module = GetModuleHandleW(None)?;
        let icon = LoadIconW(Some(module.into()), PCWSTR(32512 as _)).unwrap_or_default();
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(handle),
            hInstance: module.into(),
            hIcon: icon,
            lpszClassName: CLASS,
            ..Default::default()
        };
        // Pendaftaran kedua gagal tanpa akibat, karena kelasnya sudah ada.
        RegisterClassW(&class);
        let (x, y, width, height) = first_place();
        CreateWindowExW(
            WS_EX_APPWINDOW,
            CLASS,
            w!("Tokki"),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            width,
            height,
            None,
            None,
            Some(module.into()),
            None,
        )?
    };
    let target = Target(window.0 as isize);
    let (reply, changes) = channel();
    let mut state = State::default();
    work::restore(app, &mut state);
    let scale = scale_of(window);
    let words = Words::new(&state.settings().language);
    let theme = theme_of(&state);
    let ui = Ui::new(Canvas::new(1, 1, scale)?.with_app_font(), theme, words);
    if let Some(to) = app.state::<AppState>().destination.lock().unwrap().take() {
        if matches!(to.view.as_str(), "settings" | "update") {
            state.reload();
        }
        state.go(to);
    } else {
        state.reload();
    }
    state.load_view();
    for command in
        [Command::LoadAccounts, Command::LoadExtras, Command::LoadConnections, Command::LoadSettings]
    {
        state.send(command);
    }
    let scene = Scene {
        app: app.clone(),
        ui,
        state,
        input: Input::default(),
        started: Instant::now(),
        changes,
        reply: reply.clone(),
        access: access::Bridge::new(window, Box::new(ask)),
        on_frame: false,
        surrogate: None,
    };
    SCENE.with(|slot| *slot.borrow_mut() = Some(scene));
    created.send(target.0).ok();
    unsafe {
        // Garis satu piksel ini membuat Windows menggambar bayangan dan sudut lengkungnya.
        DwmExtendFrameIntoClientArea(window, &MARGINS { cyTopHeight: 1, ..Default::default() }).ok();
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        SetWindowPos(window, None, 0, 0, 0, 0, flags).ok();
    }
    dress(window);
    // Didengarkan sebelum data pertama diminta, supaya tidak ada kabar yang terlewat.
    let listeners = listen(app, target, &reply);
    render(window);
    if visible {
        show(window);
    }
    mascot::sync(app);
    unsafe {
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            TranslateMessage(&message).ok().ok();
            DispatchMessageW(&message);
        }
    }
    listeners.into_iter().for_each(|listener| app.unlisten(listener));
    Ok(())
}

fn show(window: HWND) {
    unsafe {
        let how = if IsIconic(window).as_bool() { SW_RESTORE } else { SW_SHOW };
        ShowWindow(window, how).ok().ok();
        SetForegroundWindow(window).ok().ok();
    }
}

/// Setiap kabar dari pemindai atau pemeriksa akun memuat ulang data yang terkait.
fn listen(app: &AppHandle, target: Target, reply: &Sender<Change>) -> Vec<tauri::EventId> {
    let on = |event: &'static str, change: fn(&mut State, &str)| {
        let reply = reply.clone();
        app.listen(event, move |event| {
            let payload = event.payload().to_owned();
            reply.send(Box::new(move |state| change(state, &payload))).ok();
            target.post(WM_CHANGE);
        })
    };
    let navigate = {
        let (app, reply) = (app.clone(), reply.clone());
        app.clone().listen(NAVIGATE, move |_| {
            let Some(to) = app.state::<AppState>().destination.lock().unwrap().take() else { return };
            reply.send(Box::new(move |state| state.go(to))).ok();
            target.post(WM_CHANGE);
        })
    };
    vec![
        navigate,
        on(USAGE_CHANGED, |state, _| {
            let filter = state.filter();
            state.send(Command::LoadSummary(filter));
            state.send(Command::LoadExtras);
            state.load_view();
            if state.dialog == Some(super::model::Dialog::Settings) {
                state.enter_tab(state.tab);
            }
        }),
        on(ACCOUNTS_CHANGED, |state, _| state.send(Command::LoadAccounts)),
        on(SETTINGS_CHANGED, |state, _| state.send(Command::LoadSettings)),
        on(MASCOT_CHANGED, |state, _| state.send(Command::LoadExtras)),
        on(UPDATE_FOUND, |state, _| state.send(Command::LoadExtras)),
        on(LOGIN_PAGE, |state, page| state.attempt.page = serde_json::from_str(page).unwrap_or_default()),
        on(SCAN_PROGRESS, |state, text| {
            let value: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            state.progress = Some(crate::sources::Progress {
                scanning: value["scanning"] == true,
                done_bytes: value["doneBytes"].as_u64().unwrap_or(0),
                total_bytes: value["totalBytes"].as_u64().unwrap_or(0),
                finished_at: value["finishedAt"].as_i64(),
            });
        }),
    ]
}

/// Di tengah layar tempat kursor berada, tidak lebih besar dari area kerjanya.
fn first_place() -> (i32, i32, i32, i32) {
    let mut cursor = POINT::default();
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi, mut same) = (96, 96);
    unsafe {
        GetCursorPos(&mut cursor).ok();
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, &mut info).ok().ok();
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same).ok();
    }
    let scale = dpi as f32 / 96.0;
    let work = info.rcWork;
    let (wide, high) = (work.right - work.left, work.bottom - work.top);
    let width = ((SIZE.0 * scale) as i32).min(wide);
    let height = ((SIZE.1 * scale) as i32).min(high);
    (work.left + (wide - width) / 2, work.top + (high - height) / 2, width, height)
}

/// Besar tampilan pilihan pengguna, dalam seperseribu.
static ZOOM: AtomicU32 = AtomicU32::new(1000);

fn dots(window: HWND) -> f32 {
    unsafe { GetDpiForWindow(window) }.max(96) as f32 / 96.0
}

/// Piksel layar untuk setiap satuan tampilan.
fn scale_of(window: HWND) -> f32 {
    dots(window) * ZOOM.load(Ordering::Relaxed) as f32 / 1000.0
}

/// Pembesaran dibatasi supaya isinya tidak pernah lebih sempit dari yang bisa ditata rapi.
fn set_zoom(window: HWND, width: i32, wanted: f64) {
    let most = width as f32 / dots(window) / NARROWEST;
    let zoom = (wanted as f32).min(most).max(0.8_f32.min(most));
    ZOOM.store((zoom * 1000.0).round().max(100.0) as u32, Ordering::Relaxed);
}

pub fn animates() -> bool {
    let mut on = BOOL(1);
    let place = std::ptr::from_mut(&mut on).cast();
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(place), Default::default()) }.ok();
    on.as_bool()
}

fn theme_of(state: &State) -> &'static super::super::theme::Theme {
    let dark = match state.settings().theme.as_str() {
        "dark" => true,
        "light" => false,
        _ => !taskbar::uses_light_theme(w!("AppsUseLightTheme")),
    };
    if dark { &DARK } else { &LIGHT }
}

/// Tepi jendela mengikuti tema.
fn dress(window: HWND) {
    let dark = SCENE.with(|slot| slot.borrow().as_ref().is_some_and(|scene| scene.ui.theme.is_dark));
    let value = BOOL::from(dark);
    let size = size_of::<BOOL>() as u32;
    unsafe {
        DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE, std::ptr::from_ref(&value).cast(), size)
    }
    .ok();
}

/// Yang harus dikerjakan setelah `SCENE` dilepas, karena Windows bisa memanggil balik penangannya.
#[derive(Default)]
struct After {
    commands: Vec<Command>,
    copy: Option<String>,
    redress: bool,
    events: Option<accesskit_windows::QueuedEvents>,
}

/// Mengerjakan semua masukan yang menunggu, menggambar hasilnya, lalu menjalankan perintahnya.
fn render(window: HWND) {
    let mut client = RECT::default();
    unsafe { GetClientRect(window, &mut client) }.ok();
    let (width, height) = (client.right, client.bottom);
    let hidden = unsafe { IsIconic(window) }.as_bool() || width == 0 || height == 0;
    let maximized = unsafe { IsZoomed(window) }.as_bool();
    let after = SCENE.with(|slot| {
        let mut slot = slot.try_borrow_mut().ok()?;
        let scene = slot.as_mut()?;
        let Scene { app, ui, state, input, started, changes, reply, access, .. } = scene;
        while let Ok(change) = changes.try_recv() {
            change(state);
        }
        let mut after = After::default();
        if !hidden {
            let theme = theme_of(state);
            after.redress = !std::ptr::eq(theme, ui.theme);
            (ui.theme, ui.words) = (theme, Words::new(&state.settings().language));
            state.maximized = maximized;
            set_zoom(window, width, state.settings().zoom);
            ui.still = !animates() || state.settings().reduce_motion;
            let scale = scale_of(window);
            if (width, height) != ui.canvas.size() || scale != ui.canvas.scale() {
                let empty = Canvas::new(1, 1, scale).ok()?;
                ui.canvas = std::mem::replace(&mut ui.canvas, empty).resized(width, height, scale).ok()?;
            }
            (ui.now, ui.is_active) = (now_ms(), state.is_active);
            let mut taken = std::mem::take(input);
            (input.mouse, input.down) = (taken.mouse, taken.down);
            taken.requests = std::mem::take(&mut REQUESTS.lock().unwrap());
            ui.frame(taken, started.elapsed().as_secs_f64(), |ui| super::draw(ui, state));
            after.copy = ui.copy.take();
            after.events = access.update(ui);
            unsafe {
                let target = GetDC(Some(window));
                ui.canvas.show(target).ok();
                ReleaseDC(Some(window), target);
                // Pewaktu hanya cepat selama ada yang bergerak, jadi jendela yang diam hampir tidak memakai CPU.
                let wait = if ui.moving { FRAME_MS } else { (ui.wake * 1000.0).clamp(50.0, 30_000.0) as u32 };
                SetTimer(Some(window), FRAME, wait, None);
            }
        } else {
            unsafe { KillTimer(Some(window), FRAME) }.ok();
        }
        let turn = state.turn;
        for command in std::mem::take(&mut state.commands) {
            match command {
                Command::Copy(text) => after.copy = Some(text),
                Command::Minimize | Command::Maximize | Command::Close => after.commands.push(command),
                command => {
                    let (reply, target) = (reply.clone(), Target(window.0 as isize));
                    work::run(app, command, turn, move |change| {
                        reply.send(change).ok();
                        target.post(WM_CHANGE);
                    });
                }
            }
        }
        Some(after)
    });
    let Some(after) = after else { return };
    if after.redress {
        dress(window);
    }
    if let Some(events) = after.events {
        events.raise();
    }
    if let Some(text) = after.copy {
        write_clipboard(window, &text);
    }
    for command in after.commands {
        let (message, value) = match command {
            Command::Minimize => (WM_SYSCOMMAND, SC_MINIMIZE),
            Command::Maximize if maximized => (WM_SYSCOMMAND, SC_RESTORE),
            Command::Maximize => (WM_SYSCOMMAND, SC_MAXIMIZE),
            _ => (WM_CLOSE, 0),
        };
        unsafe { PostMessageW(Some(window), message, WPARAM(value as usize), LPARAM(0)) }.ok();
    }
}

fn with_scene<T>(work: impl FnOnce(&mut Scene) -> T) -> Option<T> {
    SCENE.with(|slot| slot.try_borrow_mut().ok()?.as_mut().map(work))
}

fn read_clipboard(window: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(window)).ok()?;
        let text = GetClipboardData(u32::from(CF_UNICODETEXT.0)).ok().and_then(|data| {
            let memory = windows::Win32::Foundation::HGLOBAL(data.0);
            let start = GlobalLock(memory).cast::<u16>();
            if start.is_null() {
                return None;
            }
            let letters = std::slice::from_raw_parts(start, GlobalSize(memory) / 2);
            let end = letters.iter().position(|letter| *letter == 0).unwrap_or(letters.len());
            let text = String::from_utf16_lossy(&letters[..end]);
            GlobalUnlock(memory).ok();
            Some(text)
        });
        CloseClipboard().ok();
        text
    }
}

fn write_clipboard(window: HWND, text: &str) {
    let letters: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        if OpenClipboard(Some(window)).is_err() {
            return;
        }
        EmptyClipboard().ok();
        if let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, letters.len() * 2) {
            let start = GlobalLock(memory).cast::<u16>();
            if !start.is_null() {
                std::ptr::copy_nonoverlapping(letters.as_ptr(), start, letters.len());
                GlobalUnlock(memory).ok();
                // Setelah ini memorinya milik Windows.
                SetClipboardData(u32::from(CF_UNICODETEXT.0), Some(HANDLE(memory.0))).ok();
            }
        }
        CloseClipboard().ok();
    }
}

fn position(lparam: LPARAM) -> POINT {
    let part = |value: isize| i32::from(value as u16 as i16);
    POINT { x: part(lparam.0 & 0xFFFF), y: part(lparam.0 >> 16 & 0xFFFF) }
}

fn point_at(window: HWND, lparam: LPARAM, on_screen: bool) -> (f32, f32) {
    let mut point = position(lparam);
    if on_screen {
        unsafe { ScreenToClient(window, &mut point) }.ok().ok();
    }
    let scale = scale_of(window);
    (point.x as f32 / scale, point.y as f32 / scale)
}

/// Bagian jendela di bawah kursor: tepi untuk mengubah ukuran, bilah judul untuk menggeser, atau isinya.
fn hit(window: HWND, lparam: LPARAM) -> u32 {
    let (x, y) = point_at(window, lparam, true);
    let mut client = RECT::default();
    unsafe { GetClientRect(window, &mut client) }.ok();
    let scale = scale_of(window);
    let (width, height) = (client.right as f32 / scale, client.bottom as f32 / scale);
    if !unsafe { IsZoomed(window) }.as_bool() {
        let (left, right) = (x < EDGE, x >= width - EDGE);
        let (top, bottom) = (y < EDGE, y >= height - EDGE);
        let edge = match (top, bottom, left, right) {
            (true, _, true, _) => HTTOPLEFT,
            (true, _, _, true) => HTTOPRIGHT,
            (_, true, true, _) => HTBOTTOMLEFT,
            (_, true, _, true) => HTBOTTOMRIGHT,
            (true, ..) => HTTOP,
            (_, true, ..) => HTBOTTOM,
            (_, _, true, _) => HTLEFT,
            (_, _, _, true) => HTRIGHT,
            _ => HTCLIENT,
        };
        if edge != HTCLIENT {
            return edge;
        }
    }
    if y >= TITLE_BAR {
        return HTCLIENT;
    }
    with_scene(|scene| {
        let covered = scene.ui.is_covered();
        let maximize = id(MAXIMIZE);
        let node =
            scene.ui.nodes.iter().find(|node| node.clickable && node.layer == 0 && node.area.contains(x, y));
        match node {
            Some(node) if node.id == maximize => HTMAXBUTTON,
            // Jendelanya tetap bisa digeser dan ditutup walau ada dialog.
            Some(node) if covered && !["perkecil jendela", "tutup jendela"].map(id).contains(&node.id) => {
                HTCAPTION
            }
            Some(_) => HTCLIENT,
            None => HTCAPTION,
        }
    })
    .unwrap_or(HTCLIENT)
}

/// Isi jendela memenuhi seluruh bingkai. Saat dimaksimalkan, bagian yang keluar layar dipotong.
fn fill_frame(window: HWND, lparam: LPARAM) {
    if !unsafe { IsZoomed(window) }.as_bool() {
        return;
    }
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return;
        }
        let area = &mut *(lparam.0 as *mut RECT);
        *area = info.rcWork;
        // Taskbar yang bersembunyi otomatis butuh satu baris piksel kosong supaya bisa dipanggil lagi.
        let mut bar = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
        let hides = SHAppBarMessage(ABM_GETSTATE, &mut bar) as u32 & ABS_AUTOHIDE != 0;
        if hides && area.bottom == info.rcMonitor.bottom {
            area.bottom -= 1;
        }
    }
}

fn track(window: HWND, frame: bool) {
    let mut track = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: if frame { TME_LEAVE | TME_NONCLIENT } else { TME_LEAVE },
        hwndTrack: window,
        dwHoverTime: 0,
    };
    unsafe { TrackMouseEvent(&mut track) }.ok();
}

fn mouse(window: HWND, at: Option<(f32, f32)>, change: impl FnOnce(&mut Input)) {
    with_scene(|scene| {
        scene.input.mouse = at;
        change(&mut scene.input);
    });
    render(window);
}

fn key(window: HWND, code: u16) {
    let held = |key: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
    let (ctrl, shift) = (held(VK_CONTROL), held(VK_SHIFT));
    let pasted = if ctrl && code == u16::from(b'V') { read_clipboard(window) } else { None };
    with_scene(|scene| match pasted {
        Some(text) if scene.ui.is_typing() => scene.input.text += &text.replace(['\r', '\n'], " "),
        _ => scene.input.keys.push(Key { code, ctrl, shift }),
    });
    render(window);
}

/// Huruf di luar 16 bit datang sebagai dua pesan.
fn letter(window: HWND, unit: u16) {
    let ready = with_scene(|scene| {
        let units = match (scene.surrogate.take(), unit) {
            (None, 0xD800..=0xDBFF) => {
                scene.surrogate = Some(unit);
                return false;
            }
            (Some(first), _) => vec![first, unit],
            _ => vec![unit],
        };
        let text = String::from_utf16_lossy(&units);
        scene.input.text.extend(text.chars().filter(|letter| !letter.is_control()));
        !scene.input.text.is_empty()
    });
    if ready == Some(true) {
        render(window);
    }
}

extern "system" fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pass = || unsafe { DefWindowProcW(window, message, wparam, lparam) };
    match message {
        WM_NCCALCSIZE if wparam.0 != 0 => {
            fill_frame(window, lparam);
            return LRESULT(0);
        }
        // Tanpa ini Windows menggambar bilah judul lama saat jendelanya kehilangan fokus.
        WM_NCACTIVATE => return unsafe { DefWindowProcW(window, message, wparam, LPARAM(-1)) },
        WM_NCHITTEST => return LRESULT(hit(window, lparam) as isize),
        WM_NCMOUSEMOVE if wparam.0 as u32 == HTMAXBUTTON => {
            track(window, true);
            with_scene(|scene| scene.on_frame = true);
            mouse(window, Some(point_at(window, lparam, true)), |_| {});
        }
        WM_NCMOUSEMOVE => {
            mouse(window, None, |_| {});
            return pass();
        }
        WM_MOUSELEAVE_FRAME | WM_MOUSELEAVE => mouse(window, None, |_| {}),
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if wparam.0 as u32 == HTMAXBUTTON => {
            mouse(window, Some(point_at(window, lparam, true)), |input| {
                (input.pressed, input.down) = (true, true)
            });
        }
        WM_NCLBUTTONUP if wparam.0 as u32 == HTMAXBUTTON => {
            mouse(window, Some(point_at(window, lparam, true)), |input| {
                (input.released, input.down) = (true, false)
            });
        }
        WM_MOUSEMOVE => {
            track(window, false);
            mouse(window, Some(point_at(window, lparam, false)), |_| {});
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            unsafe { SetCapture(window) };
            mouse(window, Some(point_at(window, lparam, false)), |input| {
                (input.pressed, input.down) = (true, true)
            });
        }
        WM_LBUTTONUP => {
            unsafe { ReleaseCapture() }.ok();
            let at = point_at(window, lparam, false);
            mouse(window, Some(at), |input| (input.released, input.down) = (true, false));
            // Jari yang diangkat tidak meninggalkan sorotan.
            if taskbar::is_touch() {
                mouse(window, None, |_| {});
            }
        }
        WM_CAPTURECHANGED => {
            with_scene(|scene| scene.input.down = false);
        }
        WM_MOUSEWHEEL => {
            let steps = f32::from((wparam.0 >> 16) as u16 as i16) / 120.0;
            mouse(window, Some(point_at(window, lparam, true)), |input| input.wheel += steps * WHEEL_STEP);
        }
        WM_KEYDOWN => key(window, wparam.0 as u16),
        WM_CHAR => letter(window, wparam.0 as u16),
        WM_SETCURSOR if lparam.0 as u32 & 0xFFFF == HTCLIENT => {
            let shape = with_scene(|scene| match (scene.ui.hand, scene.ui.typing_cursor) {
                (_, true) => IDC_IBEAM,
                (true, _) => IDC_HAND,
                _ => IDC_ARROW,
            });
            unsafe { SetCursor(LoadCursorW(None, shape.unwrap_or(IDC_ARROW)).ok()) };
            return LRESULT(1);
        }
        WM_TIMER | WM_CHANGE | WM_REQUEST => render(window),
        WM_SHOW => show(window),
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            unsafe {
                let target = BeginPaint(window, &mut paint);
                with_scene(|scene| scene.ui.canvas.show(target).ok());
                EndPaint(window, &paint).ok().ok();
            }
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SIZE => {
            render(window);
            with_scene(|scene| mascot::sync(&scene.app));
        }
        WM_SHOWWINDOW => {
            with_scene(|scene| mascot::sync(&scene.app));
            return pass();
        }
        WM_DPICHANGED => unsafe {
            let area = &*(lparam.0 as *const RECT);
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            let (wide, high) = (area.right - area.left, area.bottom - area.top);
            SetWindowPos(window, None, area.left, area.top, wide, high, flags).ok();
        },
        WM_GETMINMAXINFO => unsafe {
            let scale = dots(window);
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize = POINT { x: (LEAST.0 * scale) as i32, y: (LEAST.1 * scale) as i32 };
        },
        WM_SETTINGCHANGE => render(window),
        WM_SETFOCUS | WM_KILLFOCUS => {
            let events = with_scene(|scene| {
                scene.state.is_active = message == WM_SETFOCUS;
                scene.access.focused(message == WM_SETFOCUS)
            });
            if let Some(Some(events)) = events {
                events.raise();
            }
            render(window);
        }
        WM_GETOBJECT => {
            let answer = with_scene(|scene| scene.access.answer(&scene.ui, wparam.0, lparam.0)).flatten();
            return answer.map_or_else(pass, LRESULT);
        }
        WM_DESTROY => {
            // Login yang ditunggu tidak dibiarkan menggantung setelah jendelanya ditutup.
            with_scene(|scene| {
                scene.state.open(None);
                scene.state.keep_budget();
                for command in std::mem::take(&mut scene.state.commands) {
                    work::run(&scene.app, command, 0, |_| {});
                }
            });
            unsafe { PostQuitMessage(0) };
        }
        _ => return pass(),
    }
    LRESULT(0)
}

/// Meneruskan permintaan pembaca layar ke jendela.
fn ask(request: Request) {
    REQUESTS.lock().unwrap().push(request);
    if let Some(window) = *WINDOW.lock().unwrap() {
        Target(window).post(WM_REQUEST);
    }
}
