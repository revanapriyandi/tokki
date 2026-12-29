//! Akun Codex: login aktif dan akun yang tersimpan di Codex Switcher.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{Account, Credential, Origin, jwt};
use crate::db::accounts::Limit;
use crate::paths::home;
use crate::sources::CODEX;
use crate::sources::codex::window_name;

const AUTH: &str = "https://api.openai.com/auth";
const PROFILE: &str = "https://api.openai.com/profile";

pub fn discover() -> Vec<Account> {
    let mut accounts: Vec<Account> = Vec::new();
    if let Some(auth) = read(".codex/auth.json") {
        accounts.extend(account(&auth["tokens"], "Codex", true));
    }
    for (found, _) in saved(&home()) {
        // Login aktif lebih segar daripada salinannya.
        if accounts.iter().all(|known| known.id != found.id) {
            accounts.push(found);
        }
    }
    accounts
}

/// Akun di Codex Switcher beserta tokennya.
pub fn saved(home: &Path) -> Vec<(Account, Value)> {
    let file = fs::read(home.join(".codex-switcher/accounts.json")).unwrap_or_default();
    let saved: Value = serde_json::from_slice(&file).unwrap_or_default();
    let entries = saved["accounts"].as_array().into_iter().flatten();
    entries
        .filter_map(|entry| {
            let tokens = &entry["auth_data"];
            Some((account(tokens, "Codex Switcher", false)?, tokens.clone()))
        })
        .collect()
}

/// Bentuk `auth.json` milik Codex untuk token yang disimpan aplikasi lain.
pub fn auth_file(mut tokens: Value) -> Value {
    if let Some(fields) = tokens.as_object_mut() {
        fields.remove("type");
    }
    serde_json::json!({ "auth_mode": "chatgpt", "OPENAI_API_KEY": null, "tokens": tokens })
}

fn account(tokens: &Value, source: &'static str, active: bool) -> Option<Account> {
    let token = tokens["access_token"].as_str()?;
    let access = jwt::claims(token)?;
    let identity = tokens["id_token"].as_str().and_then(jwt::claims).unwrap_or_default();
    let email = identity["email"].as_str().or(access[PROFILE]["email"].as_str())?;
    let workspace = tokens["account_id"].as_str().or(access[AUTH]["chatgpt_account_id"].as_str());
    // Satu workspace tim bisa dipakai beberapa orang, jadi email ikut menjadi identitas.
    let id = format!("codex:{}:{email}", workspace.unwrap_or("personal"));
    Some(Account {
        id,
        tool: CODEX,
        email: email.to_owned(),
        plan: access[AUTH]["chatgpt_plan_type"].as_str().map(str::to_owned),
        source,
        origin: Origin::Detected,
        active,
        disabled: false,
        credential: Some(Credential { token: token.to_owned(), workspace: workspace.map(str::to_owned) }),
        expires_at: access["exp"].as_i64().map(|seconds| seconds * 1000),
        credential_mark: access["iat"].as_i64().unwrap_or(0),
        cached_limits: Vec::new(),
    })
}

pub fn from_file(file: &Path) -> Option<Account> {
    let auth: Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    account(&auth["tokens"], "Codex", false)
}

fn read(path: &str) -> Option<Value> {
    serde_json::from_slice(&fs::read(home().join(path)).ok()?).ok()
}

pub fn limits(body: &Value, now: i64) -> Option<Vec<Limit>> {
    let rate = body.get("rate_limit")?;
    Some(
        ["primary_window", "secondary_window"]
            .iter()
            .filter_map(|name| {
                let window = &rate[*name];
                let minutes = window["limit_window_seconds"].as_i64()? / 60;
                Some(Limit {
                    window: window_name(minutes),
                    minutes,
                    used: window["used_percent"].as_f64()?,
                    resets_at: window["reset_at"].as_i64().map(|seconds| seconds * 1000),
                    observed_at: now,
                    origin: "api".into(),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_plans_may_have_one_window() {
        let body = serde_json::json!({"rate_limit": {
            "primary_window": {"used_percent": 12, "limit_window_seconds": 604800, "reset_at": 1799026170},
            "secondary_window": null
        }});
        let found = limits(&body, 1).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].window.as_str(), found[0].used), ("seven_day", 12.0));
    }
}
