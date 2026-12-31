//! Pencarian di dalam percakapan. Lognya dibaca langsung setiap kali mencari, dan isinya tidak disimpan.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

use rusqlite::params;
use serde::Serialize;
use serde_json::Value;

use super::search::{SHORTEST, snippet};
use crate::db::open_foreign;
use crate::sources::{CLAUDE, CODEX, GEMINI, KILO, OPENCODE, PI, QWEN};
use crate::sources::{claude, clean_path, codex, gemini, lines, opencode, parse_time, pi, qwen};

/// Sesi terbaru yang ditampilkan. Pencarian berhenti begitu jumlahnya tercapai.
const MOST: usize = 30;
const WORKERS: usize = 4;

/// Nomor pencarian terakhir. Pencarian yang lebih lama berhenti sendiri.
static LATEST: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Talk {
    pub session: String,
    pub tool: String,
    pub project: String,
    pub at: i64,
    /// Ditulis pengguna, bukan jawaban AI.
    pub mine: bool,
    pub text: String,
    /// Pesan yang cocok di sesi ini.
    pub count: usize,
}

struct Query {
    words: Vec<String>,
    /// Penyaring murah: potongan ASCII dari setiap kata, yang bentuknya sama di dalam JSON.
    needles: Vec<Needle>,
    turn: u64,
}

struct Needle {
    text: Vec<u8>,
    /// Huruf yang paling jarang muncul di kata itu, dan letaknya.
    rare: (usize, u8),
}

impl Needle {
    fn new(word: &str) -> Option<Self> {
        const COMMON: &[u8] = b"zqxjkvbpygfwmucldrhsnioate";
        let plain = |byte: &u8| byte.is_ascii_graphic() && !matches!(byte, b'"' | b'\\' | b'/');
        let text = word.as_bytes().split(|byte| !plain(byte)).max_by_key(|part| part.len())?.to_vec();
        let rank = |byte: u8| COMMON.iter().position(|one| *one == byte).unwrap_or(0);
        let at = (0..text.len()).min_by_key(|at| rank(text[*at]))?;
        Some(Self { rare: (at, text[at]), text })
    }

    fn is_in(&self, line: &[u8]) -> bool {
        let (at, byte) = self.rare;
        memchr::memchr2_iter(byte, byte.to_ascii_uppercase(), line).any(|found| {
            let part = found.checked_sub(at).and_then(|start| line.get(start..start + self.text.len()));
            part.is_some_and(|part| part.eq_ignore_ascii_case(&self.text))
        })
    }
}

/// Satu pesan yang ditulis pengguna atau AI.
struct Message {
    session: Option<String>,
    project: Option<String>,
    at: Option<i64>,
    mine: bool,
    text: String,
}

/// `None` bila pengguna sudah memulai pencarian lain.
pub fn search(query: &str, disabled: &[String]) -> Option<Vec<Talk>> {
    let turn = LATEST.fetch_add(1, Ordering::Relaxed) + 1;
    let query = query.trim().to_lowercase();
    if query.chars().count() < SHORTEST {
        return Some(Vec::new());
    }
    let words: Vec<String> = query.split_whitespace().map(str::to_owned).collect();
    let query = Query { needles: words.iter().filter_map(|word| Needle::new(word)).collect(), words, turn };
    let is_wanted = |tool: &str| !disabled.iter().any(|one| one == tool);
    let [sessions, archived] = codex::roots();
    let roots = [
        (CLAUDE, claude::root()),
        (CODEX, sessions),
        (CODEX, archived),
        (GEMINI, gemini::root()),
        (QWEN, qwen::root()),
        (PI, pi::root()),
    ];
    let mut files = Vec::new();
    for (tool, root) in roots.into_iter().filter(|(tool, _)| is_wanted(tool)) {
        collect(&root, tool, &mut files);
    }
    let mut found = in_files(files, &query);
    for (path, tool) in [(opencode::path(), OPENCODE), (opencode::kilo_path(), KILO)] {
        if is_wanted(tool) && path.exists() {
            found.extend(in_database(&path, tool, &query).unwrap_or_default());
        }
    }
    found.sort_by_key(|talk| -talk.at);
    // Subagen dan sesi yang dilanjutkan menulis ke beberapa berkas dengan nama sesi yang sama.
    let mut seen = HashSet::new();
    found.retain(|talk| seen.insert((talk.tool.clone(), talk.session.clone())));
    found.truncate(MOST);
    query.is_latest().then_some(found)
}

impl Query {
    fn is_latest(&self) -> bool {
        LATEST.load(Ordering::Relaxed) == self.turn
    }

    fn matches(&self, text: &str) -> Option<String> {
        let words: Vec<&str> = self.words.iter().map(String::as_str).collect();
        snippet(text, &words)
    }
}

fn collect(folder: &Path, tool: &'static str, files: &mut Vec<(u128, PathBuf, &'static str)>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(about) = entry.metadata() else { continue };
        if about.is_dir() {
            collect(&path, tool, files);
        } else if path.to_string_lossy().ends_with(".jsonl") || path.to_string_lossy().ends_with(".jsonl.zst")
        {
            let age = about.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok());
            files.push((age.map_or(0, |age| age.as_millis()), path, tool));
        }
    }
}

/// Berkas terbaru lebih dulu, sampai cukup banyak sesi yang ditemukan.
fn in_files(mut files: Vec<(u128, PathBuf, &'static str)>, query: &Query) -> Vec<Talk> {
    files.sort_by_key(|file| std::cmp::Reverse(file.0));
    let (next, found) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| {
                while query.is_latest() && found.lock().unwrap().len() < MOST {
                    let Some((_, path, tool)) = files.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        return;
                    };
                    if let Some(talk) = in_file(path, tool, query) {
                        found.lock().unwrap().push(talk);
                    }
                }
            });
        }
    });
    found.into_inner().unwrap()
}

fn in_file(path: &Path, tool: &str, query: &Query) -> Option<Talk> {
    let mut found: Option<Talk> = None;
    let (mut session, mut project) = (String::new(), String::new());
    if tool == GEMINI {
        let mut state = gemini::State::default();
        gemini::start(path, &mut state);
        project = state.project;
    }
    let mut is_first = true;
    let read = lines::read(path, 0, |line| {
        // Baris pertama memuat nama sesi dan foldernya di sebagian besar alat.
        let is_head = std::mem::take(&mut is_first);
        let may_match = query.needles.iter().all(|needle| needle.is_in(line));
        if !is_head && !may_match {
            return;
        }
        let Ok(line) = serde_json::from_slice::<Value>(line) else { return };
        if is_head {
            let head = if tool == CODEX { &line["payload"] } else { &line };
            let id = head["sessionId"].as_str().or(head["id"].as_str().filter(|_| tool != CLAUDE));
            session = id.unwrap_or_default().to_owned();
            if let Some(folder) = head["cwd"].as_str() {
                project = clean_path(folder);
            }
        }
        let Some(message) = message(tool, &line) else { return };
        let Some(text) = query.matches(&message.text) else { return };
        let count = found.as_ref().map_or(0, |talk| talk.count) + 1;
        if project.is_empty() {
            project = message.project.unwrap_or_default();
        }
        found = Some(Talk {
            session: message.session.unwrap_or_else(|| session.clone()),
            tool: tool.to_owned(),
            project: project.clone(),
            at: message.at.unwrap_or(0),
            mine: message.mine,
            text,
            count,
        });
    });
    read.ok()?;
    found.filter(|talk| !talk.session.is_empty())
}

/// Hanya tulisan pengguna dan AI. Hasil perintah, isi berkas, dan instruksi bawaan alatnya dilewati.
fn message(tool: &str, line: &Value) -> Option<Message> {
    let kind = line["type"].as_str()?;
    let (source, role) = match tool {
        CODEX => {
            let body = &line["payload"];
            (kind == "response_item" && body["type"] == "message").then_some(())?;
            (&body["content"], body["role"].as_str()?)
        }
        PI => (&line["message"]["content"], line["message"]["role"].as_str()?),
        QWEN => (&line["message"]["parts"], kind),
        GEMINI => (&line["content"], kind),
        _ => (&line["message"]["content"], kind),
    };
    let mine = match role {
        "user" => true,
        "assistant" | "gemini" => false,
        _ => return None,
    };
    let text = match source {
        Value::String(text) => text.clone(),
        Value::Array(parts) => {
            let texts =
                parts.iter().filter(|part| part["thought"] != true).filter_map(|part| part["text"].as_str());
            texts.collect::<Vec<_>>().join("\n")
        }
        _ => return None,
    };
    // Alat menyelipkan instruksi dan keadaan foldernya sebagai pesan pengguna.
    let is_injected = mine && (text.starts_with('<') || text.starts_with("# AGENTS.md"));
    (!text.is_empty() && !is_injected && line["isMeta"] != true).then(|| Message {
        session: line["sessionId"].as_str().map(str::to_owned),
        project: line["cwd"].as_str().map(clean_path),
        at: line["timestamp"].as_str().and_then(parse_time),
        mine,
        text,
    })
}

fn in_database(path: &Path, tool: &str, query: &Query) -> rusqlite::Result<Vec<Talk>> {
    let conn = open_foreign(path)?;
    let mut statement = conn.prepare(
        "SELECT p.session_id, coalesce(s.directory, ''), p.time_created,
                json_extract(m.data, '$.role') = 'user', json_extract(p.data, '$.text')
         FROM part p JOIN message m ON m.id = p.message_id LEFT JOIN session s ON s.id = p.session_id
         WHERE json_extract(p.data, '$.type') = 'text' AND instr(lower(p.data), ?1) > 0
         ORDER BY p.time_created DESC",
    )?;
    let word = query.needles.iter().max_by_key(|needle| needle.text.len());
    let word = word.map_or(String::new(), |needle| String::from_utf8_lossy(&needle.text).into_owned());
    let mut rows = statement.query(params![word])?;
    let mut found: Vec<Talk> = Vec::new();
    while let Some(row) = rows.next()? {
        if !query.is_latest() {
            break;
        }
        let (session, text): (String, Option<String>) = (row.get(0)?, row.get(4)?);
        let Some(text) = text.and_then(|text| query.matches(&text)) else { continue };
        if let Some(known) = found.iter_mut().find(|talk| talk.session == session) {
            known.count += 1;
        } else if found.len() < MOST {
            let project = clean_path(&row.get::<_, String>(1)?);
            let (at, mine) = (row.get(2)?, row.get::<_, Option<bool>>(3)?.unwrap_or(false));
            found.push(Talk { session, tool: tool.to_owned(), project, at, mine, text, count: 1 });
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(text: &str) -> Query {
        let words: Vec<String> = text.split(' ').map(str::to_owned).collect();
        Query { needles: words.iter().filter_map(|word| Needle::new(word)).collect(), words, turn: 0 }
    }

    fn within(tool: &str, text: &str, wanted: &str) -> Option<Talk> {
        let name = format!("tokki-talks-{tool}-{}-{}.jsonl", wanted.len(), std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, text).unwrap();
        let found = in_file(&path, tool, &query(wanted));
        std::fs::remove_file(path).unwrap();
        found
    }

    #[test]
    fn only_what_people_and_models_wrote_is_searched() {
        let log = concat!(
            r#"{"type":"user","sessionId":"s","cwd":"/kerja","timestamp":"2026-12-29T01:00:00Z","message":{"content":"Harga MANGGA naik"}}"#,
            "\n",
            r#"{"type":"user","sessionId":"s","message":{"content":[{"type":"tool_result","content":"mangga busuk"}]}}"#,
            "\n",
            r#"{"type":"assistant","sessionId":"s","timestamp":"2026-12-29T01:00:05Z","message":{"content":[{"type":"text","text":"Mangga dan harga jeruk"}]}}"#,
            "\n",
        );
        let found = within(CLAUDE, log, "mangga harga").unwrap();
        assert_eq!((found.session.as_str(), found.project.as_str(), found.count), ("s", "/kerja", 2));
        assert_eq!((found.mine, found.text.as_str()), (false, "Mangga dan harga jeruk"));
        assert!(within(CLAUDE, log, "busuk").is_none());
    }

    #[test]
    fn codex_sessions_are_named_by_their_first_line() {
        let log = concat!(
            r#"{"type":"session_meta","timestamp":"2026-12-29T01:00:00Z","payload":{"id":"x","cwd":"C:\\a"}}"#,
            "\n",
            r#"{"type":"response_item","timestamp":"2026-12-29T01:00:01Z","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"<environment_context>pisang"}]}}"#,
            "\n",
            r#"{"type":"response_item","timestamp":"2026-12-29T01:00:02Z","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"beli pisang"}]}}"#,
            "\n",
        );
        let found = within(CODEX, log, "pisang").unwrap();
        assert_eq!(
            (found.session.as_str(), found.project.as_str(), found.mine, found.count),
            ("x", r"C:\a", true, 1)
        );
    }

    #[test]
    fn needles_ignore_case_and_skip_what_json_escapes() {
        let needle = Needle::new(r#"a"panjang"#).unwrap();
        assert_eq!(needle.text, b"panjang");
        assert!(needle.is_in(b"xx PanJang") && !needle.is_in(b"panjan"));
        assert!(Needle::new("日本").is_none_or(|needle| needle.is_in(b"")));
    }

    /// Kecepatan di log sungguhan: `cargo test --release searches_real_logs -- --ignored --nocapture`
    #[test]
    #[ignore = "membaca log pengguna"]
    fn searches_real_logs() {
        for text in ["installer", "zzqxvtakada"] {
            let start = std::time::Instant::now();
            let found = search(text, &[]).unwrap();
            println!("{text}: {} sesi dalam {:.1} detik", found.len(), start.elapsed().as_secs_f32());
        }
    }
}
