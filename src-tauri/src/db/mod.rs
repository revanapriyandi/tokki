//! Database SQLite lokal. Tidak pernah memuat kredensial atau isi percakapan.

pub mod accounts;
pub mod connections;
pub mod events;
pub mod files;
pub mod settings;

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, Result};

const SCHEMA: &str = include_str!("schema.sql");

pub fn migrate(path: &Path) -> Result<()> {
    let conn = open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.execute_batch(SCHEMA)
}

pub fn open(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(Duration::from_secs(10))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    Ok(conn)
}

/// Membuka database milik aplikasi lain tanpa kemungkinan mengubahnya.
pub fn open_foreign(path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.busy_timeout(Duration::from_secs(2))?;
    Ok(conn)
}

#[cfg(test)]
pub fn memory() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(SCHEMA).unwrap();
    conn
}
