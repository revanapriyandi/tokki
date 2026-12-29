//! Database OpenCode: `~/.local/share/opencode/opencode.db`, dan Kilo Code yang memakai bentuk yang sama.

use std::path::{Path, PathBuf};

use rusqlite::Result;

use super::clean_path;
use crate::db::events::UsageEvent;
use crate::db::open_foreign;
use crate::paths::home;

pub fn path() -> PathBuf {
    home().join(".local/share/opencode/opencode.db")
}

pub fn kilo_path() -> PathBuf {
    home().join(".local/share/kilo/kilo.db")
}

const QUERY: &str = "
SELECT m.id, m.session_id, coalesce(s.directory, ''), m.time_created, m.time_updated,
       coalesce(json_extract(m.data, '$.modelID'), 'unknown'),
       CAST(coalesce(json_extract(m.data, '$.tokens.input'), 0) AS INTEGER),
       CAST(coalesce(json_extract(m.data, '$.tokens.cache.read'), 0) AS INTEGER),
       CAST(coalesce(json_extract(m.data, '$.tokens.cache.write'), 0) AS INTEGER),
       CAST(coalesce(json_extract(m.data, '$.tokens.output'), 0) AS INTEGER),
       CAST(coalesce(json_extract(m.data, '$.tokens.reasoning'), 0) AS INTEGER)
FROM message m LEFT JOIN session s ON s.id = m.session_id
WHERE m.time_updated >= ?1 AND json_extract(m.data, '$.role') = 'assistant'";

/// Mengembalikan kejadian baru dan waktu ubah terakhir sebagai penanda baca berikutnya.
pub fn read(path: &Path, tool: &'static str, since: i64) -> Result<(Vec<UsageEvent>, i64)> {
    let conn = open_foreign(path)?;
    let mut statement = conn.prepare(QUERY)?;
    let mut rows = statement.query([since])?;
    let mut events = Vec::new();
    let mut latest = since;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let thinking: i64 = row.get(10)?;
        latest = latest.max(row.get(4)?);
        events.push(UsageEvent {
            // Awalan lama dipertahankan agar kejadian yang sudah tercatat tidak dihitung dua kali.
            key: if tool == super::OPENCODE { format!("oc:{id}") } else { format!("{tool}:{id}") },
            tool,
            model: row.get(5)?,
            session: row.get(1)?,
            project: clean_path(&row.get::<_, String>(2)?),
            ts: row.get(3)?,
            input: row.get(6)?,
            cache_read: row.get(7)?,
            write_5m: row.get(8)?,
            write_1h: 0,
            // OpenCode mencatat reasoning terpisah dari output.
            output: row.get::<_, i64>(9)? + thinking,
            thinking,
        });
    }
    Ok((events, latest))
}
