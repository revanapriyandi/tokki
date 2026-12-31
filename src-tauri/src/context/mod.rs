//! Isi konteks sesi terbaru, dan berkas memori yang dibaca alat AI.

pub mod checkup;
pub mod memory;
pub mod search;
pub mod sessions;
pub mod talks;

use rusqlite::{Connection, Result};
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub sessions: Vec<sessions::SessionContext>,
    pub files: Vec<memory::MemoryFile>,
}

pub fn report(conn: &Connection, disabled: &[String], now: i64) -> Result<Report> {
    let mut files = memory::find(conn, disabled)?;
    checkup::mark(&mut files, now);
    Ok(Report { sessions: sessions::recent(conn, now)?, files })
}
