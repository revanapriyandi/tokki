//! Aturan kapan sebuah akun boleh dicek.
//!
//! Tujuannya agar beban ke penyedia tetap kecil dan wajar: jarang, bergiliran, dan berhenti saat diminta.
//! Tokki tidak menyamar sebagai aplikasi lain dan tidak berpindah akun untuk melewati limit.

use crate::db::accounts::{Check, Limit};
use crate::db::settings::Settings;

const MINUTE: i64 = 60_000;
/// Selama alatnya bekerja, limit akunnya dicek sesering ini supaya angkanya tetap sesuai.
const WORKING: i64 = 5 * MINUTE;
const DAY: i64 = 24 * 60 * MINUTE;
const MAX_DOUBLINGS: i64 = 3;

pub const CONNECTED: &str = "connected";
pub const RATE_LIMITED: &str = "rateLimited";
pub const REJECTED: &str = "rejected";
pub const UNREACHABLE: &str = "unreachable";
pub const UNREADABLE: &str = "unreadable";

/// Nilai `next_at` untuk akun yang ceknya diminta pengguna lewat "Cek semua akun".
pub const REQUESTED: i64 = 1;

pub enum Outcome {
    Connected {
        limits: Vec<Limit>,
        plan: Option<String>,
    },
    RateLimited {
        retry_after_ms: Option<i64>,
    },
    Rejected,
    Unreachable,
    /// Jawaban diterima, tetapi bentuknya tidak lagi dikenali.
    Unreadable,
}

/// Keadaan akun yang menentukan apakah ia boleh dicek.
#[derive(Clone, Copy)]
pub struct Facts {
    /// Pengguna sudah menyetujui akun ini. Tanpa ini tidak ada permintaan apa pun.
    pub allowed: bool,
    pub has_credential: bool,
    pub expires_at: Option<i64>,
    pub credential_mark: i64,
    /// Waktu limit terakhir yang terbaca dari log lokal.
    pub log_seen_at: Option<i64>,
    /// Akun ini sedang dipakai alatnya, dan alatnya sedang bekerja.
    pub working: bool,
    /// Sebuah limit sudah direset sejak cek terakhir, jadi angkanya pasti berubah.
    pub reset: bool,
}

fn interval(facts: &Facts, settings: &Settings) -> i64 {
    let usual = settings.interval_minutes * MINUTE;
    if facts.working { usual.min(WORKING) } else { usual }
}

pub fn can_send(facts: &Facts, check: &Check, now: i64) -> bool {
    let expired = facts.expires_at.is_some_and(|time| time <= now);
    let refused =
        check.outcome.as_deref() == Some(REJECTED) && check.credential_mark == facts.credential_mark;
    let cooling = check.outcome.as_deref() == Some(RATE_LIMITED) && now < check.next_at;
    facts.allowed && facts.has_credential && !expired && !refused && !cooling
}

pub fn is_due(facts: &Facts, check: &Check, settings: &Settings, now: i64) -> bool {
    let interval = interval(facts, settings);
    // Log lokal yang masih segar sudah memuat limit, jadi permintaan tidak diperlukan.
    let fresh = facts.log_seen_at.is_some_and(|time| now - time < interval);
    let new_login =
        check.outcome.as_deref() == Some(REJECTED) && check.credential_mark != facts.credential_mark;
    // Permintaan pengguna tetap dijalankan walau cek otomatisnya mati atau lognya masih segar.
    let requested = check.next_at == REQUESTED;
    // Jadwalnya dibuat saat alatnya masih diam, jadi dimajukan. Cek yang gagal tetap menunggu gilirannya.
    let soon = check.outcome.as_deref() == Some(CONNECTED)
        && check.checked_at.is_some_and(|time| facts.working && now - time >= interval || facts.reset);
    can_send(facts, check, now)
        && (requested || check.enabled && !fresh && (new_login || soon || now >= check.next_at))
}

/// Menentukan giliran berikutnya. `changed` berarti angka limit berbeda dari cek sebelumnya.
pub fn after(
    outcome: &Outcome,
    check: &Check,
    active: bool,
    changed: bool,
    settings: &Settings,
    now: i64,
) -> Check {
    let interval = settings.interval_minutes * MINUTE;
    let mut next = Check { checked_at: Some(now), ..check.clone() };
    match outcome {
        Outcome::Connected { plan, .. } => {
            next.outcome = Some(CONNECTED.into());
            next.plan = plan.clone().or(next.plan);
            next.failures = 0;
            next.quiet_streak =
                if changed || active { 0 } else { (check.quiet_streak + 1).min(MAX_DOUBLINGS) };
            next.next_at = now + (interval << next.quiet_streak);
        }
        Outcome::RateLimited { retry_after_ms } => {
            next.outcome = Some(RATE_LIMITED.into());
            next.failures = check.failures + 1;
            let backoff = (interval << next.failures.min(MAX_DOUBLINGS + 2)).min(DAY);
            next.next_at = now + backoff.max(retry_after_ms.unwrap_or(0));
        }
        Outcome::Rejected => {
            next.outcome = Some(REJECTED.into());
            next.failures = check.failures + 1;
            next.next_at = i64::MAX;
        }
        Outcome::Unreachable | Outcome::Unreadable => {
            let unreachable = matches!(outcome, Outcome::Unreachable);
            next.outcome = Some(if unreachable { UNREACHABLE } else { UNREADABLE }.into());
            next.failures = check.failures + 1;
            next.next_at = now + (interval << next.failures.min(MAX_DOUBLINGS)).min(DAY);
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 60 * MINUTE;

    fn facts() -> Facts {
        Facts {
            allowed: true,
            has_credential: true,
            expires_at: Some(100 * HOUR),
            credential_mark: 1,
            log_seen_at: None,
            working: false,
            reset: false,
        }
    }

    fn check() -> Check {
        Check { enabled: true, credential_mark: 1, ..Default::default() }
    }

    fn connected() -> Outcome {
        Outcome::Connected { limits: Vec::new(), plan: None }
    }

    #[test]
    fn unchanged_idle_accounts_are_checked_less_often() {
        let settings = Settings::default();
        let mut state = check();
        for expected in [2, 4, 8, 8] {
            state = after(&connected(), &state, false, false, &settings, 0);
            assert_eq!(state.next_at, expected * HOUR);
        }
        assert_eq!(after(&connected(), &state, false, true, &settings, 0).next_at, HOUR);
        assert_eq!(after(&connected(), &state, true, false, &settings, 0).next_at, HOUR);
    }

    #[test]
    fn retry_after_is_always_respected() {
        let settings = Settings::default();
        let limited = Outcome::RateLimited { retry_after_ms: Some(50 * HOUR) };
        let state = after(&limited, &check(), false, false, &settings, 0);
        assert_eq!(state.next_at, 50 * HOUR);
        // Klik manual pun menunggu.
        assert!(!can_send(&facts(), &state, 49 * HOUR));
        assert!(can_send(&facts(), &state, 50 * HOUR));
    }

    #[test]
    fn rejected_login_waits_for_a_new_credential() {
        let settings = Settings::default();
        let state = after(&Outcome::Rejected, &check(), false, false, &settings, 0);
        assert!(!is_due(&facts(), &state, &settings, 90 * HOUR));
        assert!(is_due(&Facts { credential_mark: 2, ..facts() }, &state, &settings, HOUR));
    }

    #[test]
    fn no_request_when_expired_disabled_or_recently_logged() {
        let settings = Settings::default();
        assert!(is_due(&facts(), &check(), &settings, HOUR));
        assert!(!is_due(&facts(), &check(), &settings, 100 * HOUR));
        assert!(!is_due(&facts(), &Check { enabled: false, ..check() }, &settings, HOUR));
        assert!(!can_send(&Facts { allowed: false, ..facts() }, &check(), HOUR));
        let logged = Facts { log_seen_at: Some(HOUR), ..facts() };
        assert!(!is_due(&logged, &check(), &settings, HOUR + 5 * MINUTE));
    }

    #[test]
    fn a_working_account_is_checked_every_few_minutes() {
        let settings = Settings::default();
        let done = after(&connected(), &check(), true, false, &settings, HOUR);
        let working = Facts { working: true, ..facts() };
        assert!(!is_due(&working, &done, &settings, HOUR + 4 * MINUTE));
        assert!(is_due(&working, &done, &settings, HOUR + 5 * MINUTE));
        assert!(!is_due(&facts(), &done, &settings, HOUR + 5 * MINUTE));
        assert!(is_due(&Facts { reset: true, ..facts() }, &done, &settings, HOUR + MINUTE));
        // Diminta berhenti sebentar tetap dipatuhi, walau alatnya sedang bekerja.
        let limited =
            after(&Outcome::RateLimited { retry_after_ms: None }, &done, true, false, &settings, HOUR);
        assert!(!is_due(&working, &limited, &settings, 2 * HOUR));
    }

    #[test]
    fn a_requested_check_runs_even_when_automatic_checks_would_not() {
        let settings = Settings::default();
        let asked = Check { enabled: false, next_at: REQUESTED, ..check() };
        let logged = Facts { log_seen_at: Some(HOUR), ..facts() };
        assert!(is_due(&logged, &asked, &settings, HOUR));
        assert!(!is_due(&Facts { allowed: false, ..facts() }, &asked, &settings, HOUR));
        let done = after(&connected(), &asked, false, false, &settings, HOUR);
        assert!(!is_due(&facts(), &done, &settings, 90 * HOUR));
    }
}
