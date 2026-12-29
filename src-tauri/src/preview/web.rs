//! Pratinjau berbasis webview untuk macOS dan Linux, yang mesin webnya sudah menjadi bagian sistem.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use super::{Anchor, beside_icon, spot};

pub const LABEL: &str = "preview";
const WIDTH: f64 = 360.0;
/// Ruang di sekeliling isi untuk bayangannya, sekaligus jarak dari taskbar. Sepadan dengan `p-3` di `Preview.tsx`.
const GAP: f64 = 12.0;
/// Klik yang menutup pratinjau lewat hilangnya fokus tidak boleh langsung membukanya lagi.
const REOPEN: Duration = Duration::from_millis(400);
const CLOSING: &str = "preview-closing";
/// Sedikit lebih lama dari animasi menutup di `Preview.tsx`.
const CLOSE_ANIMATION: Duration = Duration::from_millis(140);
/// Windows bisa menolak memberi fokus, lalu langsung melaporkannya hilang. Itu bukan klik di luar.
const SETTLE: Duration = Duration::from_millis(400);

#[derive(Default)]
pub struct Preview {
    anchor: Mutex<Option<Anchor>>,
    closed: Mutex<Option<Instant>>,
    shown: Mutex<Option<Instant>>,
    /// Klik ganda tidak boleh membuat dua jendela sebelum yang pertama terdaftar.
    turn: Mutex<()>,
}

/// `anchor` kosong berarti di dekat ikon tray.
#[cfg_attr(windows, allow(dead_code, reason = "Windows memakai pratinjau native"))]
pub fn toggle(app: &AppHandle, anchor: Option<Anchor>) {
    let app = app.clone();
    // Sama seperti jendela utama: membuat jendela dari penangan peristiwa bisa mengunci Windows.
    std::thread::spawn(move || {
        let state = app.state::<Preview>();
        let _turn = state.turn.lock().unwrap();
        if app.get_webview_window(LABEL).is_some() {
            return close(&app);
        }
        if state.closed.lock().unwrap().is_some_and(|time| time.elapsed() < REOPEN) {
            return;
        }
        *state.anchor.lock().unwrap() = anchor.or_else(|| beside_icon(&app));
        let window = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App("preview.html".into()))
            .title("Tokki")
            .inner_size(WIDTH + 2.0 * GAP, 420.0)
            .transparent(true)
            .decorations(false)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .build();
        if let Err(error) = window {
            eprintln!("pratinjau gagal dibuka: {error}");
        }
    });
}

/// Jendela yang masih dimuat juga melaporkan kehilangan fokus, jadi hanya yang sudah tampil yang ditutup.
pub fn blurred(app: &AppHandle) {
    let shown = *app.state::<Preview>().shown.lock().unwrap();
    if shown.is_some_and(|time| time.elapsed() > SETTLE) {
        let app = app.clone();
        std::thread::spawn(move || {
            let state = app.state::<Preview>();
            let _turn = state.turn.lock().unwrap();
            close(&app);
        });
    }
}

/// Menunggu animasinya selesai, jadi tidak boleh dipanggil dari thread utama.
fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let state = app.state::<Preview>();
        *state.closed.lock().unwrap() = Some(Instant::now());
        if state.shown.lock().unwrap().take().is_some() {
            app.emit_to(LABEL, CLOSING, ()).ok();
            std::thread::sleep(CLOSE_ANIMATION);
        }
        window.destroy().ok();
    }
}

/// Dipanggil setiap kali isi pratinjau berubah tinggi. Jendelanya baru ditampilkan setelah pas.
/// Mengembalikan benar bila pratinjau terbuka ke atas, supaya arah animasinya sesuai.
#[tauri::command(async)]
pub fn preview_fit(app: AppHandle, height: f64) -> Result<bool, String> {
    let window = app.get_webview_window(LABEL).ok_or("pratinjau tidak terbuka")?;
    let anchor = *app.state::<Preview>().anchor.lock().unwrap();
    let monitor = anchor
        .and_then(|at| window.monitor_from_point(at.x, at.top).ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten())
        .ok_or("monitor tidak ditemukan")?;
    let (scale, area) = (monitor.scale_factor(), monitor.work_area());
    let start = (f64::from(area.position.x), f64::from(area.position.y));
    let space = (f64::from(area.size.width), f64::from(area.size.height));
    let end = start.1 + space.1;
    let at = anchor.unwrap_or(Anchor { x: start.0 + space.0, top: end, bottom: end });
    let size = ((WIDTH + 2.0 * GAP) * scale, ((height.max(1.0) + 2.0 * GAP) * scale).min(space.1));
    let (left, top, upward) = spot(at, start, space, size);
    window.set_size(PhysicalSize::new(size.0.round() as u32, size.1.round() as u32)).ok();
    window.set_position(PhysicalPosition::new(left.round() as i32, top.round() as i32)).ok();
    if !window.is_visible().unwrap_or(false) {
        window.show().map_err(|error| error.to_string())?;
        window.set_focus().ok();
        *app.state::<Preview>().shown.lock().unwrap() = Some(Instant::now());
    }
    Ok(upward)
}

#[tauri::command(async)]
pub fn preview_close(app: AppHandle) {
    let state = app.state::<Preview>();
    let _turn = state.turn.lock().unwrap();
    close(&app);
}
