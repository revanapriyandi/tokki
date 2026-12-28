//! Penyimpanan kejadian pemakaian token.

use rusqlite::{Connection, Result, params};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsageEvent {
    pub key: String,
    pub tool: &'static str,
    pub model: String,
    pub session: String,
    pub project: String,
    pub ts: i64,
    /// Input yang tidak berasal dari cache.
    pub input: i64,
    pub cache_read: i64,
    pub write_5m: i64,
    pub write_1h: i64,
    /// Seluruh output, termasuk `thinking`.
    pub output: i64,
    pub thinking: i64,
}

/// Jauh di atas permintaan terbesar yang wajar. Tanpa batas ini, satu angka rusak dari penyedia pihak ketiga
/// membuat penjumlahan SQLite meluap dan seluruh ringkasan gagal.
const MAX_TOKENS: i64 = 1_000_000_000;

/// Baris berulang untuk pesan yang sama digabung: angka terbesar dan waktu paling awal yang dipakai.
const UPSERT: &str = "
INSERT INTO events (key, tool, model, session, project, account, ts,
                    input, cache_read, write_5m, write_1h, output, thinking)
VALUES (?1, ?2, ?3, ?4, ?5,
        (SELECT account FROM active_accounts WHERE tool = ?2 AND since <= ?6
         ORDER BY since DESC LIMIT 1),
        ?6, ?7, ?8, ?9, ?10, ?11, ?12)
ON CONFLICT (key) DO UPDATE SET
    session    = CASE WHEN excluded.ts < ts THEN excluded.session ELSE session END,
    project    = CASE WHEN excluded.ts < ts THEN excluded.project ELSE project END,
    model      = CASE WHEN excluded.ts < ts THEN excluded.model ELSE model END,
    ts         = min(ts, excluded.ts),
    input      = max(input, excluded.input),
    cache_read = max(cache_read, excluded.cache_read),
    write_5m   = max(write_5m, excluded.write_5m),
    write_1h   = max(write_1h, excluded.write_1h),
    output     = max(output, excluded.output),
    thinking   = max(thinking, excluded.thinking)";

pub fn upsert(conn: &Connection, events: &[UsageEvent]) -> Result<()> {
    let mut statement = conn.prepare_cached(UPSERT)?;
    let sane = |tokens: i64| tokens.clamp(0, MAX_TOKENS);
    for event in events {
        statement.execute(params![
            event.key,
            event.tool,
            event.model,
            event.session,
            event.project,
            event.ts,
            sane(event.input),
            sane(event.cache_read),
            sane(event.write_5m),
            sane(event.write_1h),
            sane(event.output),
            sane(event.thinking),
        ])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn absurd_counts_cannot_break_the_totals() {
        let conn = db::memory();
        let broken = UsageEvent { key: "a".into(), tool: "claude", input: i64::MAX, ..Default::default() };
        let other = UsageEvent { key: "b".into(), output: -5, ..broken.clone() };
        upsert(&conn, &[broken, other]).unwrap();
        let total: i64 =
            conn.query_row("SELECT sum(input) + sum(output) FROM events", [], |r| r.get(0)).unwrap();
        assert_eq!(total, 2 * MAX_TOKENS);
    }

    #[test]
    fn repeated_lines_keep_earliest_time_and_largest_count() {
        let conn = db::memory();
        let first = UsageEvent { key: "a".into(), tool: "claude", ts: 20, output: 5, ..Default::default() };
        let second = UsageEvent { ts: 10, output: 3, session: "asal".into(), ..first.clone() };
        upsert(&conn, &[first, second]).unwrap();

        let row: (i64, i64, i64, String) = conn
            .query_row("SELECT count(*), ts, output, session FROM events", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .unwrap();
        assert_eq!(row, (1, 10, 5, "asal".into()));
    }
}
