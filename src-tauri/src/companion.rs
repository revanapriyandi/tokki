//! Maskot yang bisa diajak bicara: kalimat bawaannya, dan jawaban AI lewat CLI resmi milik pengguna.
//! AI-nya mati sejak awal dan hanya dipanggil saat pengguna mengirim pesan. Percakapannya tidak disimpan.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use chrono::{Local, Timelike};
use rusqlite::Connection as Database;
use serde::{Deserialize, Serialize};

use crate::accounts::login::{alone, hide_console, stop};
use crate::accounts::view;
use crate::db::{connections, settings};
use crate::notify::{is_current, tool_name};
use crate::paths::{data_dir, now_ms};
use crate::tools::find_command;
use crate::usage::live;

type Lines = HashMap<String, HashMap<String, HashMap<String, Vec<String>>>>;

static LINES: LazyLock<Lines> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/mascot/lines.json")).expect("lines.json rusak")
});
/// Beberapa pesan terakhir, supaya jawabannya nyambung. Hilang saat Tokki ditutup.
static TALK: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

const REMEMBERED: usize = 6;
const LONGEST_MESSAGE: usize = 500;
const LONGEST_REPLY: usize = 260;
const TIMEOUT: Duration = Duration::from_secs(60);

/// Kalimat bawaan sebuah maskot untuk satu kejadian. Gambar pengguna memakai kalimat si imut.
pub fn lines(language: &str, kind: &str, occasion: &str) -> &'static [String] {
    let all = LINES.get(language).unwrap_or(&LINES["id"]);
    let own = all.get(kind).unwrap_or(&all["cute"]);
    own.get(occasion).map_or(&[], Vec::as_slice)
}

/// Yang diminta pengguna lewat obrolan. Hanya pilihan ini yang dikenal, apa pun jawaban AI-nya.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wish {
    #[default]
    None,
    Tidy,
    Restore,
    Minimize,
    Open,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Reply {
    pub say: String,
    #[serde(rename = "do")]
    pub wish: Wish,
    /// Nama berkas yang ingin dibuka, seperti yang ditulis pengguna.
    pub name: String,
}

pub fn ask(conn: &Database, message: &str) -> Result<Reply, &'static str> {
    let settings = settings::load(conn).map_err(|_| "aiFailed")?;
    let message: String = message.trim().chars().take(LONGEST_MESSAGE).collect();
    if message.is_empty() {
        return Err("aiFailed");
    }
    let prompt = prompt(&settings, &situation(conn), &TALK.lock().unwrap(), &message);
    let mut command = command(conn, &settings.mascot_ai)?;
    let text = run(&mut command, &prompt)?;
    let reply = read(&text).ok_or("aiFailed")?;
    let mut talk = TALK.lock().unwrap();
    talk.push((message, reply.say.clone()));
    let extra = talk.len().saturating_sub(REMEMBERED);
    talk.drain(..extra);
    Ok(reply)
}

/// Yang boleh diketahui AI: jam, alat yang sedang bekerja, dan limit tertinggi. Tanpa nama proyek atau berkas.
fn situation(conn: &Database) -> String {
    let now = now_ms();
    let tools: Vec<String> = live::tools(conn, now)
        .unwrap_or_default()
        .iter()
        .map(|one| tool_name(&one.tool).to_owned())
        .collect();
    let accounts = view::list(conn).unwrap_or_default();
    let limits = accounts.iter().filter(|one| one.allowed == Some(true) && one.active);
    let used = limits
        .flat_map(|one| &one.limits)
        .filter(|limit| is_current(limit, now))
        .map(|limit| limit.used)
        .fold(0.0, f64::max);
    let tools = if tools.is_empty() { "none".into() } else { tools.join(", ") };
    format!(
        "Local hour: {}. AI tools working now: {tools}. Highest limit used: {used:.0}%.",
        Local::now().hour()
    )
}

const ABILITIES: &str = "Set \"do\" only when the user's newest message asks for it: \"tidy\" to arrange the \
    desktop icons, \"restore\" to put the icons back, \"minimize\" to minimize all windows, \"open\" to open a \
    desktop item, with the item as written by the user in \"name\". ";

fn prompt(
    settings: &settings::Settings,
    situation: &str,
    talk: &[(String, String)],
    message: &str,
) -> String {
    let kind = settings.mascot_kind.as_str();
    let dictionary = match settings.language.as_str() {
        "en" => include_str!("../../src/i18n/en.json"),
        _ => include_str!("../../src/i18n/id.json"),
    };
    let words: HashMap<String, String> = serde_json::from_str(dictionary).unwrap_or_default();
    let word = |key: &str| words.get(&format!("{key}.{kind}")).cloned().unwrap_or_default();
    let style: Vec<&str> = ["chat", "hover", "done"]
        .iter()
        .flat_map(|occasion| lines(&settings.language, kind, occasion))
        .map(String::as_str)
        .collect();
    let earlier: String = talk.iter().map(|(user, pet)| format!("User: {user}\nYou: {pet}\n")).collect();
    // Hanya di Windows maskotnya bisa mengerjakan sesuatu di desktop.
    let abilities = if cfg!(windows) { ABILITIES } else { "" };
    let language = if settings.language == "en" { "English" } else { "Indonesian" };
    format!(
        "You are {}, a small animated pet living on the user's desktop. Character: {}\n\
         Lines that show how you talk: {}\n{situation}\n\
         Answer in {language}, in character, in one or two short sentences. Do not use any tools or read files.\n\
         Reply with only one JSON object: {{\"say\": \"your answer\", \"do\": \"none\", \"name\": \"\"}}\n\
         {abilities}You can do nothing else on this computer, so say so if asked.\n\n\
         {earlier}User: {message}\n",
        word("mascotName"),
        word("mascotTrait"),
        style.join(" / "),
    )
}

/// CLI resmi milik pengguna, tanpa alat, tanpa pengaturan proyek, dan tanpa riwayat.
fn command(conn: &Database, tool: &str) -> Result<Command, &'static str> {
    let (arguments, folder): (&[&str], _) = match tool {
        "claude" => (
            &[
                "-p",
                "--model",
                "haiku",
                "--tools",
                "",
                "--strict-mcp-config",
                "--setting-sources",
                "",
                "--disable-slash-commands",
                "--no-session-persistence",
                "--system-prompt",
                "You are a small desktop pet. Follow the role described in the message.",
            ],
            "CLAUDE_CONFIG_DIR",
        ),
        "codex" => (
            &[
                "exec",
                "--ephemeral",
                "--skip-git-repo-check",
                "--ignore-user-config",
                "--ignore-rules",
                "-s",
                "read-only",
                "-c",
                "model_reasoning_effort=low",
                "--color",
                "never",
                "-",
            ],
            "CODEX_HOME",
        ),
        _ => return Err("aiOff"),
    };
    let mut command = Command::new(find_command(tool).ok_or("cliMissing")?);
    alone(&mut command);
    // Akun yang dihubungkan lewat Tokki didahulukan, karena login di terminalnya bisa milik akun lama.
    let known = connections::list(conn).unwrap_or_default();
    let login = known.iter().rev().find(|one| one.tool == tool && one.managed);
    if let Some(place) = login.and_then(|one| Path::new(&one.location).parent()) {
        command.env(folder, place);
    }
    // Folder kosong, jadi tidak ada berkas proyek yang ikut terbaca.
    let empty = data_dir().join("companion");
    std::fs::create_dir_all(&empty).map_err(|_| "aiFailed")?;
    command.args(arguments).current_dir(empty);
    Ok(command)
}

fn run(command: &mut Command, prompt: &str) -> Result<String, &'static str> {
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    hide_console(command);
    let mut child = command.spawn().map_err(|_| "aiFailed")?;
    if let Some(mut input) = child.stdin.take() {
        input.write_all(prompt.as_bytes()).ok();
    }
    let mut output = child.stdout.take().ok_or("aiFailed")?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        output.read_to_end(&mut bytes).ok();
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let start = Instant::now();
    let is_done = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Err(_) => break false,
            Ok(None) if start.elapsed() > TIMEOUT => {
                stop(&mut child);
                return Err("aiSlow");
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
        }
    };
    let text = reader.join().map_err(|_| "aiFailed")?;
    if is_done { Ok(text) } else { Err("aiRefused") }
}

/// Jawabannya diminta berupa JSON, tetapi kalimat biasa tetap diterima.
fn read(text: &str) -> Option<Reply> {
    let object = text.find('{').zip(text.rfind('}')).and_then(|(start, end)| text.get(start..=end));
    let mut reply = object
        .and_then(|object| serde_json::from_str::<Reply>(object).ok())
        .unwrap_or_else(|| Reply { say: text.to_owned(), ..Reply::default() });
    let say = reply.say.split_whitespace().collect::<Vec<_>>().join(" ");
    reply.say = say.chars().take(LONGEST_REPLY).collect();
    (!reply.say.is_empty()).then_some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mascot_has_a_line_for_every_occasion() {
        for language in ["id", "en"] {
            for kind in ["boss", "cool", "cute", "meme", "rabbit"] {
                for occasion in ["chat", "busy", "back", "late", "hover", "done", "lifted", "fell"] {
                    let found = lines(language, kind, occasion);
                    assert!(!found.is_empty(), "{language} {kind} {occasion}");
                    assert!(found.iter().all(|line| line.chars().count() < 90));
                }
            }
        }
        assert_eq!(lines("id", "image", "chat"), lines("id", "cute", "chat"));
    }

    #[test]
    fn only_known_wishes_are_accepted() {
        let reply = read("```json\n{\"say\": \"Siap,\\n bos!\", \"do\": \"tidy\"}\n```").unwrap();
        assert_eq!((reply.say.as_str(), reply.wish), ("Siap, bos!", Wish::Tidy));
        // Perintah yang tidak dikenal tidak pernah dijalankan.
        assert_eq!(read("{\"say\": \"ok\", \"do\": \"delete\"}").unwrap().wish, Wish::None);
        assert_eq!(read("Halo juga!").unwrap(), Reply { say: "Halo juga!".into(), ..Reply::default() });
        assert!(read("  ").is_none());
        assert_eq!(read(&"a".repeat(900)).unwrap().say.len(), LONGEST_REPLY);
    }

    #[test]
    fn the_prompt_carries_the_character_and_no_project() {
        let settings = settings::Settings { mascot_kind: "meme".into(), ..Default::default() };
        let talk = [("hai".to_owned(), "apa lo".to_owned())];
        let text = prompt(&settings, "Local hour: 9.", &talk, "lagi apa?");
        for part in ["Oyen", "Ngapain sih lo?", "User: hai\nYou: apa lo", "User: lagi apa?"] {
            assert!(text.contains(part), "{part}");
        }
    }

    /// Memakai jatah akun sungguhan: `TOKKI_AI=codex cargo test talks_to_a_real_model -- --ignored --nocapture`
    #[test]
    #[ignore = "memanggil AI sungguhan"]
    fn talks_to_a_real_model() {
        let conn = crate::db::memory();
        let tool = std::env::var("TOKKI_AI").unwrap();
        let chosen = settings::Settings { mascot_ai: tool, mascot_kind: "meme".into(), ..Default::default() };
        settings::save(&conn, &chosen).unwrap();
        println!("{:?}", ask(&conn, "eh tolong beresin ikon desktop gue dong, berantakan"));
        println!("{:?}", ask(&conn, "emang tadi gue nyuruh lo ngapain?"));
    }
}
