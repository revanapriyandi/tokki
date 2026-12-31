//! Masuk ke akun tambahan dengan OAuth lewat CLI resmi, di folder terpisah agar login utama tidak berubah.

use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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

pub fn root() -> PathBuf {
    data_dir().join("accounts")
}

const TIMEOUT: Duration = Duration::from_secs(10 * 60);
const POLL: Duration = Duration::from_millis(200);
/// Hanya halaman login resmi yang ditampilkan ke pengguna.
const LOGIN_PAGES: [&str; 3] = ["https://auth.openai.com/", "https://claude.ai/", "https://claude.com/"];

/// Login yang sedang menunggu pengguna di browser.
#[derive(Default)]
pub struct Session {
    input: Mutex<Option<ChildStdin>>,
    cancelled: AtomicBool,
}

impl Session {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    /// Kode yang ditampilkan halaman login Claude bila browser tidak bisa kembali sendiri.
    pub fn send_code(&self, code: &str) -> Option<()> {
        let code = code.trim();
        if code.is_empty() || !code.bytes().all(|byte| byte.is_ascii_graphic()) {
            return None;
        }
        writeln!(self.input.lock().unwrap().as_mut()?, "{code}").ok()
    }

    fn wait(&self, child: &mut Child) -> Result<bool, &'static str> {
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return Ok(status.success()),
                Err(_) => return Ok(false),
                Ok(None) => {}
            }
            let cancelled = self.cancelled.load(Ordering::Relaxed);
            if cancelled || start.elapsed() > TIMEOUT {
                stop(child);
                return Err(if cancelled { "cancelled" } else { "loginIncomplete" });
            }
            std::thread::sleep(POLL);
        }
    }
}

/// Membuka halaman login di browser dan menunggu sampai CLI selesai. `existing` diisi saat masuk ulang ke akun
/// yang sama. `on_page` menerima alamat halamannya, untuk disalin bila browser tidak terbuka.
pub fn run(
    tool: &str,
    existing: Option<&Connection>,
    session: &Session,
    on_page: impl Fn(String) + Send + Sync + 'static,
) -> Result<Connection, Box<dyn Error>> {
    let tool = existing.map_or(tool, |connection| connection.tool.as_str());
    let cli = CLIS.iter().find(|cli| cli.tool == tool).ok_or("unsupportedTool")?;
    let program = tools::find_command(cli.command).ok_or("cliMissing")?;
    let folder = match existing.and_then(|connection| Path::new(&connection.location).parent()) {
        Some(folder) => folder.to_owned(),
        None => root().join(format!("{tool}-{}", now_ms())),
    };
    fs::create_dir_all(&folder)?;
    let mut command = Command::new(program);
    alone(&mut command);
    command.args(cli.arguments).env(cli.folder_variable, &folder);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    hide_console(&mut command);

    let mut input = session.input.lock().unwrap();
    if input.is_some() {
        return Err("loginBusy".into());
    }
    session.cancelled.store(false, Ordering::Relaxed);
    let mut child = command.spawn()?;
    *input = child.stdin.take();
    drop(input);
    let on_page = Arc::new(on_page);
    watch(child.stdout.take(), on_page.clone());
    watch(child.stderr.take(), on_page);
    let finished = session.wait(&mut child);
    session.input.lock().unwrap().take();

    let connection = (finished == Ok(true)).then(|| from_file(tool, &folder.join(cli.file), true)).flatten();
    if connection.is_none() && existing.is_none() {
        fs::remove_dir_all(&folder).ok();
    }
    finished?;
    let connection = connection.ok_or("loginIncomplete")?;
    if existing.is_some_and(|known| known.id != connection.id) {
        return Err("otherAccount".into());
    }
    Ok(connection)
}

/// Meminta data pemakaian tanpa memanggil model, jadi tidak memakai jatah. Sebelum menjawab, Claude Code memperbarui
/// loginnya sendiri bila sudah habis masa berlakunya.
const ASK_USAGE: &str = concat!(
    r#"{"type":"control_request","request_id":"1","request":{"subtype":"initialize"}}"#,
    "\n",
    r#"{"type":"control_request","request_id":"2","request":{"subtype":"get_usage"}}"#,
    "\n",
);
const RENEW_TIMEOUT: Duration = Duration::from_secs(60);

/// Login Claude berlaku beberapa jam saja. Hanya login di folder Tokki yang diperbarui, dan hanya lewat CLI resminya.
pub fn renew(connection: &Connection) -> bool {
    let file = Path::new(&connection.location);
    let Some(folder) = file.parent().filter(|_| connection.managed && connection.tool == CLAUDE) else {
        return false;
    };
    let mark = || claude::from_file(file).map(|account| account.credential_mark);
    let before = mark();
    let Some(program) = tools::find_command("claude") else { return false };
    let mut command = Command::new(program);
    alone(&mut command);
    command.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"]);
    command.args(["--no-session-persistence", "--strict-mcp-config", "--tools", ""]);
    command.env("CLAUDE_CONFIG_DIR", folder).current_dir(folder);
    command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    hide_console(&mut command);
    let Ok(mut child) = command.spawn() else { return false };
    if let Some(mut input) = child.stdin.take() {
        input.write_all(ASK_USAGE.as_bytes()).ok();
    }
    let start = Instant::now();
    while matches!(child.try_wait(), Ok(None)) {
        if start.elapsed() > RENEW_TIMEOUT {
            stop(&mut child);
            break;
        }
        std::thread::sleep(POLL);
    }
    mark() > before
}

/// Pengaturan login dari program lain, misalnya terminal tempat Tokki dibuka, tidak ikut terbawa.
pub fn alone(command: &mut Command) {
    for (name, _) in std::env::vars_os() {
        let plain = name.to_string_lossy().to_ascii_uppercase();
        if plain.starts_with("CLAUDE") || plain.starts_with("ANTHROPIC") {
            command.env_remove(name);
        }
    }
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

/// Keluarannya harus terus dibaca, karena CLI berhenti bila penampungnya penuh.
fn watch(output: Option<impl Read + Send + 'static>, on_page: Arc<impl Fn(String) + Send + Sync + 'static>) {
    let Some(output) = output else { return };
    std::thread::spawn(move || {
        for line in BufReader::new(output).split(b'\n').map_while(Result::ok) {
            if let Some(page) = login_page(&String::from_utf8_lossy(&line)) {
                on_page(page);
            }
        }
    });
}

fn login_page(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let page = line[start..].split(|letter: char| letter.is_whitespace() || letter.is_control()).next()?;
    LOGIN_PAGES.iter().any(|known| page.starts_with(known)).then(|| page.to_owned())
}

/// Di Windows, CLI dari npm berjalan di bawah `cmd`, jadi anak prosesnya ikut dihentikan.
pub fn stop(child: &mut Child) {
    #[cfg(windows)]
    {
        let mut command = Command::new("taskkill");
        command.args(["/T", "/F", "/PID", &child.id().to_string()]);
        command.stdout(Stdio::null()).stderr(Stdio::null());
        hide_console(&mut command);
        command.status().ok();
    }
    child.kill().ok();
    child.wait().ok();
}

#[cfg(windows)]
pub fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub fn hide_console(_: &mut Command) {}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;

    use super::*;

    fn jwt(claims: serde_json::Value) -> String {
        format!("h.{}.s", URL_SAFE_NO_PAD.encode(claims.to_string()))
    }

    #[test]
    fn only_official_login_pages_are_shown() {
        let page = "https://claude.ai/oauth/authorize?code=true&state=x";
        assert_eq!(login_page(&format!("  {page}\r")).as_deref(), Some(page));
        assert!(login_page("https://auth.openai.com.contoh.id/masuk").is_none());
        assert!(login_page("Paste code here if prompted >").is_none());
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
