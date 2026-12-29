//! Database Hermes Agent: `state.db`.
//!
//! Hermes hanya menyimpan jumlah berjalan per sesi dan model. Selisihnya sejak pembacaan terakhir dicatat sebagai
//! satu kejadian, sehingga pemakaian baru masuk ke jam yang benar.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rusqlite::Result;

use super::{HERMES, clean_path};
use crate::db::events::UsageEvent;
use crate::db::files::FileMark;
use crate::db::open_foreign;
use crate::paths::home;

pub fn path() -> PathBuf {
    let folder = if cfg!(windows) { "AppData/Local/hermes" } else { ".hermes" };
    home().join(folder).join("state.db")
}

const QUERY: &str = "
SELECT u.session_id, u.model, u.billing_provider || '|' || u.billing_base_url || '|' || u.billing_mode || '|' || u.task,
       coalesce(s.cwd, ''), CAST(coalesce(u.last_seen, s.started_at, 0) * 1000 AS INTEGER),
       u.input_tokens, u.output_tokens, u.cache_read_tokens, u.cache_write_tokens, u.reasoning_tokens
FROM session_model_usage u LEFT JOIN sessions s ON s.id = u.session_id
WHERE coalesce(u.last_seen, s.started_at, 0) * 1000 >= ?1";

type Counts = [i64; 5];

pub fn read(path: &Path, mark: &FileMark) -> Result<(Vec<UsageEvent>, FileMark)> {
    let mut seen: BTreeMap<String, Counts> = serde_json::from_str(&mark.state).unwrap_or_default();
    let conn = open_foreign(path)?;
    let mut statement = conn.prepare(QUERY)?;
    let mut rows = statement.query([mark.position])?;
    let mut events = Vec::new();
    let mut latest = mark.position;
    while let Some(row) = rows.next()? {
        let (session, model, route): (String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
        let ts: i64 = row.get(4)?;
        let counts: Counts = [row.get(5)?, row.get(6)?, row.get(7)?, row.get(8)?, row.get(9)?];
        latest = latest.max(ts);
        let key = format!("{session}|{model}|{route}");
        let before = seen.insert(key.clone(), counts).unwrap_or_default();
        // Jumlah yang menyusut berarti sesinya diulang dari nol.
        let restarted = counts.iter().zip(before).any(|(now, old)| *now < old);
        let new = |index: usize| counts[index] - if restarted { 0 } else { before[index] };
        if (0..counts.len()).all(|index| new(index) == 0) {
            continue;
        }
        events.push(UsageEvent {
            key: format!("hm:{key}:{ts}"),
            tool: HERMES,
            model,
            session,
            project: clean_path(&row.get::<_, String>(3)?),
            ts,
            input: new(0),
            output: new(1),
            cache_read: new(2),
            write_5m: new(3),
            write_1h: 0,
            thinking: new(4),
        });
    }
    let state = serde_json::to_string(&seen).unwrap_or_default();
    Ok((events, FileMark { position: latest, state, ..mark.clone() }))
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::*;

    #[test]
    fn running_totals_become_separate_events() {
        let path = std::env::temp_dir().join(format!("tokki-hermes-{}.db", std::process::id()));
        std::fs::remove_file(&path).ok();
        let db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE sessions (id TEXT, cwd TEXT, started_at REAL);
             CREATE TABLE session_model_usage (session_id TEXT, model TEXT, billing_provider TEXT, billing_base_url TEXT,
                billing_mode TEXT, task TEXT, input_tokens INTEGER, output_tokens INTEGER, cache_read_tokens INTEGER,
                cache_write_tokens INTEGER, reasoning_tokens INTEGER, last_seen REAL);
             INSERT INTO sessions VALUES ('s', '/kerja', 1);
             INSERT INTO session_model_usage VALUES ('s', 'm', '', '', '', '', 100, 10, 50, 0, 4, 1000.5);",
        )
        .unwrap();
        let (first, mark) = read(&path, &FileMark::default()).unwrap();
        assert_eq!((first.len(), first[0].input, first[0].ts), (1, 100, 1_000_500));
        assert!(read(&path, &mark).unwrap().0.is_empty(), "tanpa perubahan, tidak ada kejadian baru");

        db.execute_batch("UPDATE session_model_usage SET input_tokens = 130, last_seen = 2000").unwrap();
        let (second, _) = read(&path, &mark).unwrap();
        assert_eq!((second.len(), second[0].input, second[0].output, second[0].ts), (1, 30, 0, 2_000_000));
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
