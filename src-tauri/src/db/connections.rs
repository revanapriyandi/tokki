//! Akun yang dihubungkan pengguna sendiri, dan persetujuan untuk mengecek sebuah akun.
//!
//! Kunci API tidak ada di sini. Kuncinya disimpan di brankas kredensial sistem operasi.

use std::collections::HashMap;

use rusqlite::{Connection as Database, Result, params};

#[derive(Debug, Clone, PartialEq)]
pub struct Connection {
    pub id: String,
    /// Alat (`claude`, `codex`) atau penyedia kunci API (`openai-api`, dan lainnya).
    pub tool: String,
    pub name: String,
    /// Berkas login. Kosong untuk kunci API.
    pub location: String,
    /// Foldernya dibuat Meteran, jadi ikut dihapus saat akun diputus.
    pub managed: bool,
    pub created_at: i64,
}

pub fn list(db: &Database) -> Result<Vec<Connection>> {
    let mut statement = db.prepare(
        "SELECT id, tool, name, location, managed, created_at FROM connections ORDER BY created_at",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(Connection {
            id: row.get(0)?,
            tool: row.get(1)?,
            name: row.get(2)?,
            location: row.get(3)?,
            managed: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn save(db: &Database, connection: &Connection) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO connections (id, tool, name, location, managed, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            connection.id,
            connection.tool,
            connection.name,
            connection.location,
            connection.managed,
            connection.created_at
        ],
    )?;
    Ok(())
}

pub fn remove(db: &Database, id: &str) -> Result<()> {
    db.execute("DELETE FROM connections WHERE id = ?1", [id])?;
    Ok(())
}

pub fn consents(db: &Database) -> Result<HashMap<String, bool>> {
    let mut statement = db.prepare("SELECT account, allowed FROM consents")?;
    statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect()
}

pub fn set_consent(db: &Database, account: &str, allowed: bool) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO consents (account, allowed) VALUES (?1, ?2)",
        params![account, allowed],
    )?;
    Ok(())
}
