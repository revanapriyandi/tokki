//! Ikon di system tray.

use std::sync::Mutex;

use rusqlite::{Connection, Result};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

use crate::accounts::checker::Request;
use crate::accounts::view;
use crate::db::{self, settings};
use crate::glance;
use crate::notify::{is_current, tool_name};
use crate::paths::now_ms;
use crate::preview;
use crate::state::{AppState, Destination, NAVIGATE};
use crate::tray_menu::{self, Facts, Line};
use crate::usage::live;
use crate::{commands, mascot, update};

pub const ID: &str = "tray";
pub const MAIN: &str = "main";
type WindowBuilder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;
/// Klik ganda di ikon tidak boleh membuat dua jendela sebelum yang pertama terdaftar.
static OPENING: Mutex<()> = Mutex::new(());

/// Menu yang sedang terpasang. Disusun ulang hanya bila isinya berubah, supaya menu yang terbuka tidak terganggu.
static SHOWN: Mutex<Vec<Line>> = Mutex::new(Vec::new());

pub fn create(app: &AppHandle, language: &str) -> tauri::Result<()> {
    let lines = tray_menu::lines(&Facts { english: language == "en", ..Default::default() });
    let menu = menu(app, &lines)?;
    *SHOWN.lock().unwrap() = lines;
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("Tokki")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| act(app, event.id.as_ref()))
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

fn act(app: &AppHandle, action: &str) {
    let to = |view: &str| Destination { view: view.into(), tool: None, day: None };
    match action {
        "open" => show(app),
        "preview" => preview::toggle(app, None),
        "place" => reset_places(app),
        "mascot" => mascot::toggle(app),
        "taskbar" => toggle_taskbar(app),
        "check" => drop(app.state::<AppState>().check.send(Request::All)),
        "rescan" => drop(app.state::<AppState>().rescan.send(())),
        "settings" => go(app, to("settings")),
        "updates" => go(app, to("updates")),
        "connect" => go(app, to("connections")),
        // Di luar Windows, versi baru diunduh dari halaman rilisnya.
        "update" if cfg!(windows) => go(app, to("update")),
        "update" => drop(app.opener().open_url(update::PAGE, None::<&str>)),
        "restart" => app.request_restart(),
        "quit" => app.exit(0),
        _ => {}
    }
}

/// Dikerjakan di thread lain, karena menyusun ulang menu menunggu thread utama.
fn toggle_taskbar(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let settings = db::open(&state.database).and_then(|conn| settings::load(&conn));
        let saved = settings.map_err(|error| error.to_string()).and_then(|mut settings| {
            settings.taskbar = !settings.taskbar;
            commands::save_settings(app.clone(), app.state(), settings)
        });
        if let Err(error) = saved {
            eprintln!("pilihan taskbar gagal disimpan: {error}");
        }
    });
}

/// Mengembalikan jendela dan maskot yang tersesat, misalnya setelah monitornya dilepas.
fn reset_places(app: &AppHandle) {
    mascot::reset_place(app);
    show(app);
    #[cfg(windows)]
    if !wants_web() {
        return crate::native::app::window::reset_place();
    }
    if let Some(window) = app.get_webview_window(MAIN) {
        window.center().ok();
    }
}

fn menu(app: &AppHandle, lines: &[Line]) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    for line in lines {
        match line {
            Line::Action(id, label) => {
                menu.append(&MenuItem::with_id(app, *id, label, true, None::<&str>)?)?;
            }
            Line::Note(text) => menu.append(&MenuItem::new(app, text, false, None::<&str>)?)?,
            Line::Split => menu.append(&PredefinedMenuItem::separator(app)?)?,
        }
    }
    Ok(menu)
}

fn refresh_menu(app: &AppHandle, facts: &Facts) -> tauri::Result<()> {
    let lines = tray_menu::lines(facts);
    let mut shown = SHOWN.lock().unwrap();
    if *shown != lines
        && let Some(tray) = app.tray_by_id(ID)
    {
        tray.set_menu(Some(menu(app, &lines)?))?;
        *shown = lines;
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
    let settings = settings::load(conn)?;
    let english = settings.language == "en";
    let unit = if english { "used" } else { "terpakai" };
    let accounts = view::list(conn)?;
    let version = update::available(conn)?;
    let taskbar = Some(settings.taskbar);
    let mascot_hidden = Some(!mascot::is_shown(app, &settings));
    let live = live::tools(conn, now)?.into_iter().map(|one| one.tool).collect();
    let facts = Facts { accounts: &accounts, live, version, mascot_hidden, taskbar, english, now };
    if let Err(error) = refresh_menu(app, &facts) {
        eprintln!("menu tray gagal disusun: {error}");
    }
    let mut lines = vec!["Tokki".to_owned()];
    for account in accounts.iter().filter(|account| account.active) {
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
