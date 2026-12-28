//! Posisi baca terakhir untuk setiap berkas log.

use std::collections::HashMap;

use rusqlite::{Connection, Result, params};

#[derive(Debug, Clone, Default)]
pub struct FileMark {
    pub size: i64,
    pub mtime: i64,
    pub position: i64,
    pub state: String,
}

pub fn all(conn: &Connection) -> Result<HashMap<String, FileMark>> {
    let mut statement = conn.prepare("SELECT path, size, mtime, position, state FROM files")?;
    let rows = statement.query_map([], |row| {
        let mark =
            FileMark { size: row.get(1)?, mtime: row.get(2)?, position: row.get(3)?, state: row.get(4)? };
        Ok((row.get(0)?, mark))
    })?;
    rows.collect()
}

pub fn save(conn: &Connection, path: &str, mark: &FileMark) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO files (path, size, mtime, position, state) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![path, mark.size, mark.mtime, mark.position, mark.state],
    )?;
    Ok(())
}
