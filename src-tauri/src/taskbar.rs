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
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS,
    DT_CALCRECT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DeleteDC, DeleteObject, DrawTextW, GdiFlush, HDC,
    OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowExW, FindWindowW,
    GetMessageExtraInfo, GetMessageW, GetWindowRect, HWND_TOP, IDC_HAND, KillTimer, LoadCursorW, MSG,
    PostQuitMessage, RegisterClassW, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SetTimer, SetWindowPos, SetWindowTextW, ShowWindow, ULW_ALPHA, UpdateLayeredWindow,
    WM_DESTROY, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_CHILD,
    WS_EX_LAYERED, WS_EX_NOACTIVATE,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::preview::{self, Anchor};
use crate::tray;

const CLASS: PCWSTR = w!("TokkiTaskbar");
/// Letak taskbar bisa berubah kapan saja, dan Windows tidak mengabari jendela milik program lain.
const FOLLOW_MS: u32 = 500;
/// Setelah Explorer dimulai ulang, taskbar baru butuh waktu untuk muncul.
const RETRY: Duration = Duration::from_secs(2);
/// Ukuran huruf jam bawaan Windows 11, dalam piksel pada skala 100%.
const FONT: i32 = 12;
const PADDING: i32 = 8;

const FOLLOW_TIMER: usize = 1;
const FADE_TIMER: usize = 2;
const FRAME_MS: u32 = 16;
/// Terang sorotan saat kursor di atasnya dan saat ditekan, dari 255.
const HOVERED: u32 = 24;
const PRESSED: u32 = 44;
const FADE_STEP: u32 = 5;
/// Jarak sorotan dari tepi taskbar dan lengkung sudutnya, seperti tombol lain di Windows 11.
const INSET: i32 = 5;
const RADIUS: i32 = 4;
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

fn is_touch() -> bool {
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
    if drawn.as_ref() != Some(&look) && unsafe { draw(window, &look) }.is_ok() {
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
            light: uses_light_theme(),
            glow: GLOW.load(Ordering::Relaxed),
        })
    }
}

/// Taskbar punya tema sendiri yang bisa berbeda dari tema aplikasi.
fn uses_light_theme() -> bool {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast::<c_void>()),
            Some(&mut size),
        )
    };
    found.is_ok() && value == 1
}

unsafe fn draw(window: HWND, look: &Look) -> windows::core::Result<()> {
    unsafe {
        let canvas = CreateCompatibleDC(None);
        let scaled = |value: i32| value * look.dpi / 96;
        let font = CreateFontW(
            -scaled(FONT),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            w!("Segoe UI"),
        );
        let old_font = SelectObject(canvas, font.into());
        let result = paint(window, look, canvas, scaled(PADDING));
        SelectObject(canvas, old_font);
        DeleteObject(font.into()).ok().ok();
        DeleteDC(canvas).ok().ok();
        result
    }
}

unsafe fn paint(window: HWND, look: &Look, canvas: HDC, padding: i32) -> windows::core::Result<()> {
    unsafe {
        let mut lines = look.text.each_ref().map(|line| line.encode_utf16().collect::<Vec<u16>>());
        let sizes = lines.each_mut().map(|line| {
            let mut area = RECT::default();
            DrawTextW(canvas, line, &mut area, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
            (area.right, area.bottom)
        });
        let width = sizes[0].0.max(sizes[1].0) + 2 * padding;
        let line_height = sizes[0].1;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -look.height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bitmap = CreateDIBSection(Some(canvas), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let old = SelectObject(canvas, bitmap.into());
        SetBkMode(canvas, TRANSPARENT);
        SetTextColor(canvas, COLORREF(0x00FF_FFFF));
        let mut top = (look.height - 2 * line_height) / 2;
        for line in &mut lines {
            let mut area = RECT { left: 0, top, right: width - padding, bottom: top + line_height };
            DrawTextW(canvas, line, &mut area, DT_RIGHT | DT_SINGLELINE | DT_NOPREFIX);
            top += line_height;
        }
        GdiFlush().ok().ok();
        let count = (width * look.height) as usize;
        let scaled = |value: i32| value * look.dpi / 96;
        let (inset, radius) = (scaled(INSET), scaled(RADIUS));
        for (index, pixel) in std::slice::from_raw_parts_mut(bits.cast::<u32>(), count).iter_mut().enumerate()
        {
            let (x, y) = (index as i32 % width, index as i32 / width - inset);
            let lit = is_inside(x, y, width, look.height - 2 * inset, radius);
            *pixel = tint(*pixel, look.light, if lit { look.glow } else { 0 });
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        let size = SIZE { cx: width, cy: look.height };
        let place = SWP_NOACTIVATE | SWP_NOZORDER;
        SetWindowPos(window, None, look.right - width, 0, width, look.height, place)?;
        let result = UpdateLayeredWindow(
            window,
            None,
            None,
            Some(&size),
            Some(canvas),
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        SelectObject(canvas, old);
        DeleteObject(bitmap.into()).ok().ok();
        result
    }
}

/// GDI tidak menulis transparansi, jadi terang huruf putih di atas hitam dipakai sebagai gantinya.
/// Bagian kosong tetap sedikit terlihat, karena piksel yang sepenuhnya bening tidak menerima klik.
fn tint(pixel: u32, light: bool, glow: u32) -> u32 {
    let text = pixel & 0xFF;
    let cover = (text + glow * (255 - text) / 255).max(1);
    let shade = if light { 0 } else { cover };
    cover << 24 | shade << 16 | shade << 8 | shade
}

/// Apakah titik ini berada di dalam persegi bersudut lengkung.
fn is_inside(x: i32, y: i32, width: i32, height: i32, radius: i32) -> bool {
    if x < 0 || y < 0 || x >= width || y >= height {
        return false;
    }
    let over = |at: i32, length: i32| (radius - at).max(at - (length - 1 - radius)).max(0);
    let (dx, dy) = (over(x, width), over(y, height));
    dx * dx + dy * dy <= radius * radius
}

#[cfg(test)]
mod tests {
    use super::{HOVERED, is_inside, step, tint};

    #[test]
    fn text_follows_the_theme_and_empty_space_still_takes_clicks() {
        assert_eq!(tint(0x00FF_FFFF, false, 0), 0xFFFF_FFFF);
        assert_eq!(tint(0x00FF_FFFF, true, HOVERED), 0xFF00_0000);
        assert_eq!(tint(0, true, 0) >> 24, 1);
        assert_eq!(tint(0, false, HOVERED) >> 24, HOVERED);
    }

    #[test]
    fn the_highlight_has_round_corners_and_stops_at_its_goal() {
        assert!(!is_inside(0, 0, 40, 20, 4) && is_inside(4, 0, 40, 20, 4) && is_inside(20, 19, 40, 20, 4));
        assert!(!is_inside(39, 19, 40, 20, 4) && !is_inside(5, 20, 40, 20, 4));
        assert_eq!((step(0, 24), step(22, 24), step(3, 0)), (5, 24, 0));
    }
}
