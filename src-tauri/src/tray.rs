//! Ikon di system tray.

use std::sync::Mutex;

use rusqlite::{Connection, Result};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};

use crate::accounts::checker::Request;
use crate::accounts::view;
use crate::db::settings;
use crate::glance;
use crate::notify::{is_current, tool_name};
use crate::paths::now_ms;
use crate::preview;
use crate::state::{AppState, Destination, NAVIGATE};

pub const ID: &str = "tray";
pub const MAIN: &str = "main";
type WindowBuilder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;
/// Klik ganda di ikon tidak boleh membuat dua jendela sebelum yang pertama terdaftar.
static OPENING: Mutex<()> = Mutex::new(());

pub fn create(app: &AppHandle, language: &str) -> tauri::Result<()> {
    let menu = menu(app, language)?;
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("Tokki")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
            "preview" => preview::toggle(app, None),
            "check" => {
                app.state::<AppState>().check.send(Request::All).ok();
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                // Di menu bar macOS, mengeklik ikon lazimnya membuka ringkasan.
                if cfg!(target_os = "macos") {
                    preview::toggle(tray.app_handle(), None);
                } else {
                    show(tray.app_handle());
                }
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn menu(app: &AppHandle, language: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let labels = if language == "en" {
        ["Open Tokki", "Quick look", "Check all accounts", "Quit"]
    } else {
        ["Buka Tokki", "Lihat sekilas", "Cek semua akun", "Keluar"]
    };
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", labels[0], true, None::<&str>)?,
            &MenuItem::with_id(app, "preview", labels[1], true, None::<&str>)?,
            &MenuItem::with_id(app, "check", labels[2], true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", labels[3], true, None::<&str>)?,
        ],
    )
}

pub fn set_language(app: &AppHandle, language: &str) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(ID) {
        tray.set_menu(Some(menu(app, language)?))?;
    }
    Ok(())
}

/// Jendela hanya ada selama terlihat. Mesin webview memakai sekitar 190 MB, sedangkan pemantauan di tray
/// tidak membutuhkannya.
pub fn show(app: &AppHandle) {
    open(app, true);
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MainWindow {
    Closed,
    Hidden,
    Minimized,
    Visible,
}

/// Jendela utama digambar langsung di Windows, dan berupa webview di sistem lain.
pub fn main_window(app: &AppHandle) -> MainWindow {
    #[cfg(windows)]
    if let Some(native) = crate::native::app::window::status() {
        return native;
    }
    let Some(window) = app.get_webview_window(MAIN) else { return MainWindow::Closed };
    if window.is_minimized().unwrap_or(false) {
        MainWindow::Minimized
    } else if window.is_visible().unwrap_or(false) {
        MainWindow::Visible
    } else {
        MainWindow::Hidden
    }
}

pub fn is_main_open(app: &AppHandle) -> bool {
    main_window(app) != MainWindow::Closed
}

/// Membuka jendela utama langsung di tampilan tertentu.
pub fn go(app: &AppHandle, destination: Destination) {
    *app.state::<AppState>().destination.lock().unwrap() = Some(destination);
    show(app);
    app.emit(NAVIGATE, ()).ok();
}

pub fn open(app: &AppHandle, visible: bool) {
    #[cfg(windows)]
    if !wants_web() {
        return crate::native::app::window::open(app, visible);
    }
    let app = app.clone();
    // Membuat jendela dari dalam penangan peristiwa bisa mengunci Windows, jadi dikerjakan di thread lain.
    std::thread::spawn(move || {
        let _turn = OPENING.lock().unwrap();
        if let Some(window) = app.get_webview_window(MAIN) {
            if visible {
                window.show().ok();
                window.unminimize().ok();
                window.set_focus().ok();
            }
            return;
        }
        let Some(config) = app.config().app.windows.first() else { return };
        let window = WebviewWindowBuilder::from_config(&app, config).and_then(|builder| {
            title_bar(builder)
                .on_page_load(move |window, page| {
                    // Ditampilkan setelah halaman siap agar tidak berkedip putih.
                    if visible && matches!(page.event(), PageLoadEvent::Finished) {
                        window.show().ok();
                        window.set_focus().ok();
                    }
                })
                .build()
        });
        if let Err(error) = window {
            eprintln!("jendela gagal dibuka: {error}");
        }
    });
}

/// `TOKKI_TEST_WINDOW=web` membuka antarmuka web di Windows, untuk menguji versi macOS dan Linux.
#[cfg(windows)]
pub fn wants_web() -> bool {
    std::env::var_os("TOKKI_TEST_WINDOW").is_some_and(|value| value == "web")
}

/// Navigasi Tokki sekaligus menjadi bilah judulnya. Di Linux, bilah judul setiap desktop berbeda, jadi dibiarkan.
fn title_bar(builder: WindowBuilder<'_>) -> WindowBuilder<'_> {
    #[cfg(target_os = "macos")]
    let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
    builder
}

/// Menampilkan jatah tertinggi dari setiap akun yang sedang dipakai.
pub fn refresh(app: &AppHandle, conn: &Connection) -> Result<()> {
    let now = now_ms();
    let unit = if settings::load(conn)?.language == "en" { "used" } else { "terpakai" };
    let mut lines = vec!["Tokki".to_owned()];
    for account in view::list(conn)?.iter().filter(|account| account.active) {
        let current = account.limits.iter().filter(|limit| is_current(limit, now));
        if let Some(used) = current.map(|limit| limit.used).reduce(f64::max) {
            lines.push(format!("{}: {used:.0}% {unit}", tool_name(account.tool)));
        }
    }
    if let Some(tray) = app.tray_by_id(ID) {
        tray.set_tooltip(Some(lines.join("\n"))).ok();
    }
    #[cfg(windows)]
    crate::native::window::refresh(app);
    glance::refresh(app, conn)
}
