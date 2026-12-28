//! Masuk ke akun tambahan memakai CLI resmi, di folder terpisah agar login utama tidak berubah.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{claude, codex};
use crate::db::connections::Connection;
use crate::paths::{data_dir, now_ms};
use crate::sources::{CLAUDE, CODEX};
use crate::tools;

struct Cli {
    tool: &'static str,
    command: &'static str,
    arguments: &'static [&'static str],
    /// Variabel resmi yang menentukan folder kerja CLI.
    folder_variable: &'static str,
    file: &'static str,
}

const CLIS: [Cli; 2] = [
    Cli {
        tool: CODEX,
        command: "codex",
        // Login harus berupa berkas supaya bisa dibaca dari folder ini.
        arguments: &["login", "-c", "cli_auth_credentials_store=\"file\""],
        folder_variable: "CODEX_HOME",
        file: "auth.json",
    },
    Cli {
        tool: CLAUDE,
        command: "claude",
        arguments: &["auth", "login"],
        folder_variable: "CLAUDE_CONFIG_DIR",
        file: ".credentials.json",
    },
];

fn root() -> PathBuf {
    data_dir().join("accounts")
}

/// Menunggu sampai CLI selesai. `existing` diisi saat masuk ulang ke akun yang sama.
pub fn run(tool: &str, existing: Option<&Connection>) -> Result<Connection, Box<dyn Error>> {
    let tool = existing.map_or(tool, |connection| connection.tool.as_str());
    let cli = CLIS.iter().find(|cli| cli.tool == tool).ok_or("unsupportedTool")?;
    let program = tools::find_command(cli.command).ok_or("cliMissing")?;
    let folder = match existing.and_then(|connection| Path::new(&connection.location).parent()) {
        Some(folder) => folder.to_owned(),
        None => root().join(format!("{tool}-{}", now_ms())),
    };
    fs::create_dir_all(&folder)?;
    let mut command = Command::new(program);
    command.args(cli.arguments).env(cli.folder_variable, &folder);
    show_console(&mut command);
    let finished = command.status().is_ok_and(|status| status.success());
    let connection = finished.then(|| from_file(tool, &folder.join(cli.file), true)).flatten();
    if connection.is_none() && existing.is_none() {
        fs::remove_dir_all(&folder).ok();
    }
    let connection = connection.ok_or("loginIncomplete")?;
    if existing.is_some_and(|known| known.id != connection.id) {
        return Err("otherAccount".into());
    }
    Ok(connection)
}

/// Membuat koneksi dari berkas login yang sudah ada. Berkasnya hanya dibaca.
pub fn from_file(tool: &str, file: &Path, managed: bool) -> Option<Connection> {
    let account = match tool {
        CODEX => codex::from_file(file),
        CLAUDE => claude::from_file(file),
        _ => None,
    }?;
    Some(Connection {
        id: account.id,
        tool: tool.to_owned(),
        name: account.email,
        location: file.to_string_lossy().into_owned(),
        managed,
        created_at: now_ms(),
    })
}

/// Hanya folder yang dibuat Tokki sendiri yang boleh dihapus.
pub fn forget(connection: &Connection) {
    let folder = Path::new(&connection.location).parent();
    if let Some(folder) = folder.filter(|folder| connection.managed && folder.parent() == Some(&root())) {
        fs::remove_dir_all(folder).ok();
    }
}

/// CLI bisa meminta kode dari browser, jadi jendelanya perlu terlihat.
#[cfg(windows)]
fn show_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    command.creation_flags(CREATE_NEW_CONSOLE);
}

#[cfg(not(windows))]
fn show_console(_: &mut Command) {}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;

    use super::*;

    fn jwt(claims: serde_json::Value) -> String {
        format!("h.{}.s", URL_SAFE_NO_PAD.encode(claims.to_string()))
    }

    #[test]
    fn reads_login_files_without_touching_them() {
        let folder = std::env::temp_dir().join(format!("tokki-login-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let codex = folder.join("auth.json");
        let tokens = serde_json::json!({
            "access_token": jwt(serde_json::json!({"exp": 9_999_999_999_i64, "iat": 1})),
            "id_token": jwt(serde_json::json!({"email": "a@contoh.id"})),
            "account_id": "w1",
        });
        fs::write(&codex, serde_json::json!({ "tokens": tokens }).to_string()).unwrap();
        let connection = from_file(CODEX, &codex, false).unwrap();
        assert_eq!(
            (connection.id.as_str(), connection.name.as_str()),
            ("codex:w1:a@contoh.id", "a@contoh.id")
        );

        let claude = folder.join(".credentials.json");
        fs::write(&claude, r#"{"claudeAiOauth":{"accessToken":"t","expiresAt":5}}"#).unwrap();
        assert!(from_file(CLAUDE, &claude, false).is_none(), "tanpa profil, pemiliknya tidak diketahui");
        let profile = r#"{"oauthAccount":{"emailAddress":"b@contoh.id","accountUuid":"u"}}"#;
        fs::write(folder.join(".claude.json"), profile).unwrap();
        assert_eq!(from_file(CLAUDE, &claude, false).unwrap().id, "claude:u");
        assert!(from_file(CODEX, &claude, false).is_none());

        // Folder di luar folder akun Tokki tidak pernah dihapus.
        forget(&Connection { managed: true, ..connection });
        assert!(codex.exists());
        fs::remove_dir_all(folder).unwrap();
    }
}
