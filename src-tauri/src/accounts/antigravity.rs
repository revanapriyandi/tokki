//! Akun Antigravity Tools. Hanya data tersimpan yang dibaca, tanpa permintaan ke Google.

use std::collections::BTreeMap;
use std::fs;

use serde_json::Value;

use super::{Account, Origin};
use crate::db::accounts::Limit;
use crate::paths::home;
use crate::sources::{ANTIGRAVITY, parse_time};

pub fn discover() -> Vec<Account> {
    let Ok(entries) = fs::read_dir(home().join(".antigravity_tools/accounts")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .filter_map(|entry| account(&serde_json::from_slice(&fs::read(entry.path()).ok()?).ok()?))
        .collect()
}

fn account(saved: &Value) -> Option<Account> {
    let quota = &saved["quota"];
    Some(Account {
        id: format!("antigravity:{}", saved["id"].as_str()?),
        tool: ANTIGRAVITY,
        email: saved["email"].as_str()?.to_owned(),
        plan: quota["subscription_tier"].as_str().map(str::to_owned),
        source: "Antigravity Tools",
        origin: Origin::Detected,
        active: false,
        disabled: saved["disabled"].as_bool().unwrap_or(false),
        credential: None,
        expires_at: saved["token"]["expiry_timestamp"].as_i64().map(|seconds| seconds * 1000),
        credential_mark: 0,
        cached_limits: cached(quota),
    })
}

/// Sumbernya menyimpan persentase sisa, sedangkan Meteran menampilkan persentase terpakai.
/// Beberapa model berbagi nama yang sama. Yang paling banyak terpakai mewakili semuanya.
fn cached(quota: &Value) -> Vec<Limit> {
    let observed_at = quota["last_updated"].as_i64().unwrap_or(0) * 1000;
    let mut limits: BTreeMap<String, Limit> = BTreeMap::new();
    for model in quota["models"].as_array().into_iter().flatten() {
        let Some(name) = model["display_name"].as_str().or(model["name"].as_str()) else { continue };
        let Some(left) = model["percentage"].as_f64() else { continue };
        let used = 100.0 - left;
        if limits.get(name).is_some_and(|known| known.used >= used) {
            continue;
        }
        let limit = Limit {
            window: name.to_owned(),
            minutes: 0,
            used,
            resets_at: model["reset_time"].as_str().and_then(parse_time),
            observed_at,
            origin: "cache".into(),
        };
        limits.insert(name.to_owned(), limit);
    }
    limits.into_values().collect()
}
