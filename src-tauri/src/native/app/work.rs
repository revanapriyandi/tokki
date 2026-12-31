//! Menjalankan `Command` di luar thread jendela. Semuanya memakai perintah yang sama dengan antarmuka web.

use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use super::connect::finish;
use super::mascot_image;
use super::model::{Change, Command, Dialog, Job, State, View};
use super::overview::report;
use crate::commands;
use crate::db::{self, settings};
use crate::permissions;
use crate::state::AppState;
use crate::{accounts, mascot, notify, update};

/// Simpanan pengaturan yang belum ditulis. Hanya yang terakhir yang perlu sampai ke database.
static UNSAVED: Mutex<Option<settings::Settings>> = Mutex::new(None);
/// Penulisan berurutan, supaya pilihan terakhir selalu menang.
static SAVING: Mutex<()> = Mutex::new(());

const VIEW_KEY: &str = "windowView";
const DAYS_KEY: &str = "windowDays";

/// Tampilan dan rentang dari pembukaan sebelumnya, beserta pengaturannya.
pub fn restore(app: &AppHandle, state: &mut State) {
    let Ok(conn) = db::open(&app.state::<AppState>().database) else { return };
    let read = |key: &str| settings::read_value(&conn, key).ok().flatten();
    state.settings = settings::load(&conn).ok().map(std::rc::Rc::new);
    state.view = read(VIEW_KEY).and_then(|name| View::named(&name)).unwrap_or(state.view);
    let days = read(DAYS_KEY).and_then(|text| text.parse().ok());
    state.days = days.filter(|days| super::model::RANGES.contains(days)).unwrap_or(state.days);
    state.updates.installed = update::is_installed();
}

/// `turn` menandai permintaan ringkasan, supaya jawaban lama tidak menimpa yang baru.
pub fn run(app: &AppHandle, command: Command, turn: u64, reply: impl Fn(Change) + Send + 'static) {
    if let Command::SaveSettings(settings) = &command {
        *UNSAVED.lock().unwrap() = Some((**settings).clone());
    }
    let app = app.clone();
    std::thread::spawn(move || execute(&app, command, turn, &reply));
}

fn execute(app: &AppHandle, command: Command, turn: u64, reply: &impl Fn(Change)) {
    let state = || app.state::<AppState>();
    match command {
        Command::LoadSummary(filter) => {
            let result = commands::usage_summary(state(), filter);
            reply(Box::new(move |state| {
                if state.turn != turn {
                    return;
                }
                state.loading = false;
                match result {
                    Ok(summary) => (state.summary, state.summary_error) = (Some(summary.into()), None),
                    Err(error) => state.summary_error = Some(error),
                }
            }));
        }
        Command::LoadAccounts => {
            let result = commands::list_accounts(state());
            let removed = commands::removed_accounts(state()).unwrap_or(0);
            reply(Box::new(move |state| {
                state.removed_accounts = removed;
                match result {
                    Ok(accounts) => (state.accounts, state.accounts_error) = (Some(accounts.into()), None),
                    Err(error) => state.accounts_error = Some(error),
                }
                state.offer_review();
            }));
        }
        Command::LoadConnections => {
            if let Ok(found) = commands::list_connections(state()) {
                reply(Box::new(move |state| state.connections = Some(found.into())));
            }
        }
        Command::LoadExtras => extras(app, reply),
        Command::LoadContext => {
            let result = commands::context_report(state());
            reply(Box::new(move |state| match result {
                Ok(report) => (state.context, state.context_error) = (Some(report.into()), None),
                Err(error) => state.context_error = Some(error),
            }));
        }
        Command::ReadMemory(path) => {
            let result = commands::read_memory(state(), path.clone());
            reply(Box::new(move |state| {
                // Pengguna bisa saja sudah membuka berkas lain.
                if let Some(open) = state.memory_open.as_mut().filter(|open| open.0 == path) {
                    open.1 = Some(result.map(Into::into));
                }
            }));
        }
        Command::SearchMemory(query) => {
            let hits = commands::search_memory(state(), query.clone()).unwrap_or_default();
            reply(Box::new(move |state| {
                // Pengguna bisa saja sudah mengetik huruf berikutnya.
                if state.memory_query == query {
                    state.memory_hits = (query, hits);
                }
            }));
        }
        Command::LoadReport(week) => {
            let result = commands::weekly_report(state(), week);
            reply(Box::new(move |state| {
                if state.report_week != week {
                    return;
                }
                match result {
                    Ok(report) => (state.report, state.report_error) = (Some(report.into()), None),
                    Err(error) => state.report_error = Some(error),
                }
            }));
        }
        Command::LoadCalendar => {
            if let Ok(found) = commands::usage_calendar(state()) {
                reply(Box::new(move |state| state.calendar = Some(found.into())));
            }
        }
        Command::LoadRecapYear => {
            let year = commands::year_recap(state()).ok().flatten().map(|recap| recap.year);
            reply(Box::new(move |state| state.recap_year = year));
        }
        Command::OpenRecap => {
            let language =
                commands::get_settings(state()).map_or(String::new(), |settings| settings.language);
            if let Ok(Some(recap)) = commands::year_recap(state()) {
                let app = app.clone();
                std::thread::spawn(move || crate::native::stage::story::tell(&app, recap, &language));
            }
        }
        Command::LoadReplay(filter) => {
            let found = commands::usage_replay(state(), filter.clone()).ok();
            reply(Box::new(move |state| {
                if let Some(slot) = state.replay.as_mut().filter(|slot| slot.0 == filter) {
                    slot.1 = found.map(Into::into);
                }
            }));
        }
        Command::SearchTalks(query) => {
            // Pencarian yang sudah digantikan tidak punya hasil, dan penggantinya yang akan menjawab.
            if let Ok(Some(found)) = commands::search_talks(state(), query.clone()) {
                reply(Box::new(move |state| {
                    (state.is_searching, state.talks) = (false, Some((query, found)));
                }));
            }
        }
        Command::LoadSession(session, tool) => {
            let result = commands::session_detail(state(), session.clone(), tool.clone());
            reply(Box::new(move |state| {
                if state.session_key() != Some((session, tool)) {
                    return;
                }
                match result {
                    Ok(detail) => (state.session, state.session_error) = (Some(detail.into()), None),
                    Err(error) => state.session_error = Some(error),
                }
            }));
        }
        Command::Compare(filter) => {
            let found = commands::compare_models(state(), filter.clone()).ok();
            reply(Box::new(move |state| {
                if state.compare_filter() == filter {
                    state.comparison = found.map(Into::into);
                }
            }));
        }
        Command::SaveReport(week) => {
            let error = save_report(app, week).err();
            reply(Box::new(move |state| state.report_error = error));
        }
        Command::RevealMemory(path) => drop(commands::reveal_memory(app.clone(), state(), path)),
        Command::LoadSync => {
            let status = commands::sync_status(state()).ok();
            reply(Box::new(move |state| state.sync = status.map(Into::into)));
        }
        Command::LoadPrices => {
            let updated = commands::prices_updated_at(state()).ok().flatten();
            let list = commands::price_list(state()).ok();
            reply(Box::new(move |state| {
                state.prices_at = updated;
                state.price_list = list.map(Into::into).or(state.price_list.take());
            }));
        }
        Command::LoadSettings => {
            let loaded = commands::get_settings(state());
            let picture = mascot_image::load(&mascot::image_path());
            reply(Box::new(move |state| {
                state.mascot_picture = picture.map(Into::into);
                if let (0, Ok(settings)) = (state.saving, loaded) {
                    state.settings = Some(settings.into());
                }
            }));
        }
        Command::LoadPermissions => {
            let known = permissions::read(app);
            reply(Box::new(move |state| state.permissions = Some(known)));
        }
        Command::SaveSettings(_) => {
            let _turn = SAVING.lock().unwrap();
            let latest = UNSAVED.lock().unwrap().take();
            let error =
                latest.and_then(|settings| commands::save_settings(app.clone(), state(), settings).err());
            reply(Box::new(move |state| {
                state.saving = state.saving.saturating_sub(1);
                state.settings_error = error;
            }));
        }
        Command::Remember(view, days) => {
            if let Ok(conn) = db::open(&state().database) {
                settings::write_value(&conn, VIEW_KEY, view.name()).ok();
                settings::write_value(&conn, DAYS_KEY, &days.to_string()).ok();
            }
        }
        Command::Rescan => drop(commands::rescan(state())),
        Command::SyncNow => {
            commands::rescan(state()).ok();
            let failed = commands::refresh_prices(app.clone(), state()).is_err();
            sync_done(app, failed, reply);
        }
        Command::ReadEverythingAgain => {
            let failed = commands::read_everything_again(state()).is_err();
            sync_done(app, failed, reply);
        }
        Command::RefreshPrices => {
            let changed = commands::refresh_prices(app.clone(), state()).ok();
            let updated = commands::prices_updated_at(state()).ok().flatten();
            let list = commands::price_list(state()).ok();
            reply(Box::new(move |state| {
                state.price_job = if changed.is_some() { Job::Idle } else { Job::Failed };
                (state.prices_changed, state.prices_at) = (changed, updated);
                state.price_list = list.map(Into::into).or(state.price_list.take());
            }));
        }
        Command::ExportSettings => {
            let result = commands::export_settings(app.clone(), state());
            reply(Box::new(move |state| {
                let words = super::super::words::Words::new(&state.settings().language);
                state.backup_note = match result {
                    Ok(None) => None,
                    Ok(Some(path)) => Some((words.fill("breakdown.exported", &[("path", &path)]), false)),
                    Err(error) => Some((words.fill("settings.saveFailed", &[("error", &error)]), true)),
                };
            }));
        }
        Command::ImportSettings => {
            let result = commands::import_settings(app.clone(), state());
            reply(Box::new(move |state| {
                let words = super::super::words::Words::new(&state.settings().language);
                state.backup_note = match result {
                    Ok(false) => None,
                    Ok(true) => Some((words.t("settings.imported").to_owned(), false)),
                    Err(_) => Some((words.t("settings.importFailed").to_owned(), true)),
                };
            }));
        }
        Command::OpenSource => {
            app.opener().open_url("https://github.com/revanapriyandi/tokki", None::<&str>).ok();
        }
        Command::ReportIssue => {
            app.opener().open_url("https://github.com/revanapriyandi/tokki/issues/new", None::<&str>).ok();
        }
        Command::OpenDataFolder => drop(commands::open_data_folder(app.clone(), state())),
        Command::Export(filter) => {
            let result = commands::export_csv(app.clone(), state(), filter);
            reply(Box::new(move |state| {
                let words = super::super::words::Words::new(&state.settings().language);
                state.exporting = false;
                state.export_message = match result {
                    Ok(path) => words.fill("breakdown.exported", &[("path", &path)]),
                    Err(error) => words.fill("app.failed", &[("error", &error)]),
                };
            }));
        }
        Command::Check(account) => drop(commands::check_account(state(), account)),
        Command::SetAutoCheck(account, on) => {
            drop(commands::set_auto_check(app.clone(), state(), account, on));
        }
        Command::Decide { allowed, declined } => {
            let result = commands::decide_accounts(app.clone(), state(), allowed, declined);
            reply(Box::new(move |state| match result {
                Ok(()) if state.dialog == Some(Dialog::Review) => state.open(None),
                Ok(()) => {}
                Err(error) => state.review_error = error,
            }));
        }
        Command::Login { tool, account } => {
            let result = commands::connect_login(app.clone(), state(), tool.clone(), account);
            if result.is_ok() {
                // Pengguna masih di browser, jadi hasilnya dibawa ke depan.
                crate::tray::show(app);
            }
            reply(Box::new(move |state| finish(state, &tool, result.map(|()| true))));
        }
        Command::LoginCode(code) => {
            let failed = commands::login_code(state(), code).is_err();
            reply(Box::new(move |state| state.attempt.code_failed = failed));
        }
        Command::LoginCancel => commands::login_cancel(state()),
        Command::File(tool) => {
            let result = commands::connect_file(app.clone(), state(), tool.clone());
            reply(Box::new(move |state| finish(state, &tool, result)));
        }
        Command::Key { tool, name, key, url } => {
            let result = commands::connect_key(app.clone(), state(), tool.clone(), name, key.0, url);
            reply(Box::new(move |state| finish(state, &tool, result.map(|()| true))));
        }
        Command::GithubStart => {
            let result = commands::github_code(state()).and_then(|code| {
                reply(Box::new(move |state| state.attempt.github = Some(code)));
                commands::github_wait(app.clone(), state())
            });
            reply(Box::new(move |state| finish(state, "copilot", result.map(|()| true))));
        }
        Command::GithubOpen => drop(commands::github_open(app.clone())),
        Command::GithubCancel => commands::github_cancel(state()),
        Command::Switch { tool, account } => {
            let result = commands::switch_account(app.clone(), state(), account);
            reply(Box::new(move |state| {
                let done = result.is_ok();
                finish(state, &tool, result.map(|()| true));
                if done && matches!(state.dialog, Some(Dialog::Switch(_))) {
                    state.open(None);
                }
            }));
        }
        Command::Remove(account) => drop(commands::remove_account(app.clone(), state(), account)),
        Command::RestoreAccounts => drop(commands::restore_accounts(app.clone(), state())),
        Command::Disconnect(account) => drop(commands::disconnect_account(app.clone(), state(), account)),
        Command::SetAutostart(on) => {
            commands::set_autostart(app.clone(), on).ok();
            let now = commands::get_autostart(app.clone()).unwrap_or(false);
            let known = permissions::read(app);
            reply(Box::new(move |state| (state.autostart, state.permissions) = (now, Some(known))));
        }
        Command::CheckUpdate => {
            let agent = accounts::probe::agent();
            let conn = db::open(&state().database);
            let reached = conn.as_ref().is_ok_and(|conn| update::check(app, conn, &agent).unwrap_or(false));
            let available = commands::available_update(state()).ok().flatten();
            let checked = conn.ok().and_then(|conn| checked_at(&conn));
            reply(Box::new(move |state| {
                state.updates.job = if reached { Job::Idle } else { Job::Failed };
                (state.updates.available, state.updates.checked_at) = (available, checked);
            }));
        }
        Command::InstallUpdate => {
            let error = update::install(app, &accounts::probe::agent(), false).err();
            reply(Box::new(move |state| (state.updates.installing, state.updates.error) = (false, error)));
        }
        Command::OpenRelease => drop(commands::open_release(app.clone())),
        Command::OpenWindowsSettings(page) => {
            app.opener().open_url(page.address(), None::<&str>).ok();
        }
        Command::TestNotification => {
            let language =
                commands::get_settings(state()).map(|settings| settings.language).unwrap_or_default();
            let words = super::super::words::Words::new(&language);
            notify::send(app, words.t("permissions.testTitle"), words.t("permissions.testBody"));
            // Windows baru mengenal Tokki setelah notifikasi pertamanya.
            std::thread::sleep(std::time::Duration::from_millis(800));
            let known = permissions::read(app);
            reply(Box::new(move |state| state.permissions = Some(known)));
        }
        Command::ShowMascot => mascot::show_now(app),
        Command::ToggleMascot => mascot::toggle(app),
        Command::PickMascot { clean } => {
            let images = ["png", "jpg", "jpeg", "webp", "gif"];
            let picked = app.dialog().file().add_filter("PNG, JPG, WebP, GIF", &images).blocking_pick_file();
            if let Some(path) = picked.and_then(|file| file.into_path().ok()) {
                make_mascot(path, clean, reply);
            }
        }
        Command::MakeMascot { path, clean } => make_mascot(path, clean, reply),
        // Dikerjakan jendelanya sendiri.
        Command::Copy(_) | Command::Minimize | Command::Maximize | Command::Close => {}
    }
}

/// Selalu bertema terang, supaya enak dibaca di mana pun gambarnya dibagikan.
fn save_report(app: &AppHandle, week: u64) -> Result<(), String> {
    let state = || app.state::<AppState>();
    let report = commands::weekly_report(state(), week)?;
    let words = super::super::words::Words::new(&commands::get_settings(state())?.language);
    let (pixels, width, height) =
        report::image(&report, &super::super::theme::LIGHT, words).map_err(|error| error.to_string())?;
    let png = mascot_image::png(pixels, width, height).map_err(|error| error.to_string())?;
    commands::write_report(app, &png)
}

fn checked_at(conn: &rusqlite::Connection) -> Option<i64> {
    settings::read_value(conn, update::CHECKED_AT).ok().flatten()?.parse().ok()
}

/// Data kecil yang mengikuti pemakaian: perkiraan, biaya bulan ini, alat yang bekerja, dan versi baru.
fn extras(app: &AppHandle, reply: &impl Fn(Change)) {
    let state = || app.state::<AppState>();
    let progress = commands::scan_progress(state());
    let live = commands::live_tools(state()).unwrap_or_default();
    let available = commands::available_update(state()).ok().flatten();
    let checked = db::open(&state().database).ok().and_then(|conn| checked_at(&conn));
    let autostart = commands::get_autostart(app.clone()).unwrap_or(false);
    let mascot_shown = mascot::is_open(app);
    let sessions = commands::session_contexts(state()).unwrap_or_default();
    reply(Box::new(move |state| {
        state.sessions = sessions;
        (state.live, state.autostart, state.mascot_shown) = (live, autostart, mascot_shown);
        // Kabar dari pemindai selalu lebih baru daripada salinan ini, yang bisa datang terlambat.
        state.progress.get_or_insert(progress);
        (state.updates.available, state.updates.checked_at) = (available, checked);
    }));
    let level = commands::mascot_level(state()).ok();
    let month = commands::month_cost(state()).ok();
    let forecasts = commands::forecasts(state()).ok();
    let projects = commands::project_costs(state()).unwrap_or_default();
    reply(Box::new(move |state| {
        state.project_costs = projects;
        state.level = level;
        (state.month_cost, state.forecasts) = (month, forecasts.map(Into::into));
    }));
}

fn sync_done(app: &AppHandle, failed: bool, reply: &impl Fn(Change)) {
    let status = commands::sync_status(app.state::<AppState>()).ok();
    reply(Box::new(move |state| {
        state.sync_job = if failed { Job::Failed } else { Job::Idle };
        state.sync = status.map(Into::into).or(state.sync.take());
    }));
}

fn make_mascot(path: std::path::PathBuf, clean: bool, reply: &impl Fn(Change)) {
    let saved = mascot_image::cutout(&path, clean).and_then(|png| mascot::store_image(&png));
    let picture = mascot_image::load(&mascot::image_path());
    reply(Box::new(move |state| {
        state.mascot_path = Some(path);
        state.mascot_error = saved.err();
        if state.mascot_error.is_none() {
            state.mascot_picture = picture.map(Into::into);
            state.change(|settings| settings.mascot_kind = "image".into());
        }
    }));
}
