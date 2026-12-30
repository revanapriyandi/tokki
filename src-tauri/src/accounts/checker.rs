//! Pemeriksa akun: satu permintaan pada satu waktu, dari satu thread.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use rusqlite::{Connection, Result};
use tauri::{AppHandle, Emitter};
use ureq::Agent;

use super::policy::{self, Outcome};
use super::view::{self, Known};
use super::{Origin, login, probe};
use crate::db::{self, accounts, connections, settings};
use crate::paths::now_ms;
use crate::sources::CLAUDE;
use crate::state::ACCOUNTS_CHANGED;
use crate::usage::price_update;
use crate::{network, notify, tray, update};

const TICK: Duration = Duration::from_secs(10);
/// Jeda paling singkat antarpermintaan, juga untuk klik manual.
const MANUAL_GAP_MS: i64 = 3_000;
/// Login diperbarui sedikit sebelum habis, dan yang gagal baru dicoba lagi setelah satu jam.
const RENEW_BEFORE_MS: i64 = 10 * 60 * 1000;
const RENEW_AGAIN_MS: i64 = 60 * 60 * 1000;

pub enum Request {
    One(String),
    All,
}

pub fn run(app: &AppHandle, path: &std::path::Path, requests: &Receiver<Request>) {
    let agent = probe::agent();
    let mut last_request = 0;
    let mut renewed = HashMap::new();
    loop {
        let request = match requests.recv_timeout(TICK) {
            Ok(request) => Some(request),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let result = db::open(path).and_then(|conn| {
            renew(app, &conn, &mut renewed)?;
            step(app, &conn, &agent, request, &mut last_request)
        });
        if let Err(error) = result {
            eprintln!("cek akun gagal: {error}");
        }
    }
}

/// Memperbarui satu login Claude yang hampir habis, supaya limitnya terus terbaca tanpa masuk ulang.
fn renew(app: &AppHandle, conn: &Connection, tried: &mut HashMap<String, i64>) -> Result<()> {
    let settings = settings::load(conn)?;
    if !settings.auto_check || (settings.pause_on_metered && network::is_metered()) {
        return Ok(());
    }
    let now = now_ms();
    let known = view::known(conn)?;
    let ending = known.iter().find(|entry| {
        let account = &entry.account;
        let rested = tried.get(&account.id).is_none_or(|time| now - time >= RENEW_AGAIN_MS);
        account.tool == CLAUDE
            && account.origin == Origin::Login
            && entry.allowed == Some(true)
            && entry.check.enabled
            && account.expires_at.is_some_and(|time| time - now < RENEW_BEFORE_MS)
            && rested
    });
    let Some(entry) = ending else { return Ok(()) };
    tried.insert(entry.account.id.clone(), now);
    let connections = connections::list(conn)?;
    if connections.iter().any(|one| one.id == entry.account.id && login::renew(one)) {
        app.emit(ACCOUNTS_CHANGED, ()).ok();
    }
    Ok(())
}

fn step(
    app: &AppHandle,
    conn: &Connection,
    agent: &Agent,
    request: Option<Request>,
    last_request: &mut i64,
) -> Result<()> {
    let settings = settings::load(conn)?;
    if request.is_none() {
        update::check_if_due(app, conn, agent, &settings)?;
        if !(settings.pause_on_metered && network::is_metered()) {
            price_update::check_if_due(app, conn, agent, &settings)?;
        }
        if now_ms() - *last_request < settings.gap_seconds * 1000 {
            return Ok(());
        }
    }
    let paused = !settings.auto_check || (settings.pause_on_metered && network::is_metered());
    let mut known = view::known(conn)?;
    let now = now_ms();
    let manual = request.is_some();
    let index = match request {
        Some(Request::All) => {
            for entry in &known {
                if policy::can_send(&entry.facts(now), &entry.check, now) {
                    let mut check = entry.check.clone();
                    check.next_at = policy::REQUESTED;
                    accounts::save_check(conn, &entry.account.id, &check)?;
                }
            }
            app.emit(ACCOUNTS_CHANGED, ()).ok();
            return Ok(());
        }
        Some(Request::One(id)) => {
            let wait = MANUAL_GAP_MS - (now - *last_request);
            if wait > 0 {
                std::thread::sleep(Duration::from_millis(wait as u64));
            }
            known.iter().position(|entry| {
                entry.account.id == id && policy::can_send(&entry.facts(now), &entry.check, now)
            })
        }
        None => known
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                (!paused || entry.check.next_at == policy::REQUESTED)
                    && policy::is_due(&entry.facts(now), &entry.check, &settings, now)
            })
            .min_by_key(|(_, entry)| (!entry.account.active, entry.check.next_at))
            .map(|(index, _)| index),
    };
    if index.is_none() && !manual {
        return Ok(());
    }
    if let Some(index) = index {
        let entry = known.swap_remove(index);
        let outcome = check(conn, agent, &entry, &settings)?;
        if outcome == policy::REJECTED && entry.check.outcome.as_deref() == Some(policy::CONNECTED) {
            notify::rejected(app, &settings, entry.account.tool, &entry.account.email);
        }
        *last_request = now_ms();
        notify::limits(app, conn, &settings)?;
        tray::refresh(app, conn)?;
    }
    app.emit(ACCOUNTS_CHANGED, ()).ok();
    Ok(())
}

fn check(conn: &Connection, agent: &Agent, known: &Known, settings: &settings::Settings) -> Result<String> {
    let now = now_ms();
    let outcome = probe::run(agent, &known.account, now);
    let mut changed = false;
    if let Outcome::Connected { limits, .. } = &outcome {
        let used = |list: &[accounts::Limit]| -> Vec<(String, i64)> {
            list.iter().map(|limit| (limit.window.clone(), limit.used.round() as i64)).collect()
        };
        changed = used(limits) != used(&known.limits);
        accounts::replace_limits(conn, &known.account.id, limits)?;
    }
    let mut next = policy::after(&outcome, &known.check, known.account.active, changed, settings, now);
    next.credential_mark = known.account.credential_mark;
    accounts::save_check(conn, &known.account.id, &next)?;
    Ok(next.outcome.unwrap_or_default())
}
