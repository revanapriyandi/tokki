//! Maskot di atas desktop: jendela kecil transparan yang muncul saat Tokki diperkecil.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::companion;
use crate::db;
use crate::db::settings::{self, Settings};
use crate::paths::data_dir;
use crate::state::{AppState, MASCOT_CHANGED, SETTINGS_CHANGED};
use crate::tray::{self, MainWindow};

pub const LABEL: &str = "mascot";
const POSITION: &str = "mascotPosition";
pub const MARGIN: i32 = 24;
pub const BUBBLE: (f64, f64) = (300.0, 420.0);
/// Tinggi maskot dibanding lebarnya.
pub const RATIO: f64 = 1.265;
/// Bagian bawah jendela di bawah telapaknya, yang hanya berisi bayangan.
const SOLE: f64 = 0.1;
/// Percepatan jatuh dalam piksel logis per detik kuadrat.
const GRAVITY: f64 = 2600.0;
const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Titik tengah bawah maskot di layar, supaya ia tetap di tempat saat gelembung dibuka.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Anchor {
    pub x: i32,
    pub y: i32,
}

#[derive(Default)]
pub struct Mascot {
    open: Mutex<bool>,
    /// Disembunyikan pengguna sampai Tokki dibuka lagi.
    dismissed: Mutex<bool>,
    walking: AtomicBool,
    shown: AtomicBool,
}

pub fn width(settings: &Settings) -> f64 {
    match settings.mascot_size.as_str() {
        "small" => 110.0,
        "large" => 220.0,
        _ => 160.0,
    }
}

fn wanted(app: &AppHandle, settings: &Settings) -> bool {
    let main = tray::main_window(app);
    let (closed, minimized) = (main == MainWindow::Closed, main == MainWindow::Minimized);
    let visible = main == MainWindow::Visible;
    // Maskot yang selalu tampil tetap tersembunyi sampai dipanggil lagi dari menu tray.
    if visible && settings.mascot != "always" {
        *app.state::<Mascot>().dismissed.lock().unwrap() = false;
    }
    match settings.mascot.as_str() {
        "always" => true,
        "minimized" => minimized,
        "hidden" => !visible && (!closed || settings.close_to_tray),
        _ => false,
    }
}

/// Menyamakan maskot dengan keadaan jendela utama dan pengaturan.
pub fn sync(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Ok(settings) = load(&app) else { return };
        let show = is_shown(&app, &settings);
        // Tulisan di menu tray ikut berubah.
        if app.state::<Mascot>().shown.swap(show, Ordering::Relaxed) != show {
            refresh_tray(&app);
            app.emit(MASCOT_CHANGED, ()).ok();
        }
        #[cfg(windows)]
        if !tray::wants_web() {
            use crate::native::mascot::window;
            return if show { window::show(&app) } else { window::hide() };
        }
        match (app.get_webview_window(LABEL), show) {
            (Some(window), true) => place(&window, &settings),
            (Some(window), false) => {
                *app.state::<Mascot>().open.lock().unwrap() = false;
                window.destroy().ok();
            }
            (None, true) => create(&app, &settings),
            (None, false) => {}
        }
    });
}

pub fn is_shown(app: &AppHandle, settings: &Settings) -> bool {
    // Urutannya penting: `wanted` lebih dulu melupakan maskot yang disembunyikan sementara.
    wanted(app, settings) && !*app.state::<Mascot>().dismissed.lock().unwrap()
}

/// Dikerjakan di thread lain, karena mengganti menu menunggu thread utama.
fn refresh_tray(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let done = db::open(&app.state::<AppState>().database).and_then(|conn| tray::refresh(&app, &conn));
        if let Err(error) = done {
            eprintln!("tray gagal diperbarui: {error}");
        }
    });
}

fn load(app: &AppHandle) -> rusqlite::Result<Settings> {
    settings::load(&db::open(&app.state::<AppState>().database)?)
}

fn create(app: &AppHandle, settings: &Settings) {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("mascot.html".into()))
        .title("Tokki")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build();
    match window {
        Ok(window) => place(&window, settings),
        Err(error) => eprintln!("maskot gagal dibuka: {error}"),
    }
}

fn place(window: &WebviewWindow, settings: &Settings) {
    let app = window.app_handle();
    let Some(anchor) = anchor(window) else { return };
    let monitor = monitor_at(window, anchor);
    let scale = monitor.as_ref().map_or(1.0, Monitor::scale_factor);
    let width = width(settings);
    let (mut wide, mut high) = (width, width * RATIO);
    if *app.state::<Mascot>().open.lock().unwrap() {
        wide = wide.max(BUBBLE.0);
        high += BUBBLE.1;
    }
    let size = PhysicalSize::new((wide * scale).round() as i32, (high * scale).round() as i32);
    let mut position = PhysicalPosition::new(anchor.x - size.width / 2, anchor.y - size.height);
    if let Some(monitor) = monitor {
        let area = monitor.work_area();
        let limit = |value: i32, start: i32, length: u32, own: i32| {
            value.clamp(start, (start + length as i32 - own).max(start))
        };
        position.x = limit(position.x, area.position.x, area.size.width, size.width);
        let sole = if settings.mascot_desk { (width * RATIO * SOLE * scale) as i32 } else { 0 };
        position.y = limit(position.y, area.position.y, area.size.height, size.height - sole);
    }
    window.set_size(PhysicalSize::new(size.width as u32, size.height as u32)).ok();
    window.set_position(position).ok();
}

/// Tempat terakhir maskot berdiri, bila pernah dipindah.
pub fn saved_anchor(app: &AppHandle) -> Option<Anchor> {
    let conn = db::open(&app.state::<AppState>().database).ok()?;
    serde_json::from_str(&settings::read_value(&conn, POSITION).ok()??).ok()
}

pub fn save_anchor(app: &AppHandle, anchor: Anchor) {
    let saved = db::open(&app.state::<AppState>().database).and_then(|conn| {
        let text = serde_json::json!({ "x": anchor.x, "y": anchor.y }).to_string();
        settings::write_value(&conn, POSITION, &text)
    });
    if let Err(error) = saved {
        eprintln!("letak maskot gagal disimpan: {error}");
    }
}

fn anchor(window: &WebviewWindow) -> Option<Anchor> {
    if let Some(anchor) = saved_anchor(window.app_handle())
        && monitor_at(window, anchor).is_some()
    {
        return Some(anchor);
    }
    // Belum pernah dipindah, atau monitornya sudah dilepas: pojok kanan bawah.
    let monitor = window.primary_monitor().ok()??;
    let area = monitor.work_area();
    let half = (BUBBLE.0 / 2.0 * monitor.scale_factor()) as i32;
    Some(Anchor {
        x: area.position.x + area.size.width as i32 - half - MARGIN,
        y: area.position.y + area.size.height as i32 - MARGIN / 2,
    })
}

fn monitor_at(window: &WebviewWindow, anchor: Anchor) -> Option<Monitor> {
    // Titik jangkar ada di tepi bawah, jadi yang dicari adalah titik sedikit di atasnya.
    window.monitor_from_point(f64::from(anchor.x), f64::from(anchor.y - 64)).ok().flatten()
}

fn mascot_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(LABEL).ok_or_else(|| "maskot tidak terbuka".into())
}

/// Dipanggil setelah gambar pertama siap agar jendela kosong tidak sempat terlihat.
#[tauri::command(async)]
pub fn mascot_ready(app: AppHandle) -> Result<(), String> {
    mascot_window(&app)?.show().map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn mascot_open(app: AppHandle, open: bool) -> Result<(), String> {
    mascot_stop(app.clone());
    *app.state::<Mascot>().open.lock().unwrap() = open;
    place(&mascot_window(&app)?, &load(&app).map_err(|error| error.to_string())?);
    Ok(())
}

#[tauri::command]
pub fn mascot_drag(app: AppHandle) -> Result<(), String> {
    mascot_stop(app.clone());
    mascot_window(&app)?.start_dragging().map_err(|error| error.to_string())
}

const STEP: Duration = Duration::from_millis(16);
/// Jalan yang lebih pendek dari ini tampak seperti tersentak.
const SHORTEST_WALK: f64 = 40.0;

/// Berjalan mendatar sejauh `distance` piksel logis dengan laju `speed` per detik. Mengembalikan salah bila tepi layar terlalu dekat.
#[tauri::command(async)]
pub fn mascot_walk(app: AppHandle, distance: f64, speed: f64) -> Result<bool, String> {
    let window = mascot_window(&app)?;
    let state = app.state::<Mascot>();
    let (Ok(start), Ok(size), Ok(Some(monitor))) =
        (window.outer_position(), window.outer_size(), window.current_monitor())
    else {
        return Ok(false);
    };
    let (scale, area) = (monitor.scale_factor(), monitor.work_area());
    let (left, right) = (
        f64::from(area.position.x),
        f64::from(area.position.x) + f64::from(area.size.width) - f64::from(size.width),
    );
    let from = f64::from(start.x);
    let to = (from + distance * scale).clamp(left, right.max(left));
    if *state.open.lock().unwrap() || !distance.is_finite() || (to - from).abs() < SHORTEST_WALK * scale {
        return Ok(false);
    }
    state.walking.store(true, Ordering::Relaxed);
    let speed = if speed.is_finite() { speed.clamp(10.0, 400.0) } else { 62.0 };
    let step = speed * scale * STEP.as_secs_f64() * (to - from).signum();
    let steps = ((to - from) / step).ceil() as u32;
    for index in 1..=steps {
        // Berhenti saat disentuh, dibuka, atau jendelanya sudah ditutup.
        if !state.walking.load(Ordering::Relaxed) {
            break;
        }
        let x = if index == steps { to } else { from + step * f64::from(index) };
        if window.set_position(PhysicalPosition::new(x.round() as i32, start.y)).is_err() {
            break;
        }
        std::thread::sleep(STEP);
    }
    state.walking.store(false, Ordering::Relaxed);
    Ok(true)
}

/// Pesan pengguna untuk AI. Kesalahannya dikirim sebagai kode yang diterjemahkan antarmuka.
#[tauri::command(async)]
pub fn mascot_ask(app: AppHandle, message: String) -> Result<String, String> {
    let conn = db::open(&app.state::<AppState>().database).map_err(|_| "aiFailed")?;
    Ok(companion::ask(&conn, &message)?.say)
}

/// Jatuh sampai telapaknya di tepi bawah layar. Letak jendela aplikasi lain hanya dibaca di versi Windows.
#[tauri::command(async)]
pub fn mascot_fall(app: AppHandle) -> Result<(), String> {
    let window = mascot_window(&app)?;
    let (Ok(start), Ok(size), Ok(Some(monitor))) =
        (window.outer_position(), window.outer_size(), window.current_monitor())
    else {
        return Ok(());
    };
    let (scale, area) = (monitor.scale_factor(), monitor.work_area());
    let high = f64::from(size.height);
    let floor = f64::from(area.position.y) + f64::from(area.size.height) - high * (1.0 - SOLE);
    let (mut y, mut speed) = (f64::from(start.y), 0.0);
    while y < floor {
        speed += GRAVITY * scale * STEP.as_secs_f64();
        y = (y + speed * STEP.as_secs_f64()).min(floor);
        if window.set_position(PhysicalPosition::new(start.x, y.round() as i32)).is_err() {
            break;
        }
        std::thread::sleep(STEP);
    }
    Ok(())
}

#[tauri::command]
pub fn mascot_stop(app: AppHandle) {
    app.state::<Mascot>().walking.store(false, Ordering::Relaxed);
}

/// Menyimpan tempat baru setelah digeser.
#[tauri::command(async)]
pub fn mascot_moved(app: AppHandle) -> Result<(), String> {
    let window = mascot_window(&app)?;
    let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) else { return Ok(()) };
    save_anchor(&app, Anchor { x: position.x + size.width as i32 / 2, y: position.y + size.height as i32 });
    Ok(())
}

#[tauri::command]
pub fn mascot_dismiss(app: AppHandle) {
    dismiss(&app, true);
}

/// Keadaan terakhir di layar, menurut `sync`.
#[cfg(windows)]
pub fn is_open(app: &AppHandle) -> bool {
    app.state::<Mascot>().shown.load(Ordering::Relaxed)
}

/// Menyembunyikan maskot, atau menampilkannya sekarang juga.
pub fn toggle(app: &AppHandle) {
    let Ok(settings) = load(app) else { return };
    if is_shown(app, &settings) { dismiss(app, true) } else { show_now(app) }
}

/// Bila aturannya belum mengizinkan, misalnya karena jendelanya sedang terbuka, maskotnya menjadi selalu tampil.
pub fn show_now(app: &AppHandle) {
    let Ok(mut settings) = load(app) else { return };
    *app.state::<Mascot>().dismissed.lock().unwrap() = false;
    if !wanted(app, &settings) {
        settings.mascot = "always".into();
        let saved =
            db::open(&app.state::<AppState>().database).and_then(|conn| settings::save(&conn, &settings));
        if let Err(error) = saved {
            eprintln!("pilihan maskot gagal disimpan: {error}");
        }
        app.emit(SETTINGS_CHANGED, ()).ok();
    }
    sync(app);
}

/// Tombol di Pengaturan.
#[tauri::command(async)]
pub fn mascot_show(app: AppHandle) {
    show_now(&app);
}

#[tauri::command]
pub fn mascot_toggle(app: AppHandle) {
    toggle(&app);
}

fn dismiss(app: &AppHandle, dismissed: bool) {
    *app.state::<Mascot>().dismissed.lock().unwrap() = dismissed;
    sync(app);
}

/// Maskot kembali ke pojok kanan bawah layar utama.
pub fn reset_place(app: &AppHandle) {
    let cleared = db::open(&app.state::<AppState>().database)
        .and_then(|conn| conn.execute("DELETE FROM kv WHERE key = ?1", [POSITION]));
    if let Err(error) = cleared {
        eprintln!("letak maskot gagal dihapus: {error}");
    }
    #[cfg(windows)]
    crate::native::mascot::window::hide();
    sync(app);
}

#[tauri::command]
pub fn show_main(app: AppHandle) {
    tray::show(&app);
}

/// Arah kursor dari maskot, masing-masing antara -1 dan 1.
#[tauri::command(async)]
pub fn mascot_look(app: AppHandle) -> Option<(f64, f64)> {
    let window = app.get_webview_window(LABEL)?;
    let cursor = app.cursor_position().ok()?;
    let (position, size) = (window.outer_position().ok()?, window.outer_size().ok()?);
    let reach = 500.0 * window.scale_factor().ok()?;
    let x = cursor.x - f64::from(position.x) - f64::from(size.width) / 2.0;
    let y = cursor.y - f64::from(position.y) - f64::from(size.height) * 0.7;
    Some(((x / reach).clamp(-1.0, 1.0), (y / reach).clamp(-1.0, 1.0)))
}

pub fn image_path() -> PathBuf {
    data_dir().join("mascot.png")
}

/// Gambar yang sudah diolah antarmuka, dikirim sebagai PNG dalam base64.
#[tauri::command(async)]
pub fn save_mascot_image(data: String) -> Result<(), String> {
    store_image(&decode_png(&data)?).map_err(Into::into)
}

/// Menyimpan PNG yang sudah diolah.
pub fn store_image(png: &[u8]) -> Result<(), &'static str> {
    if png.len() > MAX_IMAGE_BYTES {
        return Err("imageTooLarge");
    }
    fs::write(image_path(), png).map_err(|_| "imageInvalid")
}

#[tauri::command(async)]
pub fn mascot_image() -> Option<String> {
    Some(format!("data:image/png;base64,{}", STANDARD.encode(fs::read(image_path()).ok()?)))
}

pub fn decode_png(data: &str) -> Result<Vec<u8>, String> {
    if data.len() > MAX_IMAGE_BYTES * 4 / 3 {
        return Err("imageTooLarge".into());
    }
    let bytes = STANDARD.decode(data).map_err(|_| "imageInvalid")?;
    if bytes.starts_with(PNG) { Ok(bytes) } else { Err("imageInvalid".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_small_png_files_are_stored() {
        assert!(decode_png(&STANDARD.encode(PNG)).is_ok());
        assert!(decode_png(&STANDARD.encode(b"<svg onload=alert(1)>")).is_err());
        assert!(decode_png("bukan base64!").is_err());
        assert!(decode_png(&"A".repeat(MAX_IMAGE_BYTES * 2)).is_err());
    }
}
