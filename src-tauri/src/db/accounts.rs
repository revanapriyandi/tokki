//! Limit, hasil cek, dan riwayat akun aktif.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Result, params};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub window: String,
    pub minutes: i64,
    pub used: f64,
    pub resets_at: Option<i64>,
    pub observed_at: i64,
    /// `api` dari penyedia, `log` dari log lokal, `cache` dari aplikasi lain.
    pub origin: String,
}

#[derive(Debug, Clone, Default)]
pub struct Check {
    pub enabled: bool,
    pub outcome: Option<String>,
    pub plan: Option<String>,
    pub checked_at: Option<i64>,
    pub next_at: i64,
    pub quiet_streak: i64,
    pub failures: i64,
    pub credential_mark: i64,
}

pub fn limits(conn: &Connection) -> Result<HashMap<String, Vec<Limit>>> {
    let mut statement = conn.prepare(
        "SELECT account, window, minutes, used, resets_at, observed_at, origin
         FROM limits ORDER BY account, minutes, window",
    )?;
    let mut rows = statement.query([])?;
    let mut grouped: HashMap<String, Vec<Limit>> = HashMap::new();
    while let Some(row) = rows.next()? {
        grouped.entry(row.get(0)?).or_default().push(Limit {
            window: row.get(1)?,
            minutes: row.get(2)?,
            used: row.get(3)?,
            resets_at: row.get(4)?,
            observed_at: row.get(5)?,
            origin: row.get(6)?,
        });
    }
    Ok(grouped)
}

/// Menyimpan limit hanya jika lebih baru dari yang sudah ada.
pub fn save_limits(conn: &Connection, account: &str, limits: &[Limit]) -> Result<()> {
    for limit in limits {
        conn.execute(
            "INSERT INTO limits (account, window, minutes, used, resets_at, observed_at, origin)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (account, window) DO UPDATE SET
                minutes = excluded.minutes, used = excluded.used, resets_at = excluded.resets_at,
                observed_at = excluded.observed_at, origin = excluded.origin
             WHERE excluded.observed_at >= observed_at",
            params![
                account,
                limit.window,
                limit.minutes,
                limit.used,
                limit.resets_at,
                limit.observed_at,
                limit.origin
            ],
        )?;
    }
    Ok(())
}

/// Jawaban penyedia bersifat lengkap, jadi jendela yang tidak lagi disebut ikut dihapus.
pub fn replace_limits(conn: &Connection, account: &str, limits: &[Limit]) -> Result<()> {
    conn.execute("DELETE FROM limits WHERE account = ?1", [account])?;
    save_limits(conn, account, limits)
}

pub fn checks(conn: &Connection) -> Result<HashMap<String, Check>> {
    let mut statement = conn.prepare(
        "SELECT account, enabled, outcome, plan, checked_at, next_at, quiet_streak, failures,
                credential_mark FROM checks",
    )?;
    let rows = statement.query_map([], |row| {
        let check = Check {
            enabled: row.get(1)?,
            outcome: row.get(2)?,
            plan: row.get(3)?,
            checked_at: row.get(4)?,
            next_at: row.get(5)?,
            quiet_streak: row.get(6)?,
            failures: row.get(7)?,
            credential_mark: row.get(8)?,
        };
        Ok((row.get(0)?, check))
    })?;
    rows.collect()
}

/// Tidak menyentuh `enabled`, karena itu milik pengguna.
pub fn save_check(conn: &Connection, account: &str, check: &Check) -> Result<()> {
    conn.execute(
        "INSERT INTO checks (account, outcome, plan, checked_at, next_at, quiet_streak, failures, credential_mark)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (account) DO UPDATE SET
            outcome = excluded.outcome, plan = excluded.plan, checked_at = excluded.checked_at,
            next_at = excluded.next_at, quiet_streak = excluded.quiet_streak,
            failures = excluded.failures, credential_mark = excluded.credential_mark",
        params![
            account,
            check.outcome,
            check.plan,
            check.checked_at,
            check.next_at,
            check.quiet_streak,
            check.failures,
            check.credential_mark
        ],
    )?;
    Ok(())
}

/// Menghapus limit dan hasil cek milik akun yang diputus.
pub fn forget(conn: &Connection, account: &str) -> Result<()> {
    conn.execute("DELETE FROM limits WHERE account = ?1", [account])?;
    conn.execute("DELETE FROM checks WHERE account = ?1", [account])?;
    Ok(())
}

pub fn set_enabled(conn: &Connection, account: &str, enabled: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO checks (account, enabled) VALUES (?1, ?2)
         ON CONFLICT (account) DO UPDATE SET enabled = excluded.enabled",
        params![account, enabled],
    )?;
    Ok(())
}

/// Mencatat pergantian akun aktif. `since` adalah batas aman paling awal untuk akun itu.
pub fn mark_active(conn: &Connection, tool: &str, account: &str, since: i64) -> Result<()> {
    let latest: Option<String> = conn
        .query_row(
            "SELECT account FROM active_accounts WHERE tool = ?1 ORDER BY since DESC LIMIT 1",
            [tool],
            |row| row.get(0),
        )
        .optional()?;
    if latest.as_deref() != Some(account) {
        conn.execute(
            "INSERT OR REPLACE INTO active_accounts (tool, since, account) VALUES (?1, ?2, ?3)",
            params![tool, since, account],
        )?;
    }
    Ok(())
}

pub fn active_at(conn: &Connection, tool: &str, ts: i64) -> Result<Option<String>> {
    conn.query_row(
        "SELECT account FROM active_accounts WHERE tool = ?1 AND since <= ?2 ORDER BY since DESC LIMIT 1",
        params![tool, ts],
        |row| row.get(0),
    )
    .optional()
}

/// Bernilai benar hanya pada panggilan pertama untuk kunci yang sama.
pub fn first_notice(conn: &Connection, key: &str) -> Result<bool> {
    Ok(conn.execute("INSERT OR IGNORE INTO notices (key) VALUES (?1)", [key])? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn older_limit_never_replaces_newer_one() {
        let conn = db::memory();
        let new = Limit {
            window: "five_hour".into(),
            minutes: 300,
            used: 40.0,
            resets_at: None,
            observed_at: 200,
            origin: "api".into(),
        };
        let old = Limit { used: 10.0, observed_at: 100, ..new.clone() };
        save_limits(&conn, "a", std::slice::from_ref(&new)).unwrap();
        save_limits(&conn, "a", &[old]).unwrap();
        assert_eq!(limits(&conn).unwrap()["a"], vec![new]);
    }

    #[test]
    fn events_before_the_switch_stay_with_the_old_account() {
        let conn = db::memory();
        mark_active(&conn, "codex", "a", 10).unwrap();
        mark_active(&conn, "codex", "a", 15).unwrap();
        mark_active(&conn, "codex", "b", 20).unwrap();
        assert_eq!(active_at(&conn, "codex", 5).unwrap(), None);
        assert_eq!(active_at(&conn, "codex", 19).unwrap().as_deref(), Some("a"));
        assert_eq!(active_at(&conn, "codex", 20).unwrap().as_deref(), Some("b"));
    }
}
