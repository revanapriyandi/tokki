//! Ikon di system tray.

use rusqlite::{Connection, Result};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, WebviewWindowBuilder};

use crate::accounts::checker::Request;
use crate::accounts::view;
use crate::db::settings;
use crate::notify::{is_current, tool_name};
use crate::paths::now_ms;
use crate::state::AppState;

const ID: &str = "tray";
pub const MAIN: &str = "main";

pub fn create(app: &AppHandle, language: &str) -> tauri::Result<()> {
    let menu = menu(app, language)?;
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("Tokki")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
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
                show(tray.app_handle());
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
        ["Open Tokki", "Check all accounts", "Quit"]
    } else {
        ["Buka Tokki", "Cek semua akun", "Keluar"]
    };
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", labels[0], true, None::<&str>)?,
            &MenuItem::with_id(app, "check", labels[1], true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", labels[2], true, None::<&str>)?,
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

pub fn open(app: &AppHandle, visible: bool) {
    let app = app.clone();
    // Membuat jendela dari dalam penangan peristiwa bisa mengunci Windows, jadi dikerjakan di thread lain.
    std::thread::spawn(move || {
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
            builder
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
    Ok(())
}
