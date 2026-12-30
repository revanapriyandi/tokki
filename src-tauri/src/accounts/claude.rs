//! Akun Claude Code dari berkas login dan profilnya.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{Account, Credential, Origin};
use crate::db::accounts::Limit;
use crate::paths::{claude_desktop_dir, home, now_ms};
use crate::sources::claude::{self, Seen};
use crate::sources::{CLAUDE, parse_time};
use crate::usage::live::LIVE_MS;

pub fn discover() -> Vec<Account> {
    let config = read(".claude.json").unwrap_or_default();
    let login = read(".claude/.credentials.json").unwrap_or_default();
    let desktop = desktop_account();
    find(&config, &login, desktop.as_deref(), claude::seen(), now_ms())
}

/// Akun yang sedang masuk di Claude Desktop, bila aplikasinya pernah menjalankan Claude Code dengan akun itu.
fn desktop_account() -> Option<String> {
    let folder = claude_desktop_dir();
    let config: Value = serde_json::from_slice(&fs::read(folder.join("config.json")).ok()?).ok()?;
    let id = config["lastKnownAccountUuid"].as_str()?;
    let is_plain = !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    (is_plain && folder.join("claude-code-sessions").join(id).is_dir()).then(|| id.to_owned())
}

fn find(config: &Value, login: &Value, desktop: Option<&str>, seen: Seen, now: i64) -> Vec<Account> {
    let mut accounts: Vec<Account> =
        signed_in(&config["oauthAccount"], &login["claudeAiOauth"]).into_iter().collect();
    if let Some(desktop) = desktop {
        let expired = accounts.first().is_none_or(|one| one.expires_at.is_none_or(|time| time <= now));
        let (in_desktop, in_terminal) = in_use(seen, expired, now);
        accounts.iter_mut().for_each(|account| account.active = in_terminal);
        let id = format!("claude:{desktop}");
        if let Some(same) = accounts.iter_mut().find(|account| account.id == id) {
            same.active = true;
        } else {
            let email = config["knownAccounts"][desktop]["emailAddress"].as_str().unwrap_or("Claude Desktop");
            let account = Account { id, email: email.to_owned(), source: "Claude Desktop", ..signed_out() };
            accounts.push(Account { active: in_desktop, ..account });
        }
    }
    // Akun lain yang pernah masuk hanya tercatat namanya, tanpa login yang tersimpan.
    for (id, known) in config["knownAccounts"].as_object().into_iter().flatten() {
        let Some(email) = known["emailAddress"].as_str() else { continue };
        let id = format!("claude:{id}");
        if accounts.iter().all(|account| account.email != email && account.id != id) {
            accounts.push(Account { id, email: email.to_owned(), ..signed_out() });
        }
    }
    accounts
}

/// Apakah akun di Claude Desktop dan di terminal sedang dipakai. Yang baru saja bekerja sama-sama dihitung.
fn in_use(seen: Seen, terminal_expired: bool, now: i64) -> (bool, bool) {
    let recent = |time: i64| now - time < LIVE_MS;
    match (recent(seen.desktop), recent(seen.terminal)) {
        (false, false) if seen.desktop == seen.terminal => (terminal_expired, !terminal_expired),
        (false, false) => (seen.desktop > seen.terminal, seen.terminal > seen.desktop),
        both => both,
    }
}

pub fn signed_out() -> Account {
    Account {
        id: String::new(),
        tool: CLAUDE,
        email: String::new(),
        plan: None,
        source: "Claude Code",
        origin: Origin::Detected,
        active: false,
        disabled: false,
        credential: None,
        expires_at: None,
        credential_mark: 0,
        cached_limits: Vec::new(),
    }
}

/// Profil ada di samping berkas login, atau satu tingkat di atasnya untuk folder bawaan.
pub fn profile_beside(file: &Path) -> Option<Value> {
    let folder = file.parent()?;
    [Some(folder), folder.parent()]
        .into_iter()
        .flatten()
        .find_map(|folder| serde_json::from_slice(&fs::read(folder.join(".claude.json")).ok()?).ok())
}

pub fn from_file(file: &Path) -> Option<Account> {
    let login: Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    let profile = profile_beside(file)?;
    let account = signed_in(&profile["oauthAccount"], &login["claudeAiOauth"])?;
    account.credential.is_some().then_some(Account { active: false, ..account })
}

fn signed_in(profile: &Value, login: &Value) -> Option<Account> {
    let email = profile["emailAddress"].as_str()?;
    let expires_at = login["expiresAt"].as_i64();
    Some(Account {
        id: format!("claude:{}", profile["accountUuid"].as_str().unwrap_or(email)),
        email: email.to_owned(),
        plan: login["subscriptionType"].as_str().map(str::to_owned),
        active: true,
        credential: login["accessToken"]
            .as_str()
            .map(|token| Credential { token: token.to_owned(), workspace: None }),
        expires_at,
        credential_mark: expires_at.unwrap_or(0),
        ..signed_out()
    })
}

fn read(path: &str) -> Option<Value> {
    serde_json::from_slice(&fs::read(home().join(path)).ok()?).ok()
}

const WINDOWS: [(&str, i64); 4] =
    [("five_hour", 300), ("seven_day", 10_080), ("seven_day_opus", 10_080), ("seven_day_sonnet", 10_080)];

pub fn limits(body: &Value, now: i64) -> Option<Vec<Limit>> {
    let found: Vec<Limit> = WINDOWS
        .iter()
        .filter_map(|(name, minutes)| {
            let window = &body[*name];
            let used = window["utilization_precise"].as_f64().or(window["utilization"].as_f64())?;
            Some(Limit {
                window: (*name).into(),
                minutes: *minutes,
                used,
                resets_at: window["resets_at"].as_str().and_then(parse_time),
                observed_at: now,
                origin: "api".into(),
            })
        })
        .collect();
    (!found.is_empty()).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_account_in_claude_desktop_is_told_apart_from_the_terminal() {
        let hour = 3_600_000;
        let now = 100 * hour;
        let config = serde_json::json!({
            "oauthAccount": {"emailAddress": "terminal@contoh.id", "accountUuid": "t"},
            "knownAccounts": {"d": {"emailAddress": "desktop@contoh.id"}},
        });
        let active = |desktop, seen, expires_at: i64| {
            let login = serde_json::json!({"claudeAiOauth": {"accessToken": "a", "expiresAt": expires_at}});
            let all = find(&config, &login, desktop, seen, now).into_iter();
            all.filter(|one| one.active).map(|one| one.email).collect::<Vec<_>>()
        };
        let seen = |desktop, terminal| Seen { desktop, terminal };
        let (fresh, stale) = (now + hour, now - hour);
        assert_eq!(active(None, seen(0, 0), stale), ["terminal@contoh.id"]);
        // Login terminal yang sudah lama mati tidak mungkin sedang bekerja.
        assert_eq!(active(Some("d"), seen(0, 0), stale), ["desktop@contoh.id"]);
        assert_eq!(active(Some("d"), seen(0, 0), fresh), ["terminal@contoh.id"]);
        assert_eq!(active(Some("d"), seen(now, 0), fresh), ["desktop@contoh.id"]);
        assert_eq!(active(Some("d"), seen(now, now), fresh), ["terminal@contoh.id", "desktop@contoh.id"]);
        assert_eq!(active(Some("d"), seen(now - 2 * hour, now - hour), fresh), ["terminal@contoh.id"]);
        // Akun yang sama di kedua tempat hanya muncul sekali.
        assert_eq!(active(Some("t"), seen(now, 0), stale), ["terminal@contoh.id"]);
    }

    #[test]
    fn reads_only_windows_that_apply() {
        let body = serde_json::json!({
            "five_hour": {"utilization": 0.0, "resets_at": null},
            "seven_day": {"utilization": 99.0, "utilization_precise": 98.9, "resets_at": "2026-12-30T08:00:00+00:00"},
            "seven_day_opus": null
        });
        let found = limits(&body, 1).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!((found[1].used, found[1].resets_at), (98.9, Some(1_798_617_600_000)));
        assert!(limits(&serde_json::json!({"error": "x"}), 1).is_none());
    }
}
