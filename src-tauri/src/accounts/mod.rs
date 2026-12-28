//! Akun AI yang terdaftar di laptop dan status koneksinya.

pub mod antigravity;
pub mod checker;
pub mod claude;
pub mod codex;
pub mod jwt;
pub mod keys;
pub mod login;
pub mod policy;
pub mod probe;
pub mod vault;
pub mod view;

use std::path::Path;

use serde::Serialize;

use crate::db::accounts::Limit;
use crate::db::connections::Connection;
use crate::sources::CODEX;

/// Rahasia ini sengaja tidak bisa ditulis sebagai JSON atau dicetak.
#[derive(Clone)]
pub struct Credential {
    pub token: String,
    pub workspace: Option<String>,
}

/// Dari mana Meteran mengenal sebuah akun.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Origin {
    /// Ditemukan sendiri, perlu dikonfirmasi pengguna.
    Detected,
    /// Masuk lewat Meteran memakai CLI resmi.
    Login,
    File,
    Key,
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
            // Akun yang pernah terdeteksi tanpa login kini punya login.
            Some(known) if known.credential.is_none() => *known = account,
            Some(_) => {}
            None => accounts.push(account),
        }
    }
    accounts
}

fn connected(connection: &Connection) -> Option<Account> {
    if connection.location.is_empty() {
        return keys::account(connection);
    }
    let file = Path::new(&connection.location);
    let origin = if connection.managed { Origin::Login } else { Origin::File };
    let account = if connection.tool == CODEX { codex::from_file(file) } else { claude::from_file(file) };
    match account {
        Some(account) => Some(Account { id: connection.id.clone(), origin, ..account }),
        // Berkasnya hilang atau rusak: akun tetap terlihat supaya bisa diperbaiki.
        None => Some(Account {
            id: connection.id.clone(),
            tool: if connection.tool == CODEX { CODEX } else { crate::sources::CLAUDE },
            email: connection.name.clone(),
            origin,
            ..claude::signed_out()
        }),
    }
}
