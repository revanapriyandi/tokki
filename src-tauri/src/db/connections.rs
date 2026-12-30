//! Akun yang dihubungkan pengguna sendiri, dan persetujuan untuk mengecek sebuah akun.
//!
//! Kunci API tidak ada di sini. Kuncinya disimpan di brankas kredensial sistem operasi.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection as Database, Result, params};

#[derive(Debug, Clone, PartialEq)]
pub struct Connection {
    pub id: String,
    /// Alat (`claude`, `codex`) atau penyedia kunci API (`openai-api`, dan lainnya).
    pub tool: String,
    pub name: String,
    /// Berkas login. Kosong untuk kunci API.
    pub location: String,
    /// Foldernya dibuat Tokki, jadi ikut dihapus saat akun diputus.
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

/// Akun yang dihapus dari daftar, tetapi masih ditemukan di alat aslinya.
pub fn removed(db: &Database) -> Result<HashSet<String>> {
    let mut statement = db.prepare("SELECT account FROM removed_accounts")?;
    statement.query_map([], |row| row.get(0))?.collect()
}

pub fn set_removed(db: &Database, account: &str, is_removed: bool) -> Result<()> {
    let change = if is_removed {
        "INSERT OR IGNORE INTO removed_accounts (account) VALUES (?1)"
    } else {
        "DELETE FROM removed_accounts WHERE account = ?1"
    };
    db.execute(change, [account]).map(drop)
}

pub fn restore_all(db: &Database) -> Result<()> {
    db.execute("DELETE FROM removed_accounts", []).map(drop)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_removed_account_stays_removed_until_it_is_restored() {
        let db = crate::db::memory();
        set_removed(&db, "codex:a", true).unwrap();
        set_removed(&db, "codex:a", true).unwrap();
        set_removed(&db, "codex:b", true).unwrap();
        set_removed(&db, "codex:b", false).unwrap();
        assert_eq!(removed(&db).unwrap(), HashSet::from(["codex:a".to_owned()]));
        restore_all(&db).unwrap();
        assert!(removed(&db).unwrap().is_empty());
    }
}
