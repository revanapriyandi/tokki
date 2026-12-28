//! Database Copilot CLI: `~/.copilot/session-store.db`.

use std::path::PathBuf;

use rusqlite::Result;

use super::{COPILOT, clean_path, parse_time};
use crate::db::events::UsageEvent;
use crate::db::open_foreign;
use crate::paths::home;

pub fn path() -> PathBuf {
    home().join(".copilot/session-store.db")
}

const QUERY: &str = "
SELECT u.id, u.session_id, coalesce(s.cwd, ''), u.created_at, coalesce(u.model, 'unknown'),
       CAST(coalesce(u.input_tokens, 0) AS INTEGER), CAST(coalesce(u.cache_read_tokens, 0) AS INTEGER), CAST(coalesce(u.cache_write_tokens, 0) AS INTEGER),
       CAST(coalesce(u.output_tokens, 0) AS INTEGER), CAST(coalesce(u.reasoning_tokens, 0) AS INTEGER)
FROM assistant_usage_events u LEFT JOIN sessions s ON s.id = u.session_id
WHERE u.id > ?1";

pub fn read(after_id: i64) -> Result<(Vec<UsageEvent>, i64)> {
    let conn = open_foreign(&path())?;
    let mut statement = conn.prepare(QUERY)?;
    let mut rows = statement.query([after_id])?;
    let mut events = Vec::new();
    let mut latest = after_id;
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        latest = latest.max(id);
        let Some(ts) = parse_time(&row.get::<_, String>(3)?) else { continue };
        let (input, read, written): (i64, i64, i64) = (row.get(5)?, row.get(6)?, row.get(7)?);
        events.push(UsageEvent {
            key: format!("cp:{id}"),
            tool: COPILOT,
            model: row.get(4)?,
            session: row.get(1)?,
            project: clean_path(&row.get::<_, String>(2)?),
            ts,
            input: (input - read - written).max(0),
            cache_read: read,
            write_5m: written,
            write_1h: 0,
            output: row.get(8)?,
            thinking: row.get(9)?,
        });
    }
    Ok((events, latest))
}
