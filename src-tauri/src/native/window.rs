//! Jendela pratinjau native: membuka di dekat teks taskbar, menerima klik, sentuhan, dan papan ketik.

use std::cell::RefCell;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::AppHandle;
use tauri::Manager;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
    VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, IDC_ARROW, IDC_HAND,
    KillTimer, LoadCursorW, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SW_SHOWNOACTIVATE, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowTextW, ShowWindow, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_CLOSE,
    WM_DESTROY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_SETCURSOR, WM_TIMER, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::canvas::Canvas;
use super::content::Content;
use super::theme::{DARK, LIGHT, Theme};
use super::view::{self, Action, Layout, Look, MARGIN, OPENING, WIDTH};
use crate::db::{self, settings};
use crate::preview::{self, Anchor};
use crate::state::{AppState, Destination};
use crate::{taskbar, tray};

const CLASS: PCWSTR = w!("TokkiPreview");
/// Isi baru sudah siap di `FRESH`.
const WM_FRESH: u32 = WM_APP + 1;
const FRAME: usize = 1;
const FRAME_MS: u32 = 15;
const CLOSING: f32 = 0.13;
/// Perubahan terang sorotan per detik.
const GLOW_SPEED: f32 = 9.0;
/// Klik yang menutup pratinjau lewat hilangnya fokus tidak boleh langsung membukanya lagi.
const REOPEN: Duration = Duration::from_millis(300);
/// Windows bisa menolak memberi fokus, lalu langsung melaporkannya hilang. Itu bukan klik di luar.
const SETTLE: Duration = Duration::from_millis(400);

enum Phase {
    Closed(Option<Instant>),
    Opening,
    /// Alamat jendelanya.
    Open(isize),
}

static PHASE: Mutex<Phase> = Mutex::new(Phase::Closed(None));
static FRESH: Mutex<Option<Content>> = Mutex::new(None);

thread_local! {
    static SCENE: RefCell<Option<Scene>> = const { RefCell::new(None) };
}

struct Scene {
    app: AppHandle,
    anchor: Anchor,
    content: Content,
    layout: Layout,
    theme: &'static Theme,
    scale: f32,
    canvas: Canvas,
    backdrop: Vec<u32>,
    look: Look,
    position: (i32, i32),
    upward: bool,
    opened: Instant,
    closing: Option<Instant>,
    last_frame: Instant,
    hovered: Option<usize>,
    pressed: Option<usize>,
}

/// Yang harus dikerjakan setelah `SCENE` dilepas, karena Windows bisa memanggil balik penangannya.
#[derive(Default)]
struct After {
    title: Option<String>,
    go: Option<Action>,
    destroy: bool,
}

/// `anchor` kosong berarti di dekat ikon tray.
pub fn toggle(app: &AppHandle, anchor: Option<Anchor>) {
    let mut phase = PHASE.lock().unwrap();
    match *phase {
        Phase::Open(window) => {
            unsafe { PostMessageW(Some(HWND(window as _)), WM_CLOSE, WPARAM(0), LPARAM(0)) }.ok();
        }
        // Klik ganda yang cepat tidak membuka dua jendela.
        Phase::Opening => {}
        Phase::Closed(Some(time)) if time.elapsed() < REOPEN => {}
        Phase::Closed(_) => {
            *phase = Phase::Opening;
            let app = app.clone();
            std::thread::spawn(move || {
                let _reset = Reset;
                if let Err(error) = run(&app, anchor) {
                    eprintln!("pratinjau gagal dibuka: {error}");
                }
            });
        }
    }
}

/// Menandai pratinjau tertutup, juga bila thread-nya berhenti karena kesalahan.
struct Reset;
impl Drop for Reset {
    fn drop(&mut self) {
        let mut phase = PHASE.lock().unwrap_or_else(|broken| broken.into_inner());
        *phase = Phase::Closed(Some(Instant::now()));
    }
}

/// Dipanggil setiap kali pemakaian berubah. Tidak melakukan apa pun selama pratinjau tertutup.
pub fn refresh(app: &AppHandle) {
    let Phase::Open(window) = *PHASE.lock().unwrap() else { return };
    let app = app.clone();
    std::thread::spawn(move || {
        if let Ok((content, _)) = load(&app) {
            *FRESH.lock().unwrap() = Some(content);
            unsafe { PostMessageW(Some(HWND(window as _)), WM_FRESH, WPARAM(0), LPARAM(0)) }.ok();
        }
    });
}

fn load(app: &AppHandle) -> rusqlite::Result<(Content, &'static Theme)> {
    let conn = db::open(&app.state::<AppState>().database)?;
    let settings = settings::load(&conn)?;
    let dark = match settings.theme.as_str() {
        "dark" => true,
        "light" => false,
        _ => !taskbar::uses_light_theme(w!("AppsUseLightTheme")),
    };
    Ok((Content::load(&conn, &settings, chrono::Local::now())?, if dark { &DARK } else { &LIGHT }))
}

fn run(app: &AppHandle, anchor: Option<Anchor>) -> Result<(), Box<dyn std::error::Error>> {
    let anchor = anchor.or_else(|| preview::beside_icon(app)).ok_or("letak ikon tidak diketahui")?;
    let (content, theme) = load(app)?;
    unsafe {
        let module = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(handle),
            hInstance: module.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        // Pendaftaran kedua gagal tanpa akibat, karena kelasnya sudah ada.
        RegisterClassW(&class);
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let title = HSTRING::from(content.spoken());
        let window = CreateWindowExW(style, CLASS, &title, WS_POPUP, 0, 0, 1, 1, None, None, None, None)?;
        let scene = Scene::new(app.clone(), anchor, content, theme)?;
        SCENE.with(|slot| *slot.borrow_mut() = Some(scene));
        *PHASE.lock().unwrap() = Phase::Open(window.0 as isize);
        with(window, |_, _| {});
        ShowWindow(window, SW_SHOWNOACTIVATE).ok().ok();
        SetForegroundWindow(window).ok().ok();
        SetTimer(Some(window), FRAME, FRAME_MS, None);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    }
    SCENE.with(|slot| slot.borrow_mut().take());
    Ok(())
}

impl Scene {
    fn new(
        app: AppHandle,
        anchor: Anchor,
        content: Content,
        theme: &'static Theme,
    ) -> windows::core::Result<Self> {
        let now = Instant::now();
        let mut scene = Self {
            app,
            anchor,
            content,
            theme,
            layout: Layout::default(),
            scale: 1.0,
            canvas: Canvas::new(1, 1, 1.0)?.with_app_font(),
            backdrop: Vec::new(),
            look: Look { time: 0.0, glow: Vec::new(), focused: None, hour: None },
            position: (0, 0),
            upward: true,
            opened: now,
            closing: None,
            last_frame: now,
            hovered: None,
            pressed: None,
        };
        scene.arrange()?;
        Ok(scene)
    }

    /// Menghitung ulang ukuran dan letak, saat dibuka dan setiap kali isinya berubah.
    fn arrange(&mut self) -> windows::core::Result<()> {
        let point = POINT { x: self.anchor.x as i32, y: self.anchor.top as i32 };
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dpi, mut same) = (96, 96);
        unsafe {
            let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTOPRIMARY);
            GetMonitorInfoW(monitor, &mut info).ok()?;
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same)?;
        }
        self.scale = dpi as f32 / 96.0;
        self.layout = view::layout(&mut Canvas::new(1, 1, self.scale)?.with_app_font(), &self.content);
        let pixels = |value: f32| ((value + 2.0 * MARGIN) * self.scale).round() as i32;
        let size = (pixels(WIDTH), pixels(self.layout.height));
        let work = info.rcWork;
        let (left, top, upward) = preview::spot(
            self.anchor,
            (f64::from(work.left), f64::from(work.top)),
            (f64::from(work.right - work.left), f64::from(work.bottom - work.top)),
            (f64::from(size.0), f64::from(size.1)),
        );
        self.position = (left.round() as i32, top.round() as i32);
        self.upward = upward;
        self.canvas = Canvas::new(size.0, size.1, self.scale)?.with_app_font();
        view::backdrop(&mut self.canvas, self.layout.height, self.theme);
        self.backdrop = self.canvas.pixels().to_vec();
        self.look.glow = vec![0.0; self.layout.items.len()];
        self.look.focused = self.look.focused.filter(|index| *index < self.layout.items.len());
        self.hovered = None;
        self.pressed = None;
        Ok(())
    }

    fn draw(&mut self, window: HWND) {
        self.canvas.restore(&self.backdrop);
        view::paint(&mut self.canvas, &self.content, &self.layout, self.theme, &self.look);
        let shown = match self.closing {
            Some(time) => 1.0 - (time.elapsed().as_secs_f32() / CLOSING).min(1.0),
            None => view::spring(self.look.time / 0.22),
        };
        let slide = ((1.0 - shown) * 8.0 * self.scale).round() as i32;
        let (x, y) = self.position;
        let at = (x, if self.upward { y + slide } else { y - slide });
        self.canvas.present(window, Some(at), shown).ok();
    }

    /// Satu langkah animasi. Mengembalikan benar selama masih ada yang bergerak.
    fn advance(&mut self) -> bool {
        let passed = self.last_frame.elapsed().as_secs_f32().min(0.1);
        self.last_frame = Instant::now();
        self.look.time = self.opened.elapsed().as_secs_f32();
        let mut moving = self.look.time < OPENING || self.closing.is_some();
        for (index, glow) in self.look.glow.iter_mut().enumerate() {
            let goal = match (self.pressed == Some(index), self.hovered == Some(index)) {
                (true, true) => 1.6,
                (_, true) => 1.0,
                _ => 0.0,
            };
            let step = GLOW_SPEED * passed;
            *glow = if *glow < goal { (*glow + step).min(goal) } else { (*glow - step).max(goal) };
            moving |= *glow != goal;
        }
        moving
    }

    fn locate(&self, lparam: LPARAM) -> (f32, f32) {
        let part = |value: isize| f32::from(value as u16 as i16) / self.scale - MARGIN;
        (part(lparam.0 & 0xFFFF), part(lparam.0 >> 16 & 0xFFFF))
    }

    fn item_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        self.layout.items.iter().position(|item| item.area.contains(x, y))
    }

    /// Jari atau kursor bisa digeser di sepanjang grafik.
    fn pick_hour(&mut self, (x, y): (f32, f32), captured: bool) {
        let area = self.layout.chart;
        let inside = area.w > 0.0 && (captured || area.contains(x, y));
        let count = self.content.hours.len();
        self.look.hour = (inside && count > 0).then(|| {
            let at = ((x - area.x) / area.w * count as f32).floor();
            (at.max(0.0) as usize).min(count - 1)
        });
    }

    fn focus(&mut self, index: usize) -> After {
        self.look.focused = Some(index);
        After { title: Some(self.layout.items[index].label.clone()), ..Default::default() }
    }

    fn key(&mut self, key: VIRTUAL_KEY, back: bool) -> After {
        let count = self.layout.items.len();
        let hours = self.content.hours.len();
        match key {
            VK_ESCAPE => self.close(),
            VK_TAB | VK_DOWN | VK_UP if count > 0 => {
                let back = back || key == VK_UP;
                let next = match self.look.focused {
                    Some(now) if back => (now + count - 1) % count,
                    Some(now) => (now + 1) % count,
                    None if back => count - 1,
                    None => 0,
                };
                return self.focus(next);
            }
            VK_LEFT | VK_RIGHT if hours > 0 && self.layout.chart.w > 0.0 => {
                let step = if key == VK_LEFT { hours - 1 } else { 1 };
                let now = self.look.hour.unwrap_or(if key == VK_LEFT { 0 } else { hours - 1 });
                let next = (now + step) % hours;
                self.look.hour = Some(next);
                return After { title: Some(self.content.hours[next].text.clone()), ..Default::default() };
            }
            VK_RETURN | VK_SPACE => {
                let action = self.look.focused.map(|index| self.layout.items[index].action.clone());
                return After { go: action, ..Default::default() };
            }
            _ => {}
        }
        After::default()
    }

    fn close(&mut self) {
        self.closing.get_or_insert_with(Instant::now);
    }
}

/// Menjalankan `work` pada adegan, menggambar hasilnya, lalu mengerjakan sisanya di luar pinjaman.
fn with(window: HWND, work: impl FnOnce(&mut Scene, &mut After)) {
    let after = SCENE.with(|slot| {
        let mut slot = slot.try_borrow_mut().ok()?;
        let scene = slot.as_mut()?;
        let mut after = After::default();
        work(scene, &mut after);
        let moving = scene.advance();
        if after.go.is_some() {
            scene.close();
        }
        scene.draw(window);
        after.destroy = scene.closing.is_some_and(|time| time.elapsed().as_secs_f32() >= CLOSING);
        // Pewaktu hanya hidup selama ada yang bergerak, jadi pratinjau yang diam tidak memakai CPU.
        unsafe {
            if moving || scene.closing.is_some() {
                SetTimer(Some(window), FRAME, FRAME_MS, None);
            } else {
                KillTimer(Some(window), FRAME).ok();
            }
        }
        Some((after, scene.app.clone(), scene.content.day.clone()))
    });
    let Some((after, app, day)) = after else { return };
    if let Some(title) = after.title {
        // Perubahan judul dibacakan pembaca layar.
        unsafe { SetWindowTextW(window, &HSTRING::from(title)) }.ok();
    }
    if let Some(action) = after.go {
        open_main(&app, action, day);
    }
    if after.destroy {
        unsafe { DestroyWindow(window) }.ok();
    }
}

fn open_main(app: &AppHandle, action: Action, day: String) {
    match action {
        Action::Open => tray::show(app),
        Action::Usage(tool) => tray::go(app, Destination { view: "tokens".into(), tool, day: Some(day) }),
    }
}

extern "system" fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_TIMER => with(window, |_, _| {}),
        WM_FRESH => {
            let fresh = FRESH.lock().unwrap().take();
            with(window, |scene, _| {
                if let Some(content) = fresh {
                    scene.content = content;
                    scene.arrange().ok();
                }
            });
        }
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: window,
                dwHoverTime: 0,
            };
            unsafe { TrackMouseEvent(&mut track) }.ok();
            // Tombol kiri sedang ditekan.
            let held = wparam.0 & 1 != 0;
            with(window, |scene, _| {
                let at = scene.locate(lparam);
                scene.hovered = scene.item_at(at);
                let dragging = held && scene.pressed.is_none() && scene.look.hour.is_some();
                scene.pick_hour(at, dragging);
            });
        }
        WM_MOUSELEAVE => with(window, |scene, _| {
            scene.hovered = None;
            scene.look.hour = None;
        }),
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(window) };
            with(window, |scene, _| {
                let at = scene.locate(lparam);
                scene.look.focused = None;
                scene.hovered = scene.item_at(at);
                scene.pressed = scene.hovered;
                scene.pick_hour(at, false);
            });
        }
        WM_LBUTTONUP => {
            unsafe { ReleaseCapture() }.ok();
            let touched = taskbar::is_touch();
            with(window, |scene, after| {
                let released = scene.item_at(scene.locate(lparam));
                let pressed = scene.pressed.take();
                if pressed.is_some() && pressed == released {
                    after.go = released.map(|index| scene.layout.items[index].action.clone());
                }
                // Jari yang diangkat tidak meninggalkan kursor.
                if touched {
                    scene.hovered = None;
                    scene.look.hour = None;
                }
            });
        }
        WM_KEYDOWN => {
            let back = unsafe { GetKeyState(i32::from(VK_SHIFT.0)) } < 0;
            with(window, |scene, after| *after = scene.key(VIRTUAL_KEY(wparam.0 as u16), back));
        }
        WM_SETCURSOR => {
            let over = SCENE.with(|slot| {
                slot.try_borrow().is_ok_and(|slot| slot.as_ref().is_some_and(|scene| scene.hovered.is_some()))
            });
            unsafe {
                SetCursor(LoadCursorW(None, if over { IDC_HAND } else { IDC_ARROW }).ok());
            }
            return LRESULT(1);
        }
        WM_ACTIVATE if wparam.0 as u32 & 0xFFFF == WA_INACTIVE => with(window, |scene, _| {
            if scene.opened.elapsed() > SETTLE {
                scene.close();
            }
        }),
        WM_CLOSE => with(window, |scene, _| scene.close()),
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}
