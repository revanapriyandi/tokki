//! Teks pemakaian di taskbar Windows, tepat di kiri ikon sistem.
//!
//! Windows 11 tidak punya tempat resmi untuk teks di taskbar. Jendela ini digambar langsung dengan GDI,
//! bukan webview, sehingga hampir tidak memakai memori. Ia menjadi anak jendela taskbar, jadi ikut meluncur,
//! bersembunyi, dan tertutup aplikasi layar penuh bersama taskbarnya.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use tauri::AppHandle;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowExW, FindWindowW,
    GetMessageExtraInfo, GetMessageW, GetWindowRect, HWND_TOP, IDC_HAND, KillTimer, LoadCursorW, MSG,
    PostQuitMessage, RegisterClassW, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SetTimer, SetWindowPos, SetWindowTextW, ShowWindow, WM_DESTROY, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_CHILD, WS_EX_LAYERED, WS_EX_NOACTIVATE,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::native::canvas::{Align, Canvas, Font, Ink, Rect};
use crate::preview::{self, Anchor};
use crate::tray;

const CLASS: PCWSTR = w!("TokkiTaskbar");
/// Letak taskbar bisa berubah kapan saja, dan Windows tidak mengabari jendela milik program lain.
const FOLLOW_MS: u32 = 500;
/// Setelah Explorer dimulai ulang, taskbar baru butuh waktu untuk muncul.
const RETRY: Duration = Duration::from_secs(2);
/// Ukuran huruf jam bawaan Windows 11, dalam piksel pada skala 100%.
const FONT: Font = Font { size: 12.0, weight: 400 };
const PADDING: f32 = 8.0;

const FOLLOW_TIMER: usize = 1;
const FADE_TIMER: usize = 2;
const FRAME_MS: u32 = 16;
/// Terang sorotan saat kursor di atasnya dan saat ditekan, dari 255.
const HOVERED: u32 = 24;
const PRESSED: u32 = 44;
const FADE_STEP: u32 = 5;
/// Jarak sorotan dari tepi taskbar dan lengkung sudutnya, seperti tombol lain di Windows 11.
const INSET: f32 = 5.0;
const RADIUS: f32 = 4.0;
/// Penanda resmi Windows untuk klik yang berasal dari sentuhan atau pena.
const TOUCH_MARK: isize = 0xFF51_5700;
const TOUCH_MASK: isize = 0xFFFF_FF00;

static APP: OnceLock<AppHandle> = OnceLock::new();
static TEXT: Mutex<Option<[String; 2]>> = Mutex::new(None);
static RUNNING: AtomicBool = AtomicBool::new(false);
static TITLE: Mutex<String> = Mutex::new(String::new());
/// Terang sorotan sekarang, dan terang yang dituju.
static GLOW: AtomicU32 = AtomicU32::new(0);
static GOAL: AtomicU32 = AtomicU32::new(0);
/// Gambar terakhir, supaya tidak digambar ulang bila tidak ada yang berubah.
static DRAWN: Mutex<Option<Look>> = Mutex::new(None);

#[derive(Clone, PartialEq)]
struct Look {
    text: [String; 2],
    /// Tepi kanan di dalam taskbar, dan tinggi taskbarnya.
    right: i32,
    height: i32,
    dpi: i32,
    light: bool,
    glow: u32,
}

/// `None` menghilangkan teksnya dari taskbar.
pub fn set(app: &AppHandle, text: Option<[String; 2]>) {
    APP.get_or_init(|| app.clone());
    let wanted = text.is_some();
    *TEXT.lock().unwrap() = text;
    if wanted && !RUNNING.swap(true, Ordering::SeqCst) {
        std::thread::spawn(|| {
            loop {
                if TEXT.lock().unwrap().is_some() {
                    if let Err(error) = run() {
                        eprintln!("teks taskbar gagal ditampilkan: {error}");
                    }
                    std::thread::sleep(RETRY);
                    continue;
                }
                RUNNING.store(false, Ordering::SeqCst);
                // Bisa saja dinyalakan lagi tepat sebelum penanda di atas ditulis.
                if TEXT.lock().unwrap().is_none() || RUNNING.swap(true, Ordering::SeqCst) {
                    return;
                }
            }
        });
    }
}

/// Selesai saat teks dimatikan atau taskbar hilang.
fn run() -> windows::core::Result<()> {
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), None)?;
        let module = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(handle),
            hInstance: module.into(),
            hCursor: LoadCursorW(None, IDC_HAND)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        // Pendaftaran kedua gagal tanpa akibat, karena kelasnya sudah ada.
        RegisterClassW(&class);
        let style = WS_EX_LAYERED | WS_EX_NOACTIVATE;
        let parent = Some(taskbar);
        let window =
            CreateWindowExW(style, CLASS, w!("Tokki"), WS_CHILD, 0, 0, 1, 1, parent, None, None, None)?;
        *DRAWN.lock().unwrap() = None;
        TITLE.lock().unwrap().clear();
        GLOW.store(0, Ordering::Relaxed);
        GOAL.store(0, Ordering::Relaxed);
        SetTimer(Some(window), FOLLOW_TIMER, FOLLOW_MS, None);
        follow(window);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

extern "system" fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_TIMER if wparam.0 == FADE_TIMER => unsafe { fade(window) },
        WM_TIMER => unsafe { follow(window) },
        WM_MOUSEMOVE if GOAL.load(Ordering::Relaxed) == 0 && !is_touch() => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: window,
                dwHoverTime: 0,
            };
            unsafe { TrackMouseEvent(&mut track) }.ok();
            glow_to(window, HOVERED);
        }
        WM_MOUSELEAVE => glow_to(window, 0),
        WM_LBUTTONDOWN => glow_to(window, PRESSED),
        WM_LBUTTONUP => {
            // Jari yang diangkat tidak meninggalkan kursor di atas teks.
            glow_to(window, if is_touch() { 0 } else { HOVERED });
            open_preview(window);
        }
        // Klik kanan langsung membuka jendela utama.
        WM_RBUTTONUP => {
            if let Some(app) = APP.get() {
                tray::show(app);
            }
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}

/// Klik ini berasal dari jari atau pena.
pub fn is_touch() -> bool {
    unsafe { GetMessageExtraInfo() }.0 & TOUCH_MASK == TOUCH_MARK
}

fn glow_to(window: HWND, goal: u32) {
    GOAL.store(goal, Ordering::Relaxed);
    unsafe { SetTimer(Some(window), FADE_TIMER, FRAME_MS, None) };
}

/// Satu langkah menuju terang yang dituju. Pewaktunya berhenti sendiri setelah sampai.
unsafe fn fade(window: HWND) {
    let (now, goal) = (GLOW.load(Ordering::Relaxed), GOAL.load(Ordering::Relaxed));
    if now == goal {
        unsafe { KillTimer(Some(window), FADE_TIMER) }.ok();
        return;
    }
    GLOW.store(step(now, goal), Ordering::Relaxed);
    unsafe { follow(window) };
}

fn step(now: u32, goal: u32) -> u32 {
    if now < goal { (now + FADE_STEP).min(goal) } else { now.saturating_sub(FADE_STEP).max(goal) }
}

fn open_preview(window: HWND) {
    let mut area = RECT::default();
    if let (Some(app), Ok(())) = (APP.get(), unsafe { GetWindowRect(window, &mut area) }) {
        let anchor = Anchor {
            x: f64::from(area.left + area.right) / 2.0,
            top: f64::from(area.top),
            bottom: f64::from(area.bottom),
        };
        preview::toggle(app, Some(anchor));
    }
}

/// Menyamakan letak, teks, dan warna dengan keadaan taskbar sekarang.
unsafe fn follow(window: HWND) {
    let Some(text) = TEXT.lock().unwrap().clone() else {
        unsafe { DestroyWindow(window) }.ok();
        return;
    };
    // Pembaca layar membaca judulnya, termasuk selama taskbar bersembunyi.
    let title = format!("Tokki: {}", text.join(", "));
    let mut shown = TITLE.lock().unwrap();
    if *shown != title {
        unsafe { SetWindowTextW(window, &HSTRING::from(title.as_str())) }.ok();
        *shown = title;
    }
    drop(shown);
    let Some(look) = (unsafe { look(text) }) else {
        unsafe { ShowWindow(window, SW_HIDE) }.ok().ok();
        return;
    };
    let mut drawn = DRAWN.lock().unwrap();
    if drawn.as_ref() != Some(&look) && draw(window, &look).is_ok() {
        *drawn = Some(look);
    }
    // Explorer kadang menyusun ulang isi taskbar, jadi urutannya dipulihkan setiap kali.
    let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
    unsafe { SetWindowPos(window, Some(HWND_TOP), 0, 0, 0, 0, flags) }.ok();
}

/// `None` bila tidak ada tempat: taskbar tegak.
unsafe fn look(text: [String; 2]) -> Option<Look> {
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        let mut bar = RECT::default();
        GetWindowRect(taskbar, &mut bar).ok()?;
        let (width, height) = (bar.right - bar.left, bar.bottom - bar.top);
        if height > width {
            return None;
        }
        let mut icons = RECT::default();
        let tray = FindWindowExW(Some(taskbar), None, w!("TrayNotifyWnd"), None).ok()?;
        GetWindowRect(tray, &mut icons).ok()?;
        let dpi = GetDpiForWindow(taskbar).max(96) as i32;
        Some(Look {
            text,
            right: icons.left - bar.left,
            height,
            dpi,
            light: uses_light_theme(w!("SystemUsesLightTheme")),
            glow: GLOW.load(Ordering::Relaxed),
        })
    }
}

/// Taskbar (`SystemUsesLightTheme`) dan aplikasi (`AppsUseLightTheme`) punya tema masing-masing.
pub fn uses_light_theme(name: PCWSTR) -> bool {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            name,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast::<c_void>()),
            Some(&mut size),
        )
    };
    found.is_ok() && value == 1
}

fn draw(window: HWND, look: &Look) -> windows::core::Result<()> {
    let scale = look.dpi as f32 / 96.0;
    let mut ruler = Canvas::new(1, 1, scale)?;
    let sizes = look.text.each_ref().map(|line| ruler.measure(line, FONT));
    let (width, line) = (sizes[0].0.max(sizes[1].0) + 2.0 * PADDING, sizes[0].1);
    let height = look.height as f32 / scale;
    let mut canvas = Canvas::new((width * scale).ceil() as i32, look.height, scale)?;

    let color = if look.light { 0 } else { 0xFF_FFFF };
    let all = Rect::new(0.0, 0.0, width + 1.0, height);
    // Bagian kosong tetap sedikit terlihat, karena piksel yang sepenuhnya bening tidak menerima klik.
    canvas.fill(all, 0.0, Ink(color, 1.0 / 255.0));
    let lit = Rect::new(0.0, INSET, width, height - 2.0 * INSET);
    canvas.fill(lit, RADIUS, Ink(color, look.glow as f32 / 255.0));
    for (index, text) in look.text.iter().enumerate() {
        let top = height / 2.0 - line + index as f32 * line;
        canvas.text(text, Rect::new(0.0, top, width - PADDING, line), FONT, Ink(color, 1.0), Align::Right);
    }
    let (wide, high) = canvas.size();
    let place = SWP_NOACTIVATE | SWP_NOZORDER;
    unsafe { SetWindowPos(window, None, look.right - wide, 0, wide, high, place) }?;
    canvas.present(window, None, 1.0)
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn the_highlight_stops_at_its_goal() {
        assert_eq!((step(0, 24), step(22, 24), step(3, 0)), (5, 24, 0));
    }
}
