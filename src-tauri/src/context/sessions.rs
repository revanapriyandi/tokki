//! Seberapa penuh konteks setiap sesi, dilihat dari panjang prompt terakhirnya.

use std::collections::BTreeMap;

use rusqlite::{Connection, Result, params};
use serde::Serialize;

use crate::db::settings;
use crate::usage::live::LIVE_MS;
use crate::usage::pricing;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const MOST: i64 = 8;
/// Subagen memakai nama sesi yang sama dengan prompt yang jauh lebih pendek, jadi yang diambil adalah
/// prompt terpanjang di menit-menit terakhir. Sesudah konteksnya diringkas, angkanya turun dalam waktu ini.
const LATEST_MS: i64 = 5 * 60_000;
const WINDOWS: &str = "contextWindows";

/// Batas input setiap model, dari daftar publik yang sama dengan harganya.
pub type Windows = BTreeMap<String, i64>;

pub fn load_windows(conn: &Connection) -> Result<Windows> {
    let text = settings::read_value(conn, WINDOWS)?;
    Ok(text.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default())
}

pub fn save_windows(conn: &Connection, windows: &Windows) -> Result<()> {
    settings::write_value(conn, WINDOWS, &serde_json::to_string(windows).expect("batas selalu bisa ditulis"))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionContext {
    pub id: String,
    pub tool: String,
    pub model: String,
    pub project: String,
    pub last_used: i64,
    pub tokens: i64,
    /// Kosong bila batas modelnya tidak dikenal, atau ternyata sudah terlewati.
    pub window: Option<i64>,
}

impl SessionContext {
    /// Bagian konteks yang sudah terisi, dalam persen. Kosong bila sesinya sudah ditinggalkan.
    pub fn live_percent(&self, now: i64) -> Option<f64> {
        let window = self.window.filter(|_| now - self.last_used < LIVE_MS)?;
        Some(self.tokens as f64 / window as f64 * 100.0)
    }
}

/// Sesi 24 jam terakhir, yang paling baru dipakai di depan.
pub fn recent(conn: &Connection, now: i64) -> Result<Vec<SessionContext>> {
    let windows = load_windows(conn)?;
    // Hermes hanya mencatat jumlah per sesi, jadi panjang promptnya tidak diketahui.
    // SQLite mengambil kolom lain dari baris yang memuat nilai `max`.
    let mut statement = conn.prepare(
        "WITH latest AS (
             SELECT session, tool, max(ts) AS last FROM events
             WHERE ts > ?1 AND session <> '' AND tool <> 'hermes'
             GROUP BY session, tool ORDER BY last DESC LIMIT ?2)
         SELECT e.session, e.tool, e.model, e.project, latest.last,
                max(e.input + e.cache_read + e.write_5m + e.write_1h)
         FROM latest JOIN events e
              ON e.session = latest.session AND e.tool = latest.tool AND e.ts > latest.last - ?3 AND e.ts > ?1 - ?3
         GROUP BY e.session, e.tool ORDER BY latest.last DESC",
    )?;
    let rows = statement.query_map(params![now - DAY_MS, MOST, LATEST_MS], |row| {
        let (model, tokens): (String, i64) = (row.get(2)?, row.get(5)?);
        let window = pricing::search(&model, |name| windows.get(name).copied());
        Ok(SessionContext {
            id: row.get(0)?,
            tool: row.get(1)?,
            project: row.get(3)?,
            last_used: row.get(4)?,
            window: window.filter(|most| tokens <= *most),
            model,
            tokens,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn a_short_subagent_prompt_does_not_hide_the_main_context() {
        let conn = db::memory();
        let now = 100 * DAY_MS;
        let event = |session: &str, seconds_ago: i64, model: &str, cache_read| UsageEvent {
            key: format!("{session}{seconds_ago}"),
            tool: "claude",
            session: session.into(),
            model: model.into(),
            ts: now - seconds_ago * 1000,
            cache_read,
            output: 999,
            ..Default::default()
        };
        let all = [
            event("a", 3600, "m-1", 190_000),
            event("a", 60, "m-1", 80_000),
            event("a", 5, "m-kecil", 9_000),
            event("b", 90, "m-asing", 70_000),
            event("lama", 2 * 86_400, "m-1", 1),
        ];
        db::events::upsert(&conn, &all).unwrap();
        save_windows(&conn, &Windows::from([("m-1".into(), 200_000)])).unwrap();
        let found = recent(&conn, now).unwrap();
        let short: Vec<_> = found.iter().map(|one| (&*one.id, &*one.model, one.tokens, one.window)).collect();
        assert_eq!(short, [("a", "m-1", 80_000, Some(200_000)), ("b", "m-asing", 70_000, None)]);
    }
}
