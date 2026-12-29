//! Alat yang benar-benar sedang bekerja, dilihat dari log dan bukan dari akun yang sedang masuk.

use rusqlite::{Connection, Result, params};
use serde::Serialize;

/// Jeda berpikir atau membaca hasil sering beberapa menit, jadi alatnya masih dianggap dipakai selama ini.
/// Sepadan dengan `LIVE_MS` di `useLiveTools.ts`.
pub const LIVE_MS: i64 = 10 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTool {
    pub tool: String,
    pub last_used: i64,
    /// Model dan proyek pada permintaan terakhir.
    pub model: String,
    pub project: String,
}

/// Beberapa alat bisa dipakai bersamaan. Yang terakhir bekerja ada di depan.
pub fn tools(conn: &Connection, now: i64) -> Result<Vec<LiveTool>> {
    // SQLite mengambil kolom lain dari baris yang memuat nilai `max`.
    let mut statement = conn.prepare(
        "SELECT tool, max(ts), model, project FROM events WHERE ts > ?1 AND ts <= ?2 GROUP BY tool ORDER BY 2 DESC",
    )?;
    // Jam laptop bisa sedikit tertinggal dari waktu di log.
    let rows = statement.query_map(params![now - LIVE_MS, now + LIVE_MS], |row| {
        Ok(LiveTool { tool: row.get(0)?, last_used: row.get(1)?, model: row.get(2)?, project: row.get(3)? })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn several_tools_can_be_live_and_idle_ones_are_not() {
        let conn = db::memory();
        let now = 100 * LIVE_MS;
        let event = |key: &str, tool, ago: i64, model: &str| UsageEvent {
            key: key.into(),
            tool,
            ts: now - ago,
            model: model.into(),
            input: 1,
            ..Default::default()
        };
        let all = [
            event("1", "claude", 60_000, "lama"),
            event("2", "claude", 1_000, "baru"),
            event("3", "codex", 5_000, "c"),
            event("4", "opencode", LIVE_MS + 1, "o"),
        ];
        db::events::upsert(&conn, &all).unwrap();
        let live = tools(&conn, now).unwrap();
        let names: Vec<_> = live.iter().map(|one| (one.tool.as_str(), one.model.as_str())).collect();
        assert_eq!(names, [("claude", "baru"), ("codex", "c")]);
    }
}
