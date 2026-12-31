//! Thread yang menjaga indeks pemakaian tetap mutakhir.

use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant, UNIX_EPOCH};

use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager};

use crate::accounts::{self, Account};
use crate::db::{self, accounts as store, settings};
use crate::paths::{home, now_ms};
use crate::sources::{Progress, scan};
use crate::state::{ACCOUNTS_CHANGED, AppState, SCAN_PROGRESS, USAGE_CHANGED};
use crate::{notify, tray};

/// Dipakai bila pengaturannya tidak bisa dibaca.
const INTERVAL: Duration = Duration::from_secs(30);
const PROGRESS_INTERVAL: Duration = Duration::from_millis(150);

pub fn run(app: &AppHandle, path: &Path, requests: &Receiver<()>) {
    loop {
        let interval = step(app, path).unwrap_or_else(|error| {
            eprintln!("pemindaian gagal: {error}");
            INTERVAL
        });
        report(app, Progress { finished_at: Some(now_ms()), ..Default::default() });
        match requests.recv_timeout(interval) {
            Ok(()) => while requests.try_recv().is_ok() {},
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn step(app: &AppHandle, path: &Path) -> Result<Duration, Box<dyn std::error::Error>> {
    let mut conn = db::open(path)?;
    mark_active_accounts(&conn)?;
    let settings = settings::load(&conn)?;
    let mut last = Instant::now();
    let changed = scan::run(&mut conn, &settings.disabled_sources, |done_bytes, total_bytes| {
        if last.elapsed() >= PROGRESS_INTERVAL {
            last = Instant::now();
            report(app, Progress { scanning: true, done_bytes, total_bytes, finished_at: None });
        }
    })?;
    notify::resets(app, &conn, &settings)?;
    if changed {
        app.emit(USAGE_CHANGED, ())?;
        app.emit(ACCOUNTS_CHANGED, ())?;
        notify::limits(app, &conn, &settings)?;
        notify::budget(app, &conn, &settings)?;
        notify::project_budgets(app, &conn, &settings)?;
        notify::contexts(app, &conn, &settings)?;
        // Menunggu log terbaca, supaya laporannya sudah lengkap.
        notify::weekly(app, &conn, &settings)?;
    }
    // Selesainya sesi justru terlihat dari log yang tidak bertambah.
    notify::finished(app, &conn, &settings)?;
    // Juga saat tidak ada log baru: hari bisa berganti dan limit bisa kembali penuh.
    tray::refresh(app, &conn)?;
    Ok(Duration::from_secs(settings.scan_seconds))
}

fn report(app: &AppHandle, progress: Progress) {
    *app.state::<AppState>().progress.lock().unwrap() = progress;
    app.emit(SCAN_PROGRESS, progress).ok();
}

/// Log tidak menyebut pemilik akun, jadi pergantian login diamati dari berkas login.
fn mark_active_accounts(conn: &Connection) -> rusqlite::Result<()> {
    let mut marked = Vec::new();
    for account in accounts::discover().iter().filter(|account| account.active) {
        // Dua akun dari alat yang sama bisa bekerja bersamaan. Catatannya hanya menyimpan satu.
        if marked.contains(&account.tool) {
            continue;
        }
        marked.push(account.tool);
        store::mark_active(conn, account.tool, &account.id, login_since(account))?;
    }
    Ok(())
}

/// Isi berkas login tidak berubah sejak waktu ini, sehingga akunnya pasti sama.
fn login_since(account: &Account) -> i64 {
    let file = match account.tool {
        crate::sources::CLAUDE => ".claude/.credentials.json",
        _ => ".codex/auth.json",
    };
    std::fs::metadata(home().join(file))
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or_else(now_ms, |age| age.as_millis() as i64)
}
