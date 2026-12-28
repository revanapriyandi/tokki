//! Meteran: pemakaian, limit, dan koneksi akun AI di laptop.

mod accounts;
mod commands;
mod db;
mod network;
mod notify;
mod paths;
mod scanner;
mod sources;
mod state;
mod tools;
mod tray;
mod usage;

use std::sync::{Mutex, mpsc};
use std::thread;

use tauri::{App, Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use state::AppState;

/// Diberikan oleh autostart agar aplikasi mulai diam-diam di tray.
const HIDDEN_FLAG: &str = "--hidden";

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| tray::show(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_FLAG])))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::usage_summary,
            commands::export_csv,
            commands::list_accounts,
            commands::list_connections,
            commands::check_account,
            commands::set_auto_check,
            commands::decide_accounts,
            commands::connect_login,
            commands::connect_file,
            commands::connect_key,
            commands::disconnect_account,
            commands::rescan,
            commands::scan_progress,
            commands::get_settings,
            commands::save_settings,
            commands::get_autostart,
            commands::set_autostart,
        ])
        .setup(setup)
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && closes_to_tray(window.app_handle())
            {
                api.prevent_close();
                window.hide().ok();
            }
        })
        .run(tauri::generate_context!())
        .expect("Meteran gagal dijalankan");
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let folder = paths::data_dir();
    std::fs::create_dir_all(&folder)?;
    let database = folder.join("meteran.db");
    db::migrate(&database)?;
    let settings = db::settings::load(&db::open(&database)?)?;

    let (rescan, scan_requests) = mpsc::channel();
    let (check, check_requests) = mpsc::channel();
    app.manage(AppState { database: database.clone(), progress: Mutex::default(), rescan, check });
    tray::create(app.handle(), &settings.language)?;

    let (handle, path) = (app.handle().clone(), database.clone());
    thread::spawn(move || scanner::run(&handle, &path, &scan_requests));
    let handle = app.handle().clone();
    thread::spawn(move || accounts::checker::run(&handle, &database, &check_requests));

    if !std::env::args().any(|argument| argument == HIDDEN_FLAG) {
        tray::show(app.handle());
    }
    Ok(())
}

fn closes_to_tray(app: &tauri::AppHandle) -> bool {
    let path = &app.state::<AppState>().database;
    db::open(path).and_then(|conn| db::settings::load(&conn)).is_ok_and(|settings| settings.close_to_tray)
}
