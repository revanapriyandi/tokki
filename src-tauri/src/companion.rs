//! Maskot yang bisa diajak bicara: kalimat bawaannya, dan jawaban AI lewat CLI resmi milik pengguna. Hanya akun yang
//! sudah diizinkan yang dipakai otomatis. AI dipanggil saat pengguna mengirim pesan, dan sekali sehari untuk sapaan
//! baru bila pengguna menyalakannya. Percakapannya tidak disimpan.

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
use crate::db::{self, connections, settings};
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

/// Kalimat yang belum lama diucapkan, yang terbaru di belakang.
static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
static STOCK: Mutex<Option<Stock>> = Mutex::new(None);
/// AI yang menolak sejak Tokki dibuka, supaya pilihan otomatis tidak mencobanya terus.
static REFUSED: Mutex<Vec<&str>> = Mutex::new(Vec::new());

/// Dipilih otomatis: AI yang terakhir dipakai penggunanya.
pub const AUTO: &str = "auto";
/// Yang CLI-nya bisa dipakai mengobrol tanpa alat dan tanpa riwayat.
const TALKERS: [&str; 2] = ["claude", "codex"];
const STOCK_KEY: &str = "mascotStock";

const REMEMBERED: usize = 6;
const MOST_SAID: usize = 80;
const LONGEST_MESSAGE: usize = 500;
const LONGEST_REPLY: usize = 260;
const TIMEOUT: Duration = Duration::from_secs(60);
/// Sapaan baru diminta paling sering sekali sehari, karena memakai jatah akun pengguna.
const RESTOCK_MS: i64 = 24 * 60 * 60 * 1000;
const MOST_FRESH: usize = 20;

/// Kalimat bawaan sebuah maskot untuk satu kejadian. Gambar pengguna memakai kalimat si imut.
pub fn lines(language: &str, kind: &str, occasion: &str) -> &'static [String] {
    let all = LINES.get(language).unwrap_or(&LINES["id"]);
    let own = all.get(kind).unwrap_or(&all["cute"]);
    own.get(occasion).map_or(&[], Vec::as_slice)
}

/// Sapaan baru dari AI, untuk satu bahasa dan satu maskot.
#[derive(Default, Serialize, Deserialize)]
struct Stock {
    of: String,
    lines: Vec<String>,
    asked_at: i64,
}

/// Kalimat berikutnya. Yang baru didahulukan, lalu yang paling lama tidak diucapkan.
pub fn next_line(language: &str, kind: &str, occasion: &str) -> Option<String> {
    let mut stock = STOCK.lock().unwrap();
    let fresh = stock.as_mut().filter(|stock| occasion == "chat" && stock.of == format!("{language}/{kind}"));
    let line = fresh.and_then(|stock| stock.lines.pop());
    let mut said = SAID.lock().unwrap();
    let line = line.or_else(|| choose(lines(language, kind, occasion), &said, now_ms() as usize))?;
    said.retain(|one| *one != line);
    said.push(line.clone());
    let extra = said.len().saturating_sub(MOST_SAID);
    said.drain(..extra);
    Some(line)
}

fn choose(all: &[String], said: &[String], seed: usize) -> Option<String> {
    let fresh: Vec<&String> = all.iter().filter(|line| !said.contains(line)).collect();
    match fresh.len() {
        0 => said.iter().find(|line| all.contains(line)).cloned(),
        count => Some(fresh[seed % count].clone()),
    }
}

/// Meminta sapaan baru di belakang layar bila pengguna menyalakannya.
pub fn restock(database: std::path::PathBuf) {
    std::thread::spawn(move || {
        let Ok(conn) = db::open(&database) else { return };
        let Ok(settings) = settings::load(&conn) else { return };
        if !settings.mascot_fresh || !settings.mascot_talks {
            return;
        }
        {
            let mut slot = STOCK.lock().unwrap();
            let kept = || settings::read_value(&conn, STOCK_KEY).ok().flatten();
            let stock = slot.get_or_insert_with(|| {
                kept().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
            });
            if now_ms() - stock.asked_at < RESTOCK_MS {
                return;
            }
            stock.asked_at = now_ms();
            keep(&conn, stock);
        }
        let request = format!(
            "{}\nWrite 16 different short things you might say out of nowhere to the user while they work. Vary the \
             topic and the opening. Do not ask about private matters. Each at most 70 characters. Do not use any \
             tools or read files.\nReply with only one JSON object: {{\"lines\": [\"...\"]}}\n",
            character(&settings)
        );
        let Ok(text) = answer(&conn, &settings, &request) else { return };
        let mut slot = STOCK.lock().unwrap();
        let stock = slot.get_or_insert_default();
        stock.of = format!("{}/{}", settings.language, settings.mascot_kind);
        stock.lines = fresh_lines(&text);
        keep(&conn, stock);
    });
}

fn keep(conn: &Database, stock: &Stock) {
    let text = serde_json::to_string(stock).expect("persediaan selalu bisa ditulis");
    settings::write_value(conn, STOCK_KEY, &text).ok();
}

/// Jawaban dari AI pilihan pengguna. Pilihan otomatis mencoba yang berikutnya bila yang pertama menolak.
fn answer(conn: &Database, settings: &settings::Settings, prompt: &str) -> Result<String, &'static str> {
    if settings.mascot_ai != AUTO {
        return run(&mut command(conn, &settings.mascot_ai)?, prompt);
    }
    let mut failed = "aiNone";
    for tool in candidates(conn) {
        if REFUSED.lock().unwrap().contains(&tool) {
            continue;
        }
        match command(conn, tool).and_then(|mut command| run(&mut command, prompt)) {
            Ok(text) => return Ok(text),
            Err(error) => failed = error,
        }
        if failed != "aiSlow" {
            REFUSED.lock().unwrap().push(tool);
        }
    }
    Err(failed)
}

/// AI yang akunnya sedang masuk dan sudah diizinkan pengguna, yang terakhir dipakai di depan.
fn candidates(conn: &Database) -> Vec<&'static str> {
    let accounts = view::list(conn).unwrap_or_default();
    let is_ready = |tool: &str| {
        accounts.iter().any(|one| {
            let is_open = !matches!(one.status.as_str(), "rejected" | "expired");
            one.tool == tool && one.active && one.allowed == Some(true) && is_open
        })
    };
    let last_used = |tool: &str| {
        let sql = "SELECT coalesce(max(ts), 0) FROM events WHERE tool = ?1";
        conn.query_row(sql, [tool], |row| row.get::<_, i64>(0)).unwrap_or(0)
    };
    let mut found: Vec<&str> = TALKERS.into_iter().filter(|tool| is_ready(tool)).collect();
    found.sort_by_key(|tool| std::cmp::Reverse(last_used(tool)));
    found
}

fn fresh_lines(text: &str) -> Vec<String> {
    #[derive(Deserialize)]
    struct Lines {
        lines: Vec<String>,
    }
    let object = text.find('{').zip(text.rfind('}')).and_then(|(start, end)| text.get(start..=end));
    let found = object.and_then(|object| serde_json::from_str::<Lines>(object).ok());
    let tidy = |line: String| line.split_whitespace().collect::<Vec<_>>().join(" ");
    let all = found.map_or(Vec::new(), |found| found.lines).into_iter().map(tidy);
    all.filter(|line| (2..90).contains(&line.chars().count())).take(MOST_FRESH).collect()
}

/// Terjemahan yang sama dengan antarmukanya, dengan `{nama}` diganti nilainya.
pub fn word(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    static WORDS: LazyLock<[HashMap<String, String>; 2]> = LazyLock::new(|| {
        [include_str!("../../src/i18n/id.json"), include_str!("../../src/i18n/en.json")]
            .map(|text| serde_json::from_str(text).unwrap_or_default())
    });
    let text = WORDS[usize::from(language == "en")].get(key).cloned().unwrap_or_default();
    values.iter().fold(text, |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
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
    let text = answer(conn, &settings, &prompt)?;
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

/// Siapa maskotnya, cara bicaranya, dan bahasanya.
fn character(settings: &settings::Settings) -> String {
    let kind = settings.mascot_kind.as_str();
    let word = |key: &str| word(&settings.language, &format!("{key}.{kind}"), &[]);
    let style: Vec<&str> = ["chat", "hover", "done"]
        .iter()
        .flat_map(|occasion| lines(&settings.language, kind, occasion))
        .map(String::as_str)
        .collect();
    let language = if settings.language == "en" { "English" } else { "Indonesian" };
    format!(
        "You are {}, a small animated pet living on the user's desktop. Character: {}\n\
         Lines that show how you talk: {}\nAlways speak {language} and stay in character.",
        word("mascotName"),
        word("mascotTrait"),
        style.join(" / "),
    )
}

fn prompt(
    settings: &settings::Settings,
    situation: &str,
    talk: &[(String, String)],
    message: &str,
) -> String {
    let earlier: String = talk.iter().map(|(user, pet)| format!("User: {user}\nYou: {pet}\n")).collect();
    // Hanya di Windows maskotnya bisa mengerjakan sesuatu di desktop.
    let abilities = if cfg!(windows) { ABILITIES } else { "" };
    format!(
        "{}\n{situation}\n\
         Answer in one or two short sentences. Do not use any tools or read files.\n\
         Reply with only one JSON object: {{\"say\": \"your answer\", \"do\": \"none\", \"name\": \"\"}}\n\
         {abilities}You can do nothing else on this computer, so say so if asked.\n\n\
         {earlier}User: {message}\n",
        character(settings),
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
                for occasion in [
                    "chat", "busy", "back", "late", "hover", "done", "lifted", "fell", "leaving", "battery",
                    "memory", "uptime", "prayer", "custom", "rain", "storm", "hot", "morning", "noon",
                    "evening",
                ] {
                    let found = lines(language, kind, occasion);
                    assert!(!found.is_empty(), "{language} {kind} {occasion}");
                    assert!(found.iter().all(|line| line.chars().count() < 90));
                }
            }
        }
        assert_eq!(lines("id", "image", "chat"), lines("id", "cute", "chat"));
    }

    #[test]
    fn a_line_returns_only_after_all_the_others() {
        let all: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        let mut said: Vec<String> = Vec::new();
        for turn in 0..12 {
            let line = choose(&all, &said, turn * 7).unwrap();
            assert!(!said.iter().rev().take(2).any(|one| *one == line), "{line} berulang");
            said.retain(|one| *one != line);
            said.push(line);
        }
        assert_eq!(choose(&[], &said, 0), None);
    }

    #[test]
    fn fresh_lines_are_short_and_on_one_line() {
        let long = "x".repeat(120);
        let text = format!("{{\"lines\": [\"Halo\\n  kamu\", \"\", \"{long}\"]}}");
        assert_eq!(fresh_lines(&text), ["Halo kamu"]);
        assert!(fresh_lines("maaf, tidak bisa").is_empty());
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

    /// Hanya membaca akun dan log di komputer ini, tanpa memanggil AI-nya.
    #[test]
    #[ignore = "membaca akun pengguna"]
    fn names_the_ai_in_use() {
        let conn = db::open(&data_dir().join("tokki.db")).unwrap();
        println!("dipilih otomatis: {:?}", candidates(&conn));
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
