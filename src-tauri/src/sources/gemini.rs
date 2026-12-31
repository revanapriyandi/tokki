//! Log Gemini CLI: `~/.gemini/tmp/<proyek>/chats/**/*.jsonl`.
//!
//! Bentuknya mengikuti `chatRecordingTypes.ts` di repositori Gemini CLI.

use std::path::{Path, PathBuf};

use memchr::memmem;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{GEMINI, clean_path, parse_time};
use crate::db::events::UsageEvent;
use crate::paths::home;

pub fn root() -> PathBuf {
    home().join(".gemini").join("tmp")
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    session: String,
    pub project: String,
}

/// Folder proyek hanya tercatat di berkas `.project_root`, di atas folder `chats`.
pub fn start(path: &Path, state: &mut State) {
    if state.project.is_empty() {
        let root = path.ancestors().skip(1).find_map(|folder| {
            let is_project = folder.join("chats").is_dir();
            is_project.then(|| std::fs::read_to_string(folder.join(".project_root")).ok()).flatten()
        });
        state.project = root.map(|text| clean_path(text.trim())).unwrap_or_default();
    }
}

pub fn parse(line: &[u8], state: &mut State) -> Option<UsageEvent> {
    let is_start = state.session.is_empty() && memmem::find(line, b"\"sessionId\"").is_some();
    if !is_start && memmem::find(line, b"\"tokens\"").is_none() {
        return None;
    }
    let line: Value = serde_json::from_slice(line).ok()?;
    if is_start && let Some(session) = line["sessionId"].as_str() {
        state.session = session.to_owned();
    }
    let tokens = line["tokens"].as_object().filter(|_| line["type"] == "gemini")?;
    let count = |name: &str| tokens.get(name).and_then(Value::as_i64).unwrap_or(0);
    let (cached, thinking) = (count("cached"), count("thoughts"));
    Some(UsageEvent {
        key: format!("gm:{}", line["id"].as_str()?),
        tool: GEMINI,
        model: line["model"].as_str().unwrap_or("unknown").to_owned(),
        session: state.session.clone(),
        project: state.project.clone(),
        ts: parse_time(line["timestamp"].as_str()?)?,
        input: (count("input") - cached).max(0) + count("tool"),
        cache_read: cached,
        // Gemini mencatat token berpikir terpisah dari output.
        output: count("output") + thinking,
        thinking,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinking_and_cache_are_counted_once() {
        let mut state = State { project: "p".into(), ..Default::default() };
        assert!(parse(br#"{"sessionId":"s","projectHash":"h","kind":"main"}"#, &mut state).is_none());
        let line = br#"{"id":"m","timestamp":"2026-12-29T01:00:00Z","type":"gemini","model":"gemini-3.8-flash","content":"","tokens":{"input":100,"output":10,"cached":60,"thoughts":5,"tool":2,"total":117}}"#;
        let event = parse(line, &mut state).unwrap();
        assert_eq!((event.input, event.cache_read, event.output, event.thinking), (42, 60, 15, 5));
        assert_eq!(event.input + event.cache_read + event.output, 117);
        assert_eq!((event.session.as_str(), event.project.as_str()), ("s", "p"));
        assert!(parse(br#"{"$set":{"messages":[{"tokens":{}}]}}"#, &mut state).is_none());
    }
}
