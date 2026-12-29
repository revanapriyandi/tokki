//! Log Pi: `~/.pi/agent/sessions/**/*.jsonl`, menurut `session-format.md` di repositorinya.

use std::path::PathBuf;

use memchr::memmem;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{PI, clean_path, parse_time};
use crate::db::events::UsageEvent;
use crate::paths::home;

pub fn root() -> PathBuf {
    home().join(".pi/agent/sessions")
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    session: String,
    project: String,
    /// Ringkasan sesi tidak menyebut modelnya, jadi model terakhir yang dipakai.
    model: String,
}

pub fn parse(line: &[u8], state: &mut State) -> Option<UsageEvent> {
    let is_start = state.session.is_empty() && memmem::find(line, b"\"session\"").is_some();
    if !is_start && memmem::find(line, b"\"usage\"").is_none() {
        return None;
    }
    let line: Value = serde_json::from_slice(line).ok()?;
    if line["type"] == "session" {
        state.session = line["id"].as_str().unwrap_or_default().to_owned();
        state.project = clean_path(line["cwd"].as_str().unwrap_or_default());
        return None;
    }
    let source = if line["type"] == "message" { &line["message"] } else { &line };
    let usage = source["usage"].as_object()?;
    if let Some(model) = source["model"].as_str() {
        state.model = model.to_owned();
    }
    let count = |name: &str| usage.get(name).and_then(Value::as_i64).unwrap_or(0);
    let time = line["timestamp"].as_str()?;
    Some(UsageEvent {
        // Sesi cabang menyalin entri induknya apa adanya. ID-nya pendek, jadi waktunya ikut dipakai.
        key: format!("pi:{}:{time}", line["id"].as_str()?),
        tool: PI,
        model: if state.model.is_empty() { "unknown".into() } else { state.model.clone() },
        session: state.session.clone(),
        project: state.project.clone(),
        ts: parse_time(time)?,
        input: count("input"),
        cache_read: count("cacheRead"),
        write_5m: count("cacheWrite"),
        output: count("output"),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_and_summaries_both_count() {
        let mut state = State::default();
        let start =
            br#"{"type":"session","version":3,"id":"s","timestamp":"2026-12-29T01:00:00Z","cwd":"/kerja"}"#;
        assert!(parse(start, &mut state).is_none());
        let reply = br#"{"type":"message","id":"a","timestamp":"2026-12-29T01:00:01Z","message":{"role":"assistant","model":"claude-opus-5-6","usage":{"input":3,"output":4,"cacheRead":5,"cacheWrite":6,"totalTokens":18}}}"#;
        let event = parse(reply, &mut state).unwrap();
        assert_eq!((event.input, event.output, event.cache_read, event.write_5m), (3, 4, 5, 6));
        let summary = br#"{"type":"compaction","id":"b","timestamp":"2026-12-29T01:00:02Z","usage":{"input":7,"output":1}}"#;
        let event = parse(summary, &mut state).unwrap();
        assert_eq!(
            (event.input, event.model.as_str(), event.project.as_str()),
            (7, "claude-opus-5-6", "/kerja")
        );
    }
}
