//! Bentuk akun yang aman ditampilkan: tanpa kredensial.

use std::collections::HashMap;

use rusqlite::{Connection, Result};
use serde::Serialize;

use super::policy::{Facts, REJECTED, REQUESTED};
use super::{Account, Origin, all};
use crate::db::accounts::{self, Check, History, Limit};
use crate::db::connections;
use crate::paths::now_ms;
use crate::usage::live;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub id: String,
    pub tool: &'static str,
    pub email: String,
    pub plan: Option<String>,
    pub source: &'static str,
    pub origin: Origin,
    /// `None` berarti belum pernah dikonfirmasi pengguna.
    pub allowed: Option<bool>,
    pub active: bool,
    pub auto_check: bool,
    pub checkable: bool,
    /// Bisa dijadikan akun yang dipakai alatnya.
    pub switchable: bool,
    pub status: String,
    pub checked_at: Option<i64>,
    pub next_at: Option<i64>,
    pub expires_at: Option<i64>,
    pub limits: Vec<Limit>,
    /// Titik `(waktu, persen)` untuk setiap jendela limit.
    pub history: History,
}

impl AccountView {
    /// Pembeda antarakun di pemberitahuan. Kosong bila pengguna menyamarkan email.
    pub fn email_hint(&self, hidden: bool) -> String {
        if hidden { String::new() } else { self.email.clone() }
    }
}

pub struct Known {
    pub account: Account,
    pub check: Check,
    pub limits: Vec<Limit>,
    pub history: History,
    pub allowed: Option<bool>,
    /// Akunnya sedang dipakai, dan alatnya sedang bekerja menurut lognya.
    pub working: bool,
}

/// Jendela limit terpanjang yang dikenal adalah 30 hari.
const HISTORY_MS: i64 = 31 * 24 * 60 * 60 * 1000;

/// Menggabungkan akun yang ditemukan dengan hasil cek yang tersimpan.
pub fn known(conn: &Connection) -> Result<Vec<Known>> {
    let mut checks: HashMap<String, Check> = accounts::checks(conn)?;
    let mut limits = accounts::limits(conn)?;
    let mut history = accounts::history(conn, now_ms() - HISTORY_MS)?;
    let consents = connections::consents(conn)?;
    let removed = connections::removed(conn)?;
    let live = live::tools(conn, now_ms())?;
    Ok(all(&connections::list(conn)?)
        .into_iter()
        .filter(|account| !removed.contains(&account.id))
        .map(|account| Known {
            check: checks.remove(&account.id).unwrap_or(Check { enabled: true, ..Default::default() }),
            limits: limits.remove(&account.id).unwrap_or_else(|| account.cached_limits.clone()),
            history: history.remove(&account.id).unwrap_or_default(),
            allowed: consents.get(&account.id).copied(),
            working: account.active && live.iter().any(|one| one.tool == account.tool),
            account,
        })
        .collect())
}

impl Known {
    pub fn facts(&self, now: i64) -> Facts {
        let logged = self.limits.iter().filter(|limit| limit.origin == "log");
        Facts {
            allowed: self.allowed == Some(true),
            has_credential: self.account.credential.is_some(),
            expires_at: self.account.expires_at,
            credential_mark: self.account.credential_mark,
            log_seen_at: logged.map(|limit| limit.observed_at).max(),
            working: self.working,
            reset: self.limits.iter().any(|limit| {
                let checked = self.check.checked_at.unwrap_or(i64::MAX);
                self.account.active && limit.resets_at.is_some_and(|time| checked < time && time <= now)
            }),
        }
    }

    fn status(&self, now: i64) -> String {
        let account = &self.account;
        let new_login = self.check.credential_mark != account.credential_mark;
        if account.disabled {
            return "disabled".into();
        }
        // Limit yang disimpan aplikasi lain bisa ditampilkan tanpa login, asal pengguna menyetujuinya.
        let cached = !account.cached_limits.is_empty();
        if account.credential.is_none() && !cached {
            return "signedOut".into();
        }
        if self.allowed != Some(true) {
            return if self.allowed.is_none() { "pending" } else { "declined" }.into();
        }
        if account.credential.is_none() {
            return "connected".into();
        }
        if account.expires_at.is_some_and(|time| time <= now) {
            return "expired".into();
        }
        match self.check.outcome.as_deref() {
            Some(REJECTED) if new_login => "unchecked".into(),
            Some(outcome) => outcome.into(),
            // Limit dari log membuktikan akun ini baru saja dipakai.
            None if self.facts(now).log_seen_at.is_some() => "connected".into(),
            None => "unchecked".into(),
        }
    }

    pub fn view(self, now: i64) -> AccountView {
        let status = self.status(now);
        let requested = self.check.next_at == REQUESTED;
        let scheduled =
            requested || self.check.enabled && self.check.next_at > 0 && self.check.next_at < i64::MAX;
        AccountView {
            status,
            auto_check: self.check.enabled,
            checkable: super::policy::can_send(&self.facts(now), &self.check, now),
            switchable: super::switch::is_supported(&self.account),
            checked_at: self.check.checked_at,
            next_at: scheduled.then_some(self.check.next_at),
            plan: self.check.plan.or(self.account.plan),
            id: self.account.id,
            tool: self.account.tool,
            email: self.account.email,
            source: self.account.source,
            origin: self.account.origin,
            allowed: self.allowed,
            active: self.account.active,
            expires_at: self.account.expires_at,
            limits: self.limits,
            history: self.history,
        }
    }
}

pub fn list(conn: &Connection) -> Result<Vec<AccountView>> {
    let now = now_ms();
    Ok(known(conn)?.into_iter().map(|known| known.view(now)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::claude::signed_out;

    #[test]
    fn saved_limits_wait_for_consent_instead_of_looking_signed_out() {
        let limit = Limit {
            window: "Gemini".into(),
            minutes: 0,
            used: 40.0,
            resets_at: None,
            observed_at: 1,
            origin: "cache".into(),
        };
        let status = |cached_limits: Vec<Limit>, allowed| {
            let account = Account { cached_limits, expires_at: Some(1), ..signed_out() };
            let (check, history) = (Check::default(), History::default());
            Known { account, check, limits: Vec::new(), history, allowed, working: false }.status(10)
        };
        assert_eq!(status(vec![limit.clone()], None), "pending");
        assert_eq!(status(vec![limit], Some(true)), "connected");
        assert_eq!(status(Vec::new(), None), "signedOut");
    }
}
