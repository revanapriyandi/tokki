//! Akun AI yang terdaftar di laptop dan status koneksinya.

pub mod antigravity;
pub mod checker;
pub mod claude;
pub mod codex;
pub mod github;
pub mod jwt;
pub mod keys;
pub mod login;
pub mod policy;
pub mod probe;
pub mod switch;
pub mod vault;
pub mod view;

use std::path::Path;

use serde::Serialize;

use crate::db::accounts::Limit;
use crate::db::connections::Connection;
use crate::sources::{CODEX, COPILOT};

/// Rahasia ini sengaja tidak bisa ditulis sebagai JSON atau dicetak.
#[derive(Clone)]
pub struct Credential {
    pub token: String,
    pub workspace: Option<String>,
}

/// Dari mana Tokki mengenal sebuah akun.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Origin {
    /// Ditemukan sendiri, perlu dikonfirmasi pengguna.
    Detected,
    /// Masuk lewat Tokki memakai CLI resmi.
    Login,
    File,
    Key,
    /// Masuk dengan GitHub, untuk Copilot.
    Github,
}

#[derive(Clone)]
pub struct Account {
    pub id: String,
    pub tool: &'static str,
    pub email: String,
    pub plan: Option<String>,
    /// Aplikasi yang menyimpan login ini.
    pub source: &'static str,
    pub origin: Origin,
    /// Sedang dipakai oleh alatnya saat ini.
    pub active: bool,
    pub disabled: bool,
    pub credential: Option<Credential>,
    pub expires_at: Option<i64>,
    /// Berubah setiap kali login diperbarui.
    pub credential_mark: i64,
    /// Limit yang sudah disimpan aplikasi lain.
    pub cached_limits: Vec<Limit>,
}

/// Akun yang ditemukan sendiri di laptop ini.
pub fn discover() -> Vec<Account> {
    let mut accounts = Vec::new();
    accounts.extend(claude::discover());
    accounts.extend(codex::discover());
    accounts.extend(antigravity::discover());
    accounts
}

/// Ditambah akun yang dihubungkan pengguna. Akun yang sama hanya muncul sekali.
pub fn all(connections: &[Connection]) -> Vec<Account> {
    let mut accounts = discover();
    for connection in connections {
        let Some(account) = connected(connection) else { continue };
        match accounts.iter_mut().find(|known| known.id == account.id) {
            // Akun yang pernah terdeteksi tanpa login kini punya login, atau loginnya lebih baru daripada
            // salinan di aplikasi lain. Login yang sedang dipakai alatnya selalu yang terbaru.
            Some(known) if known.credential.is_none() || is_newer(&account, known) => {
                *known = Account { active: known.active, ..account };
            }
            Some(_) => {}
            None => accounts.push(account),
        }
    }
    accounts
}

fn is_newer(account: &Account, known: &Account) -> bool {
    !known.active && account.credential.is_some() && account.credential_mark > known.credential_mark
}

fn connected(connection: &Connection) -> Option<Account> {
    if connection.tool == COPILOT {
        return Some(github::account(connection));
    }
    if connection.tool == keys::CUSTOM {
        return Some(keys::custom_account(connection));
    }
    if connection.location.is_empty() {
        return keys::account(connection);
    }
    let file = Path::new(&connection.location);
    let origin = if connection.managed { Origin::Login } else { Origin::File };
    let account = if connection.tool == CODEX { codex::from_file(file) } else { claude::from_file(file) };
    match account {
        Some(account) if account.id == connection.id => Some(Account { origin, ..account }),
        // Berkasnya hilang, rusak, atau kini milik akun lain. Limit akun lain tidak boleh tercatat di sini,
        // jadi akun ini tampil tanpa login supaya bisa diperbaiki.
        _ => Some(Account {
            id: connection.id.clone(),
            tool: if connection.tool == CODEX { CODEX } else { crate::sources::CLAUDE },
            email: connection.name.clone(),
            origin,
            ..claude::signed_out()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_login_file_that_changes_owner_loses_its_credential() {
        let folder = std::env::temp_dir().join(format!("tokki-owner-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(".credentials.json");
        std::fs::write(&file, r#"{"claudeAiOauth":{"accessToken":"t"}}"#).unwrap();
        let owner = |id: &str| {
            let profile =
                format!(r#"{{"oauthAccount":{{"emailAddress":"{id}@contoh.id","accountUuid":"{id}"}}}}"#);
            std::fs::write(folder.join(".claude.json"), profile).unwrap();
        };
        owner("lama");
        let connection = login::from_file("claude", &file, false).unwrap();
        assert!(connected(&connection).unwrap().credential.is_some());

        owner("baru");
        let account = connected(&connection).unwrap();
        assert_eq!((account.id.as_str(), account.email.as_str()), ("claude:lama", "lama@contoh.id"));
        assert!(account.credential.is_none());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
