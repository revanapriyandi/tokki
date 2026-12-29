//! Akun Claude Code dari berkas login dan profilnya.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{Account, Credential, Origin};
use crate::db::accounts::Limit;
use crate::paths::home;
use crate::sources::{CLAUDE, parse_time};

pub fn discover() -> Vec<Account> {
    let config = read(".claude.json").unwrap_or_default();
    let login = read(".claude/.credentials.json").unwrap_or_default();
    let mut accounts: Vec<Account> =
        signed_in(&config["oauthAccount"], &login["claudeAiOauth"]).into_iter().collect();
    // Akun lain yang pernah masuk hanya tercatat namanya, tanpa login yang tersimpan.
    for (id, known) in config["knownAccounts"].as_object().into_iter().flatten() {
        let Some(email) = known["emailAddress"].as_str() else { continue };
        if accounts.iter().all(|account| account.email != email) {
            accounts.push(Account { id: format!("claude:{id}"), email: email.to_owned(), ..signed_out() });
        }
    }
    accounts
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
