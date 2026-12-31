//! Perintah yang bisa dipanggil antarmuka.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::accounts::checker::Request;
use crate::accounts::view::{self, AccountView};
use crate::accounts::{all, github, keys, login, probe, switch, vault};
use crate::context::sessions::{self, SessionContext};
use crate::context::talks::{self, Talk};
use crate::context::{self, memory, search};
use crate::db::connections::{self, Connection};
use crate::db::{self, accounts, settings};
use crate::level::{self, Level};
use crate::paths::{home, now_ms};
use crate::sources::Progress;
use crate::state::{ACCOUNTS_CHANGED, AppState, Destination, LOGIN_PAGE, SETTINGS_CHANGED, USAGE_CHANGED};
use crate::tools::{self, ServerView, ToolView};
use crate::usage::calendar::{self, Calendar};
use crate::usage::compare::{self, Comparison};
use crate::usage::export;
use crate::usage::live::{self, LiveTool};
use crate::usage::predict::{self, Forecasts};
use crate::usage::price_list::{self, ModelPrice};
use crate::usage::price_update;
use crate::usage::pricing::Prices;
use crate::usage::range::{self, Filter};
use crate::usage::recap::{self, Recap};
use crate::usage::replay::{self, Replay};
use crate::usage::session::{self, Detail};
use crate::usage::summary::{self, Summary};
use crate::{companion, mascot, network, notify, prayer, sync, tray, update};
#[cfg(windows)]
use crate::{permissions, store};

type Answer<T> = Result<T, String>;

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Connections {
    pub tools: Vec<ToolView>,
    pub servers: Vec<ServerView>,
    pub metered: bool,
}

fn prices(conn: &rusqlite::Connection) -> Answer<Prices> {
    Prices::load(conn, &settings::load(conn).map_err(text)?.prices).map_err(text)
}

/// Perkiraan hari ini dan bulan ini, dipelajari dari pemakaian sebelumnya.
#[tauri::command(async)]
pub fn forecasts(state: State<AppState>) -> Answer<Forecasts> {
    let conn = db::open(&state.database).map_err(text)?;
    predict::forecasts(&conn, &prices(&conn)?, chrono::Local::now()).map_err(text)
}

#[tauri::command(async)]
pub fn live_tools(state: State<AppState>) -> Answer<Vec<LiveTool>> {
    live::tools(&db::open(&state.database).map_err(text)?, now_ms()).map_err(text)
}

/// Konteks sesi terbaru dan berkas memori yang ditemukan.
#[tauri::command(async)]
pub fn context_report(state: State<AppState>) -> Answer<context::Report> {
    let conn = db::open(&state.database).map_err(text)?;
    let disabled = settings::load(&conn).map_err(text)?.disabled_sources;
    context::report(&conn, &disabled, now_ms()).map_err(text)
}

/// Lebih ringan daripada `context_report`, karena berkas memorinya tidak dibaca.
#[tauri::command(async)]
pub fn session_contexts(state: State<AppState>) -> Answer<Vec<SessionContext>> {
    sessions::recent(&db::open(&state.database).map_err(text)?, now_ms()).map_err(text)
}

#[tauri::command(async)]
pub fn search_memory(state: State<AppState>, query: String) -> Answer<Vec<search::Hit>> {
    let conn = db::open(&state.database).map_err(text)?;
    Ok(search::search(&memory::find(&conn, &[]).map_err(text)?, &query))
}

/// Antarmuka hanya boleh menyebut berkas yang memang ada di daftar memori.
fn known_memory(state: &AppState, path: &str) -> Answer<std::path::PathBuf> {
    let conn = db::open(&state.database).map_err(text)?;
    let files = memory::find(&conn, &[]).map_err(text)?;
    let found = files.into_iter().find(|file| file.path == path);
    found.map(|file| file.path.into()).ok_or_else(|| "notFound".into())
}

#[tauri::command(async)]
pub fn read_memory(state: State<AppState>, path: String) -> Answer<memory::Preview> {
    memory::preview(&known_memory(&state, &path)?).map_err(text)
}

#[tauri::command(async)]
pub fn reveal_memory(app: AppHandle, state: State<AppState>, path: String) -> Answer<()> {
    app.opener().reveal_item_in_dir(known_memory(&state, &path)?).map_err(text)
}

/// Membuka jendela utama langsung di tampilan yang diklik.
#[tauri::command]
pub fn open_view(app: AppHandle, destination: Destination) {
    tray::go(&app, destination);
}

#[tauri::command]
pub fn take_destination(state: State<AppState>) -> Option<Destination> {
    state.destination.lock().unwrap().take()
}

#[tauri::command(async)]
pub fn sync_status(state: State<AppState>) -> Answer<sync::Status> {
    let conn = db::open(&state.database).map_err(text)?;
    let settings = settings::load(&conn).map_err(text)?;
    sync::status(&conn, &state.database, &settings).map_err(text)
}

#[tauri::command(async)]
pub fn read_everything_again(state: State<AppState>) -> Answer<()> {
    sync::forget_positions(&db::open(&state.database).map_err(text)?).map_err(text)?;
    state.rescan.send(()).map_err(text)
}

#[tauri::command]
pub fn open_data_folder(app: AppHandle, state: State<AppState>) -> Answer<()> {
    app.opener().reveal_item_in_dir(&state.database).map_err(text)
}

/// Semua model yang dikenal atau dipakai, untuk mengisi harganya satu per satu.
#[tauri::command(async)]
pub fn price_list(state: State<AppState>) -> Answer<Vec<ModelPrice>> {
    let conn = db::open(&state.database).map_err(text)?;
    price_list::load(&conn, &settings::load(&conn).map_err(text)?).map_err(text)
}

/// Menulis pengaturan ke berkas pilihan pengguna. `None` berarti dibatalkan.
#[tauri::command(async)]
pub fn export_settings(app: AppHandle, state: State<AppState>) -> Answer<Option<String>> {
    let settings = settings::load(&db::open(&state.database).map_err(text)?).map_err(text)?;
    let picked = app.dialog().file().add_filter("JSON", &["json"]).set_file_name("tokki-pengaturan.json");
    let Some(path) = picked.blocking_save_file().and_then(|file| file.into_path().ok()) else {
        return Ok(None);
    };
    std::fs::write(&path, serde_json::to_string_pretty(&settings).map_err(text)?).map_err(text)?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

/// Memakai pengaturan dari berkas. `false` berarti dibatalkan. Isi yang tidak dikenal ditolak seluruhnya.
#[tauri::command(async)]
pub fn import_settings(app: AppHandle, state: State<AppState>) -> Answer<bool> {
    let picked = app.dialog().file().add_filter("JSON", &["json"]).blocking_pick_file();
    let Some(path) = picked.and_then(|file| file.into_path().ok()) else { return Ok(false) };
    let settings = settings::parse(&std::fs::read_to_string(path).map_err(text)?).ok_or("settingsInvalid")?;
    save_settings(app, state, settings)?;
    Ok(true)
}

/// Kapan harga model terakhir dicocokkan dengan daftar terbaru.
#[tauri::command(async)]
pub fn prices_updated_at(state: State<AppState>) -> Answer<Option<i64>> {
    let conn = db::open(&state.database).map_err(text)?;
    let saved = settings::read_value(&conn, price_update::UPDATED_AT).map_err(text)?;
    Ok(saved.and_then(|value| value.parse().ok()))
}

#[tauri::command(async)]
pub fn refresh_prices(app: AppHandle, state: State<AppState>) -> Answer<usize> {
    let conn = db::open(&state.database).map_err(text)?;
    price_update::refresh(&app, &conn, &probe::agent())
        .map_err(text)?
        .ok_or_else(|| "pricesUnreachable".into())
}

#[tauri::command(async)]
pub fn usage_summary(state: State<AppState>, filter: Filter) -> Answer<Summary> {
    let conn = db::open(&state.database).map_err(text)?;
    let prices = prices(&conn)?;
    summary::build(&conn, &filter, &prices).map_err(text)
}

/// Nilai setara API sejak awal bulan, untuk dibandingkan dengan anggaran.
#[tauri::command(async)]
pub fn month_cost(state: State<AppState>) -> Answer<f64> {
    let conn = db::open(&state.database).map_err(text)?;
    let prices = prices(&conn)?;
    summary::cost_since(&conn, range::month_start(chrono::Local::now()), &prices).map_err(text)
}

/// Biaya bulan ini untuk setiap proyek.
#[tauri::command(async)]
pub fn project_costs(state: State<AppState>) -> Answer<Vec<(String, f64)>> {
    let conn = db::open(&state.database).map_err(text)?;
    let start = range::month_start(chrono::Local::now());
    summary::project_costs(&conn, start, &prices(&conn)?).map_err(text)
}

#[tauri::command(async)]
pub fn compare_models(state: State<AppState>, filter: Filter) -> Answer<Comparison> {
    let conn = db::open(&state.database).map_err(text)?;
    compare::build(&conn, &filter, &prices(&conn)?).map_err(text)
}

#[tauri::command(async)]
pub fn session_detail(state: State<AppState>, id: String, tool: String) -> Answer<Detail> {
    let conn = db::open(&state.database).map_err(text)?;
    let found = session::detail(&conn, &id, &tool, &prices(&conn)?).map_err(text)?;
    found.ok_or_else(|| "notFound".into())
}

#[tauri::command(async)]
pub fn available_update(state: State<AppState>) -> Answer<Option<String>> {
    update::available(&db::open(&state.database).map_err(text)?).map_err(text)
}

/// Alamatnya tetap, supaya antarmuka tidak bisa membuka tautan lain.
#[tauri::command]
pub fn open_release(app: AppHandle) -> Answer<()> {
    app.opener().open_url(update::PAGE, None::<&str>).map_err(text)
}

#[tauri::command(async)]
pub fn export_csv(app: AppHandle, state: State<AppState>, filter: Filter) -> Answer<String> {
    let conn = db::open(&state.database).map_err(text)?;
    let prices = prices(&conn)?;
    // Folder Downloads bisa dipindahkan pengguna, misalnya ke drive lain.
    let folder = app.path().download_dir().map_err(text)?;
    let path = export::write(&folder, &conn, &filter, &prices).map_err(text)?;
    app.opener().reveal_item_in_dir(&path).ok();
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command(async)]
pub fn usage_calendar(state: State<AppState>) -> Answer<Calendar> {
    let conn = db::open(&state.database).map_err(text)?;
    calendar::build(&conn, &prices(&conn)?, chrono::Local::now()).map_err(text)
}

/// Kosong bila belum ada pemakaian yang tercatat di tahunnya.
#[tauri::command(async)]
pub fn year_recap(state: State<AppState>) -> Answer<Option<Recap>> {
    let conn = db::open(&state.database).map_err(text)?;
    recap::build(&conn, &prices(&conn)?, chrono::Local::now()).map_err(text)
}

/// Token per langkah untuk memutar ulang peta gelembung.
#[tauri::command(async)]
pub fn usage_replay(state: State<AppState>, filter: Filter) -> Answer<Replay> {
    let conn = db::open(&state.database).map_err(text)?;
    replay::build(&conn, &range::resolve(&filter, chrono::Local::now()), &filter).map_err(text)
}

/// Aksesori yang sedang dipakai maskot, dipisah spasi.
#[tauri::command(async)]
pub fn mascot_gear(state: State<AppState>) -> Answer<String> {
    let conn = db::open(&state.database).map_err(text)?;
    let settings = settings::load(&conn).map_err(text)?;
    Ok(level::worn_now(&settings, level::read(&conn).map_err(text)?).join(" "))
}

/// Kota yang dikenal, dan lima waktu salat hari ini di kota pilihan pengguna.
#[tauri::command(async)]
pub fn prayer_times(state: State<AppState>) -> Answer<(Vec<&'static str>, Vec<String>)> {
    let settings = settings::load(&db::open(&state.database).map_err(text)?).map_err(text)?;
    let today = prayer::times(chrono::Local::now().date_naive(), &settings.city);
    let times = today.iter().map(|time| time.format("%H.%M").to_string()).collect();
    Ok((prayer::CITIES.iter().map(|city| city.0).collect(), times))
}

/// Kalimat berikutnya untuk satu kejadian, yang sudah lama tidak diucapkan.
#[tauri::command(async)]
pub fn mascot_line(state: State<AppState>, occasion: String) -> Answer<Option<String>> {
    let settings = settings::load(&db::open(&state.database).map_err(text)?).map_err(text)?;
    companion::restock(state.database.clone());
    Ok(companion::next_line(&settings.language, &settings.mascot_kind, &occasion))
}

#[tauri::command(async)]
pub fn mascot_level(state: State<AppState>) -> Answer<Level> {
    level::read(&db::open(&state.database).map_err(text)?).map_err(text)
}

/// `None` bila pencariannya sudah digantikan oleh yang lebih baru.
#[tauri::command(async)]
pub fn search_talks(state: State<AppState>, query: String) -> Answer<Option<Vec<Talk>>> {
    let conn = db::open(&state.database).map_err(text)?;
    Ok(talks::search(&query, &settings::load(&conn).map_err(text)?.disabled_sources))
}

#[tauri::command(async)]
pub fn weekly_report(state: State<AppState>, ago: u64) -> Answer<Summary> {
    let conn = db::open(&state.database).map_err(text)?;
    summary::week(&conn, ago, &prices(&conn)?).map_err(text)
}

/// Gambar laporan dalam base64, digambar antarmukanya sendiri. Disimpan di folder Downloads.
#[tauri::command(async)]
pub fn save_report(app: AppHandle, data: String) -> Answer<()> {
    write_report(&app, &mascot::decode_png(&data)?)
}

pub fn write_report(app: &AppHandle, png: &[u8]) -> Answer<()> {
    let folder = app.path().download_dir().map_err(text)?;
    let path = folder.join(format!("tokki-{}.png", chrono::Local::now().format("%Y%m%d-%H%M%S")));
    std::fs::write(&path, png).map_err(text)?;
    app.opener().reveal_item_in_dir(&path).ok();
    Ok(())
}

#[tauri::command(async)]
pub fn list_accounts(state: State<AppState>) -> Answer<Vec<AccountView>> {
    view::list(&db::open(&state.database).map_err(text)?).map_err(text)
}

#[tauri::command(async)]
pub fn list_connections(state: State<AppState>) -> Answer<Connections> {
    let conn = db::open(&state.database).map_err(text)?;
    let disabled = settings::load(&conn).map_err(text)?.disabled_sources;
    let (tools, servers) = (tools::installed(), tools::servers(&disabled));
    Ok(Connections { tools, servers, metered: network::is_metered() })
}

#[tauri::command]
pub fn check_account(state: State<AppState>, id: Option<String>) -> Answer<()> {
    state.check.send(id.map_or(Request::All, Request::One)).map_err(text)
}

#[tauri::command(async)]
pub fn set_auto_check(app: AppHandle, state: State<AppState>, id: String, enabled: bool) -> Answer<()> {
    let conn = db::open(&state.database).map_err(text)?;
    accounts::set_enabled(&conn, &id, enabled).map_err(text)?;
    app.emit(ACCOUNTS_CHANGED, ()).map_err(text)
}

/// Jawaban pengguna atas akun yang ditemukan. Akun yang tidak disebut tetap menunggu.
#[tauri::command(async)]
pub fn decide_accounts(
    app: AppHandle,
    state: State<AppState>,
    allowed: Vec<String>,
    declined: Vec<String>,
) -> Answer<()> {
    let conn = db::open(&state.database).map_err(text)?;
    for (ids, answer) in [(allowed, true), (declined, false)] {
        for id in ids {
            connections::set_consent(&conn, &id, answer).map_err(text)?;
        }
    }
    app.emit(ACCOUNTS_CHANGED, ()).map_err(text)
}

/// Membuka login resmi Codex atau Claude Code. Selesai setelah pengguna masuk atau membatalkan.
#[tauri::command(async)]
pub fn connect_login(app: AppHandle, state: State<AppState>, tool: String, id: Option<String>) -> Answer<()> {
    let conn = db::open(&state.database).map_err(text)?;
    let known = connections::list(&conn).map_err(text)?;
    let pages = app.clone();
    let existing = known.iter().find(|connection| connection.managed && Some(&connection.id) == id.as_ref());
    let connection = login::run(&tool, existing, &state.login, move |page| {
        pages.emit(LOGIN_PAGE, page).ok();
    })
    .map_err(text)?;
    connect(&app, &state, &conn, &connection)
}

#[tauri::command]
pub fn login_code(state: State<AppState>, code: String) -> Answer<()> {
    state.login.send_code(&code).ok_or_else(|| "codeInvalid".into())
}

#[tauri::command]
pub fn login_cancel(state: State<AppState>) {
    state.login.cancel();
}

/// Menjadikan akun ini yang dipakai Codex atau Claude Code. Hanya dipanggil setelah pengguna mengonfirmasi.
#[tauri::command(async)]
pub fn switch_account(app: AppHandle, state: State<AppState>, id: String) -> Answer<()> {
    let conn = db::open(&state.database).map_err(text)?;
    let known = connections::list(&conn).map_err(text)?;
    let accounts = all(&known);
    let target = accounts.iter().find(|account| account.id == id).ok_or("loginMissing")?;
    if target.active {
        return Ok(());
    }
    if !switch::is_supported(target) {
        return Err("loginMissing".into());
    }
    let kept = switch::run(&home(), &login::root(), &known, target)?;
    if let Some(connection) = kept {
        connections::save(&conn, &connection).map_err(text)?;
    }
    state.rescan.send(()).map_err(text)?;
    tray::refresh(&app, &conn).map_err(text)?;
    app.emit(ACCOUNTS_CHANGED, ()).map_err(text)
}

/// `None` berarti pengguna menutup pemilih berkas.
#[tauri::command(async)]
pub fn connect_file(app: AppHandle, state: State<AppState>, tool: String) -> Answer<bool> {
    let picked = app.dialog().file().add_filter("JSON", &["json"]).blocking_pick_file();
    let Some(file) = picked.and_then(|file| file.into_path().ok()) else { return Ok(false) };
    let connection = login::from_file(&tool, &file, false).ok_or("fileUnreadable")?;
    let conn = db::open(&state.database).map_err(text)?;
    connect(&app, &state, &conn, &connection)?;
    Ok(true)
}

#[tauri::command(async)]
pub fn connect_key(
    app: AppHandle,
    state: State<AppState>,
    tool: String,
    name: String,
    key: String,
    url: Option<String>,
) -> Answer<()> {
    let (name, key) = (name.trim(), key.trim());
    if !keys::is_key(&tool) {
        return Err("unsupportedTool".into());
    }
    let location = match url.filter(|_| tool == keys::CUSTOM) {
        Some(url) => keys::clean_url(&url).ok_or("addressInvalid")?,
        None if tool == keys::CUSTOM => return Err("addressInvalid".into()),
        None => String::new(),
    };
    if name.is_empty() || key.is_empty() || !key.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err("keyInvalid".into());
    }
    let connection = Connection {
        id: format!("{tool}:{name}"),
        tool,
        name: name.to_owned(),
        location,
        managed: false,
        created_at: now_ms(),
    };
    vault::save(&connection.id, key).map_err(text)?;
    connect(&app, &state, &db::open(&state.database).map_err(text)?, &connection)
}

/// Meminta kode yang dimasukkan pengguna di GitHub. Bagian rahasianya tidak dikirim ke antarmuka.
#[tauri::command(async)]
pub fn github_code(state: State<AppState>) -> Answer<String> {
    let code = github::request_code(&probe::agent())?;
    let shown = code.user_code.clone();
    *state.github.lock().unwrap() = Some(code);
    Ok(shown)
}

#[tauri::command]
pub fn github_open(app: AppHandle) -> Answer<()> {
    app.opener().open_url(github::APPROVE_URL, None::<&str>).map_err(text)
}

/// Selesai saat pengguna menyetujui, menolak, atau membatalkan.
#[tauri::command(async)]
pub fn github_wait(app: AppHandle, state: State<AppState>) -> Answer<()> {
    let code = state.github.lock().unwrap().clone().ok_or("loginIncomplete")?;
    let wanted = || state.github.lock().unwrap().as_ref().is_some_and(|now| now.user_code == code.user_code);
    let connection = github::wait(&probe::agent(), &code, wanted)?;
    state.github.lock().unwrap().take();
    connect(&app, &state, &db::open(&state.database).map_err(text)?, &connection)
}

#[tauri::command]
pub fn github_cancel(state: State<AppState>) {
    state.github.lock().unwrap().take();
}

/// Menghubungkan sendiri sudah berarti menyetujui, jadi akunnya langsung dicek.
fn connect(
    app: &AppHandle,
    state: &AppState,
    conn: &rusqlite::Connection,
    connection: &Connection,
) -> Answer<()> {
    let known = connections::list(conn).map_err(text)?;
    connections::save(conn, connection).map_err(text)?;
    // Masuk lagi ke akun yang sama tidak meninggalkan login lamanya di komputer ini.
    let before = known.iter().find(|one| one.id == connection.id && one.location != connection.location);
    if let Some(before) = before {
        login::forget(before);
    }
    connections::set_consent(conn, &connection.id, true).map_err(text)?;
    connections::set_removed(conn, &connection.id, false).map_err(text)?;
    state.check.send(Request::One(connection.id.clone())).map_err(text)?;
    notify::connected(app, &settings::load(conn).map_err(text)?, &connection.tool, &connection.name);
    app.emit(ACCOUNTS_CHANGED, ()).map_err(text)
}

/// Akun terdeteksi hanya berhenti dicek. Akun yang ditambahkan sendiri dihapus beserta kuncinya.
#[tauri::command(async)]
pub fn disconnect_account(app: AppHandle, state: State<AppState>, id: String) -> Answer<()> {
    disconnect(&db::open(&state.database).map_err(text)?, &id)?;
    app.emit(ACCOUNTS_CHANGED, ()).map_err(text)
}

fn disconnect(conn: &rusqlite::Connection, id: &str) -> Answer<()> {
    let known = connections::list(conn).map_err(text)?;
    if let Some(connection) = known.iter().find(|connection| connection.id == id) {
        if connection.location.is_empty() || keys::is_key(&connection.tool) {
            vault::remove(id).map_err(text)?;
        }
        login::forget(connection);
        connections::remove(conn, id).map_err(text)?;
    }
    connections::set_consent(conn, id, false).map_err(text)?;
    accounts::forget(conn, id).map_err(text)
}

/// Seperti memutuskan, lalu akunnya juga hilang dari daftar. Login di alat aslinya tidak disentuh.
#[tauri::command(async)]
pub fn remove_account(app: AppHandle, state: State<AppState>, id: String) -> Answer<()> {
    let conn = db::open(&state.database).map_err(text)?;
    disconnect(&conn, &id)?;
    // Akun yang ditambahkan sendiri sudah hilang. Yang masih ditemukan di alatnya perlu disembunyikan.
    if all(&connections::list(&conn).map_err(text)?).iter().any(|account| account.id == id) {
        connections::set_removed(&conn, &id, true).map_err(text)?;
    }
    app.emit(ACCOUNTS_CHANGED, ()).map_err(text)
}

/// Berapa akun yang bisa dikembalikan ke daftar.
#[tauri::command(async)]
pub fn removed_accounts(state: State<AppState>) -> Answer<usize> {
    let conn = db::open(&state.database).map_err(text)?;
    Ok(connections::removed(&conn).map_err(text)?.len())
}

/// Akunnya kembali sebagai akun yang tidak disambungkan.
#[tauri::command(async)]
pub fn restore_accounts(app: AppHandle, state: State<AppState>) -> Answer<()> {
    connections::restore_all(&db::open(&state.database).map_err(text)?).map_err(text)?;
    app.emit(ACCOUNTS_CHANGED, ()).map_err(text)
}

#[tauri::command]
pub fn rescan(state: State<AppState>) -> Answer<()> {
    state.rescan.send(()).map_err(text)
}

#[tauri::command]
pub fn scan_progress(state: State<AppState>) -> Progress {
    *state.progress.lock().unwrap()
}

#[tauri::command(async)]
pub fn get_settings(state: State<AppState>) -> Answer<settings::Settings> {
    settings::load(&db::open(&state.database).map_err(text)?).map_err(text)
}

#[tauri::command(async)]
pub fn save_settings(
    app: AppHandle,
    state: State<AppState>,
    settings: settings::Settings,
) -> Answer<settings::Settings> {
    let conn = db::open(&state.database).map_err(text)?;
    let before = settings::load(&conn).map_err(text)?;
    let settings = settings.sanitized();
    settings::save(&conn, &settings).map_err(text)?;
    if before.prices != settings.prices {
        app.emit(USAGE_CHANGED, ()).map_err(text)?;
    }
    app.emit(SETTINGS_CHANGED, ()).map_err(text)?;
    tray::refresh(&app, &conn).map_err(text)?;
    mascot::sync(&app);
    Ok(settings)
}

#[tauri::command(async)]
pub fn get_autostart(app: AppHandle) -> Answer<bool> {
    #[cfg(windows)]
    if store::packaged() {
        return Ok(permissions::startup(&app) == permissions::Access::Allowed);
    }
    app.autolaunch().is_enabled().map_err(text)
}

#[tauri::command(async)]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Answer<()> {
    #[cfg(windows)]
    if store::packaged() {
        return store::set_startup(enabled).map_err(text);
    }
    let launcher = app.autolaunch();
    if enabled { launcher.enable() } else { launcher.disable() }.map_err(text)
}
