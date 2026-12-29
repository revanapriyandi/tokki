//! Keadaan sinkronisasi: sumber yang dibaca, kapan terakhir berubah, dan membaca ulang semuanya.

use std::path::PathBuf;

use rusqlite::{Connection, Result};
use serde::Serialize;

use crate::db::settings::{self, Settings};
use crate::sources::{self, claude, codex, copilot, gemini, hermes, opencode, pi, qwen};
use crate::usage::price_update;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub tool: &'static str,
    pub location: String,
    /// Lognya ada di komputer ini.
    pub present: bool,
    pub enabled: bool,
    pub requests: i64,
    pub last_used: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub sources: Vec<Source>,
    pub database_bytes: u64,
    pub prices_updated_at: Option<i64>,
    pub accounts_checked_at: Option<i64>,
}

fn locations() -> [(&'static str, PathBuf); 9] {
    let [codex, _] = codex::roots();
    [
        (sources::CLAUDE, claude::root()),
        (sources::CODEX, codex),
        (sources::OPENCODE, opencode::path()),
        (sources::COPILOT, copilot::path()),
        (sources::GEMINI, gemini::root()),
        (sources::QWEN, qwen::root()),
        (sources::KILO, opencode::kilo_path()),
        (sources::HERMES, hermes::path()),
        (sources::PI, pi::root()),
    ]
}

pub fn status(conn: &Connection, database: &std::path::Path, settings: &Settings) -> Result<Status> {
    let mut statement = conn.prepare("SELECT tool, count(*), max(ts) FROM events GROUP BY tool")?;
    let counted = statement
        .query_map([], |row| Ok((row.get::<_, String>(0)?, (row.get(1)?, row.get(2)?))))?
        .collect::<Result<std::collections::HashMap<_, (i64, Option<i64>)>>>()?;
    let sources = locations().map(|(tool, path)| {
        let (requests, last_used) = counted.get(tool).copied().unwrap_or_default();
        Source {
            tool,
            present: path.exists(),
            location: path.components().collect::<PathBuf>().to_string_lossy().into_owned(),
            enabled: !settings.disabled_sources.iter().any(|one| one == tool),
            requests,
            last_used,
        }
    });
    let time = |key| -> Result<Option<i64>> {
        Ok(settings::read_value(conn, key)?.and_then(|text| text.parse().ok()))
    };
    Ok(Status {
        sources: sources.into(),
        // Catatan terbaru SQLite ada di berkas `-wal` sebelum dipindahkan.
        database_bytes: ["", "-wal"]
            .iter()
            .filter_map(|end| std::fs::metadata(format!("{}{end}", database.display())).ok())
            .map(|meta| meta.len())
            .sum(),
        prices_updated_at: time(price_update::UPDATED_AT)?,
        accounts_checked_at: conn.query_row("SELECT max(checked_at) FROM checks", [], |row| row.get(0))?,
    })
}

/// Melupakan posisi baca, sehingga semua log dibaca lagi dari awal. Catatan yang ada tidak dihapus, karena log
/// aslinya mungkin sudah dibersihkan alatnya.
pub fn forget_positions(conn: &Connection) -> Result<()> {
    // Hermes hanya menyimpan jumlah berjalan, jadi membacanya dari awal akan menghitungnya dua kali.
    let keep = hermes::path().to_string_lossy().into_owned();
    conn.execute("DELETE FROM files WHERE path <> ?1", [keep])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, files};

    #[test]
    fn reading_again_keeps_the_running_totals_of_hermes() {
        let conn = db::memory();
        let hermes = hermes::path().to_string_lossy().into_owned();
        for path in ["a.jsonl", hermes.as_str()] {
            files::save(&conn, path, &files::FileMark::default()).unwrap();
        }
        forget_positions(&conn).unwrap();
        assert_eq!(files::all(&conn).unwrap().into_keys().collect::<Vec<_>>(), [hermes]);
    }
}
