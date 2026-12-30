//! Mengganti akun yang dipakai Codex atau Claude Code, hanya atas pilihan pengguna.
//!
//! Login yang sedang dipakai disimpan dulu di folder Tokki, karena alatnya memperbarui token dan salinan lama
//! tidak lagi berlaku. Tokki tidak pernah berpindah akun sendiri untuk melewati limit.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{Map, Value, json};

use super::{Account, Origin, claude, codex, login};
use crate::db::connections::Connection;
use crate::paths::now_ms;
use crate::sources::{CLAUDE, CODEX};

/// Dua perpindahan bersamaan bisa menukar cadangan yang salah.
static TURN: Mutex<()> = Mutex::new(());

const CREDENTIALS: &str = ".credentials.json";
const PROFILE: &str = ".claude.json";
const LOGIN: &str = "claudeAiOauth";
const OWNER: &str = "oauthAccount";

type Outcome<T> = Result<T, &'static str>;

pub fn is_supported(account: &Account) -> bool {
    matches!(account.tool, CODEX | CLAUDE)
        && !account.active
        && !account.disabled
        // Login Claude Code yang tersimpan di tempat aslinya sudah menjadi login terminalnya.
        && !(account.tool == CLAUDE && account.origin == Origin::Detected)
        && account.credential.is_some()
}

/// Mengembalikan koneksi untuk akun yang baru ditinggalkan, supaya bisa dipakai lagi nanti.
pub fn run(
    home: &Path,
    storage: &Path,
    connections: &[Connection],
    target: &Account,
) -> Outcome<Option<Connection>> {
    let _turn = TURN.lock().unwrap();
    let folder = |account: &Account| {
        let known = connections.iter().find(|one| one.managed && one.id == account.id);
        let folder = known.and_then(|one| Path::new(&one.location).parent()).map(Path::to_owned);
        folder.unwrap_or_else(|| storage.join(format!("{}-{}", account.tool, now_ms())))
    };
    let source = connections.iter().find(|one| one.id == target.id).map(|one| PathBuf::from(&one.location));
    match target.tool {
        CODEX => use_codex(home, source.as_deref(), target, folder),
        CLAUDE => use_claude(home, source.as_deref().ok_or("loginMissing")?, folder),
        _ => Err("unsupportedTool"),
    }
}

fn use_codex(
    home: &Path,
    source: Option<&Path>,
    target: &Account,
    folder: impl Fn(&Account) -> PathBuf,
) -> Outcome<Option<Connection>> {
    let base = home.join(".codex");
    let settings = fs::read_to_string(base.join("config.toml")).unwrap_or_default();
    // Login yang disimpan di brankas sistem tidak dibaca dari berkas, jadi menggantinya tidak berpengaruh.
    if settings
        .lines()
        .any(|line| line.trim_start().starts_with("cli_auth_credentials_store") && !line.contains("\"file\""))
    {
        return Err("systemStore");
    }
    let from_file = source.and_then(|file| Some((codex::from_file(file)?, read(file).ok()??)));
    let saved = codex::saved(home).into_iter().map(|(account, tokens)| (account, codex::auth_file(tokens)));
    let (_, wanted) = from_file
        .into_iter()
        .chain(saved)
        .filter(|(account, _)| account.id == target.id)
        .max_by_key(|(account, _)| account.credential_mark)
        .ok_or("loginMissing")?;

    let live = base.join("auth.json");
    let kept = match read(&live)? {
        Some(current) => {
            let file = folder(&codex::from_file(&live).ok_or("currentUnknown")?).join("auth.json");
            write(&file, &current)?;
            login::from_file(CODEX, &file, true)
        }
        None => None,
    };
    write(&live, &wanted)?;
    Ok(kept)
}

/// Berkas Claude Code juga memuat login konektor dan pengaturan lain, jadi hanya bagian akunnya yang diganti.
fn use_claude(
    home: &Path,
    source: &Path,
    folder: impl Fn(&Account) -> PathBuf,
) -> Outcome<Option<Connection>> {
    let wanted = read(source)?.ok_or("loginMissing")?;
    let owner = claude::profile_beside(source).ok_or("loginMissing")?;
    if !wanted[LOGIN].is_object() || !owner[OWNER].is_object() {
        return Err("loginMissing");
    }
    let (live, live_profile) = (home.join(".claude").join(CREDENTIALS), home.join(PROFILE));
    let mut credentials = read(&live)?.unwrap_or_else(|| json!({}));
    let mut profile = read(&live_profile)?.unwrap_or_else(|| json!({}));

    let kept = if credentials[LOGIN].is_object() {
        let mark = |id: &Value| id["accountUuid"].as_str().map(str::to_owned);
        let owners = (mark(&credentials[LOGIN]), mark(&profile[OWNER]));
        if matches!(&owners, (Some(login), Some(owner)) if login != owner) {
            return Err("currentUnknown");
        }
        let current = claude::from_file(&live).ok_or("currentUnknown")?;
        let folder = folder(&current);
        write(&folder.join(PROFILE), &json!({ OWNER: profile[OWNER] }))?;
        write(&folder.join(CREDENTIALS), &json!({ LOGIN: credentials[LOGIN] }))?;
        login::from_file(CLAUDE, &folder.join(CREDENTIALS), true)
    } else {
        None
    };

    let before = credentials.clone();
    part(&mut credentials)?.insert(LOGIN.into(), wanted[LOGIN].clone());
    part(&mut profile)?.insert(OWNER.into(), owner[OWNER].clone());
    write(&live, &credentials)?;
    if let Err(error) = write(&live_profile, &profile) {
        // Login dan profil yang berbeda pemilik membuat Claude Code bingung, jadi keduanya dikembalikan.
        write(&live, &before)?;
        return Err(error);
    }
    Ok(kept)
}

fn part(value: &mut Value) -> Outcome<&mut Map<String, Value>> {
    value.as_object_mut().ok_or("currentUnknown")
}

/// `None` bila berkasnya memang tidak ada. Berkas yang rusak tidak boleh ditimpa.
fn read(path: &Path) -> Outcome<Option<Value>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|_| "currentUnknown"),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("currentUnknown"),
    }
}

/// Ditulis ke berkas sementara lalu ditukar, jadi isinya tidak pernah setengah jadi.
fn write(path: &Path, value: &Value) -> Outcome<()> {
    // Tautan simbolis tetap dipertahankan: yang diganti adalah berkas tujuannya.
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let folder = path.parent().ok_or("writeFailed")?;
    let draft = path.with_extension(format!("tokki-{}", now_ms()));
    let result = fs::create_dir_all(folder)
        .and_then(|()| private_file(&draft))
        .and_then(|mut file| {
            file.write_all(&serde_json::to_vec_pretty(value)?)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&draft, &path));
    result.map_err(|_| {
        fs::remove_file(&draft).ok();
        "writeFailed"
    })
}

fn private_file(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;

    use super::*;

    struct Home(PathBuf);
    impl Home {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("tokki-switch-{name}-{}", std::process::id()));
            fs::remove_dir_all(&path).ok();
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn put(&self, name: &str, value: Value) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, value.to_string()).unwrap();
            path
        }
        fn get(&self, name: &str) -> Value {
            read(&self.0.join(name)).unwrap().unwrap()
        }
    }
    impl Drop for Home {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    fn tokens(name: &str, issued: i64) -> Value {
        let jwt = |claims: Value| format!("h.{}.s", URL_SAFE_NO_PAD.encode(claims.to_string()));
        json!({
            "id_token": jwt(json!({"email": format!("{name}@contoh.id")})),
            "access_token": jwt(json!({"exp": 9_999_999_999_i64, "iat": issued})),
            "refresh_token": format!("segar-{name}-{issued}"), "account_id": name,
        })
    }

    #[test]
    fn codex_round_trip_keeps_the_freshest_login_of_both_accounts() {
        let home = Home::new("codex");
        let storage = home.0.join("simpan");
        home.put(".codex/auth.json", json!({"tokens": tokens("a", 5), "last_refresh": "x"}));
        let mut entry = tokens("b", 1);
        entry["type"] = "chatgpt".into();
        home.put(".codex-switcher/accounts.json", json!({"accounts": [{"auth_data": entry}]}));
        let b = codex::saved(&home.0).remove(0).0;

        let kept = run(&home.0, &storage, &[], &b).unwrap().unwrap();
        assert_eq!((kept.id.as_str(), kept.managed), ("codex:a:a@contoh.id", true));
        let live = home.get(".codex/auth.json");
        assert_eq!(live["tokens"]["refresh_token"], "segar-b-1");
        assert!(live["tokens"].get("type").is_none());

        // Codex memperbarui token `b` selama dipakai. Token barunya harus ikut tersimpan.
        home.put(".codex/auth.json", json!({"tokens": tokens("b", 9)}));
        let a = codex::from_file(Path::new(&kept.location)).unwrap();
        let connections = [kept];
        let second = run(&home.0, &storage, &connections, &a).unwrap().unwrap();
        assert_eq!(home.get(".codex/auth.json")["last_refresh"], "x");
        let connections = [second];
        run(&home.0, &storage, &connections, &b).unwrap();
        assert_eq!(home.get(".codex/auth.json")["tokens"]["refresh_token"], "segar-b-9");
    }

    #[test]
    fn an_unrecognized_codex_login_is_never_overwritten() {
        let home = Home::new("kunci");
        home.put(".codex/auth.json", json!({"OPENAI_API_KEY": "rahasia"}));
        home.put(".codex-switcher/accounts.json", json!({"accounts": [{"auth_data": tokens("b", 1)}]}));
        let b = codex::saved(&home.0).remove(0).0;
        assert_eq!(run(&home.0, &home.0, &[], &b), Err("currentUnknown"));
        assert_eq!(home.get(".codex/auth.json")["OPENAI_API_KEY"], "rahasia");

        fs::write(home.0.join(".codex/config.toml"), "cli_auth_credentials_store = \"keyring\"").unwrap();
        assert_eq!(run(&home.0, &home.0, &[], &b), Err("systemStore"));
    }

    fn claude_login(name: &str) -> (Value, Value) {
        let login = json!({"accessToken": name, "refreshToken": name, "expiresAt": 5, "accountUuid": name});
        (login, json!({"emailAddress": format!("{name}@contoh.id"), "accountUuid": name}))
    }

    #[test]
    fn claude_keeps_connector_logins_and_settings() {
        let home = Home::new("claude");
        let storage = home.0.join("simpan");
        let ((a, a_owner), (b, b_owner)) = (claude_login("a"), claude_login("b"));
        let connectors = json!({"figma": {"token": "f"}});
        home.put(".claude/.credentials.json", json!({"mcpOAuth": connectors, LOGIN: a}));
        home.put(".claude.json", json!({"projects": {"x": 1}, OWNER: a_owner}));
        let file = home.put("b/.credentials.json", json!({ LOGIN: b }));
        home.put("b/.claude.json", json!({ OWNER: b_owner }));
        let connection = login::from_file(CLAUDE, &file, true).unwrap();
        let target = claude::from_file(&file).unwrap();

        let kept = run(&home.0, &storage, &[connection], &target).unwrap().unwrap();
        assert_eq!(kept.id, "claude:a");
        let (credentials, profile) = (home.get(".claude/.credentials.json"), home.get(".claude.json"));
        assert_eq!(
            (&credentials["mcpOAuth"], &credentials[LOGIN]["accessToken"]),
            (&connectors, &json!("b"))
        );
        assert_eq!((&profile["projects"]["x"], &profile[OWNER]["accountUuid"]), (&json!(1), &json!("b")));
        // Cadangan hanya memuat akunnya, bukan login konektor.
        let saved = read(Path::new(&kept.location)).unwrap().unwrap();
        assert_eq!((saved.get("mcpOAuth"), &saved[LOGIN]["accessToken"]), (None, &json!("a")));
    }

    #[test]
    fn a_broken_claude_profile_stops_the_switch_before_any_write() {
        let home = Home::new("rusak");
        let ((a, _), (b, b_owner)) = (claude_login("a"), claude_login("b"));
        home.put(".claude/.credentials.json", json!({ LOGIN: a }));
        fs::write(home.0.join(".claude.json"), "{setengah").unwrap();
        let file = home.put("b/.credentials.json", json!({ LOGIN: b }));
        home.put("b/.claude.json", json!({ OWNER: b_owner }));
        let connection = login::from_file(CLAUDE, &file, true).unwrap();
        let target = claude::from_file(&file).unwrap();
        assert_eq!(run(&home.0, &home.0, &[connection], &target), Err("currentUnknown"));
        assert_eq!(home.get(".claude/.credentials.json")[LOGIN]["accessToken"], "a");
    }
}
