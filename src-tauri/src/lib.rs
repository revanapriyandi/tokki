//! Tokki: pemakaian, limit, dan koneksi akun AI di laptop.

mod accounts;
mod address;
mod commands;
mod companion;
mod context;
mod db;
mod glance;
mod level;
mod mascot;
#[cfg(windows)]
mod native;
mod network;
mod notify;
mod opening;
mod paths;
#[cfg(windows)]
mod permissions;
mod prayer;
mod preview;
mod reminder;
mod scanner;
mod sources;
mod state;
#[cfg(windows)]
mod store;
mod sync;
#[cfg(windows)]
mod taskbar;
mod tools;
mod tray;
mod tray_menu;
mod update;
mod usage;
mod weather;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::Duration;

use tauri::{App, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use state::AppState;

/// Diberikan oleh autostart agar aplikasi mulai diam-diam di tray.
pub const HIDDEN_FLAG: &str = "--hidden";

/// Membuat jendela tanpa menampilkannya, agar uji otomatis tidak mengganggu layar.
const TEST_WINDOW: &str = "TOKKI_TEST_WINDOW";

pub fn run() {
    #[cfg(windows)]
    if let Some(code) = native::stage::setup::run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        std::process::exit(code);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| tray::show(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_FLAG])))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::usage_summary,
            commands::month_cost,
            commands::project_costs,
            commands::compare_models,
            commands::session_detail,
            commands::forecasts,
            commands::live_tools,
            commands::context_report,
            commands::session_contexts,
            commands::search_memory,
            commands::read_memory,
            commands::reveal_memory,
            commands::open_view,
            commands::take_destination,
            opening::take_opening,
            commands::sync_status,
            commands::read_everything_again,
            commands::open_data_folder,
            commands::prices_updated_at,
            commands::refresh_prices,
            commands::price_list,
            commands::export_settings,
            commands::import_settings,
            commands::available_update,
            commands::open_release,
            commands::export_csv,
            commands::usage_calendar,
            commands::year_recap,
            commands::usage_replay,
            commands::mascot_level,
            commands::mascot_line,
            commands::mascot_gear,
            commands::prayer_times,
            commands::search_talks,
            commands::weekly_report,
            commands::save_report,
            mascot::mascot_ready,
            mascot::mascot_open,
            mascot::mascot_drag,
            mascot::mascot_moved,
            mascot::mascot_walk,
            mascot::mascot_fall,
            mascot::mascot_ask,
            mascot::mascot_stop,
            mascot::mascot_dismiss,
            mascot::mascot_show,
            mascot::mascot_toggle,
            mascot::mascot_look,
            mascot::mascot_image,
            mascot::save_mascot_image,
            mascot::show_main,
            preview::web::preview_fit,
            preview::web::preview_close,
            commands::list_accounts,
            commands::list_connections,
            commands::check_account,
            commands::set_auto_check,
            commands::decide_accounts,
            commands::connect_login,
            commands::login_code,
            commands::login_cancel,
            commands::switch_account,
            commands::connect_file,
            commands::connect_key,
            commands::github_code,
            commands::github_open,
            commands::github_wait,
            commands::github_cancel,
            commands::disconnect_account,
            commands::remove_account,
            commands::removed_accounts,
            commands::restore_accounts,
            commands::rescan,
            commands::scan_progress,
            commands::get_settings,
            commands::save_settings,
            commands::get_autostart,
            commands::set_autostart,
        ])
        .manage(mascot::Mascot::default())
        .manage(preview::web::Preview::default())
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("Tokki gagal dijalankan")
        .run(|app, event| match event {
            // `code` kosong berarti jendela terakhir ditutup, bukan perintah Keluar dari tray.
            RunEvent::ExitRequested { api, code: None, .. }
                if closes_to_tray(app) || tray::is_main_open(app) =>
            {
                api.prevent_exit();
            }
            // Memperkecil dan mengembalikan jendela sama-sama dilaporkan sebagai perubahan ukuran.
            RunEvent::WindowEvent {
                label,
                event: WindowEvent::Resized(_) | WindowEvent::Focused(_) | WindowEvent::Destroyed,
                ..
            } if label == tray::MAIN => {
                mascot::sync(app);
            }
            RunEvent::WindowEvent { label, event: WindowEvent::Focused(false), .. }
                if label == preview::web::LABEL =>
            {
                preview::web::blurred(app);
            }
            _ => {}
        });
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let folder = paths::data_dir();
    std::fs::create_dir_all(&folder)?;
    paths::keep_private(&folder)?;
    let database = folder.join("tokki.db");
    db::migrate(&database)?;
    let settings = db::settings::load(&db::open(&database)?)?;

    let (rescan, scan_requests) = mpsc::channel();
    let (check, check_requests) = mpsc::channel();
    app.manage(AppState {
        database: database.clone(),
        progress: Mutex::default(),
        rescan,
        check,
        github: Mutex::default(),
        login: Default::default(),
        destination: Mutex::default(),
    });
    tray::create(app.handle(), &settings.language)?;

    let (handle, path) = (app.handle().clone(), database.clone());
    keep_running(move || scanner::run(&handle, &path, &scan_requests));
    let handle = app.handle().clone();
    keep_running(move || accounts::checker::run(&handle, &database, &check_requests));

    let handle = app.handle().clone();
    keep_running(move || reminder::watch(&handle));

    let hidden = std::env::args().any(|argument| argument == HIDDEN_FLAG);
    #[cfg(windows)]
    let hidden = hidden || store::started_by_windows();
    if !hidden || std::env::var_os(TEST_WINDOW).is_some() {
        tray::open(app.handle(), !hidden);
    }
    if !hidden {
        opening::play(&settings);
    }
    if hidden {
        mascot::sync(app.handle());
    }
    Ok(())
}

pub fn closes_to_tray(app: &tauri::AppHandle) -> bool {
    let path = &app.state::<AppState>().database;
    db::open(path).and_then(|conn| db::settings::load(&conn)).is_ok_and(|settings| settings.close_to_tray)
}

/// Satu data yang tidak terduga tidak boleh menghentikan pemantauan sampai aplikasi dibuka ulang.
fn keep_running(work: impl Fn() + Send + 'static) {
    thread::spawn(move || {
        while catch_unwind(AssertUnwindSafe(&work)).is_err() {
            thread::sleep(Duration::from_secs(10));
        }
    });
}
