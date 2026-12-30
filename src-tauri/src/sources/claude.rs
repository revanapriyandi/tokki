//! Log Claude Code: `~/.claude/projects/**/*.jsonl`.

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};

use memchr::memmem;
use serde::{Deserialize, Serialize};

use super::{CLAUDE, clean_path, parse_time};
use crate::db::events::UsageEvent;
use crate::paths::home;

pub fn root() -> PathBuf {
    home().join(".claude").join("projects")
}

/// Kapan terakhir Claude Code dipakai dari Claude Desktop, dan dari terminal atau editor. Nol berarti belum terlihat
/// sejak Tokki dibuka. Keduanya bisa memakai akun yang berbeda.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Seen {
    pub desktop: i64,
    pub terminal: i64,
}

static DESKTOP: AtomicI64 = AtomicI64::new(0);
static TERMINAL: AtomicI64 = AtomicI64::new(0);

pub fn seen() -> Seen {
    Seen { desktop: DESKTOP.load(Ordering::Relaxed), terminal: TERMINAL.load(Ordering::Relaxed) }
}

/// Folder proyek diambil dari baris pertama agar `cd` di tengah sesi tidak memecah proyek.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    project: Option<String>,
}

#[derive(Deserialize)]
struct Line<'a> {
    #[serde(rename = "type", borrow)]
    kind: Cow<'a, str>,
    #[serde(borrow)]
    timestamp: Option<Cow<'a, str>>,
    #[serde(rename = "sessionId", borrow)]
    session: Option<Cow<'a, str>>,
    #[serde(borrow)]
    entrypoint: Option<Cow<'a, str>>,
    #[serde(borrow)]
    cwd: Option<Cow<'a, str>>,
    #[serde(borrow)]
    message: Option<Message<'a>>,
}

#[derive(Deserialize)]
struct Message<'a> {
    #[serde(borrow)]
    id: Option<Cow<'a, str>>,
    #[serde(borrow)]
    model: Option<Cow<'a, str>>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default)]
    input_tokens: Option<i64>,
    #[serde(default)]
    output_tokens: Option<i64>,
    #[serde(default)]
    cache_read_input_tokens: Option<i64>,
    #[serde(default)]
    cache_creation_input_tokens: Option<i64>,
    #[serde(default)]
    cache_creation: Option<CacheCreation>,
    #[serde(default)]
    output_tokens_details: Option<OutputDetails>,
}

#[derive(Deserialize)]
struct CacheCreation {
    #[serde(default)]
    ephemeral_1h_input_tokens: Option<i64>,
}

#[derive(Deserialize)]
struct OutputDetails {
    #[serde(default)]
    thinking_tokens: Option<i64>,
}

pub fn parse(line: &[u8], state: &mut State) -> Option<UsageEvent> {
    // Penyaring murah: sebagian besar isi log bukan baris pemakaian.
    memmem::find(line, b"\"usage\"")?;
    let line: Line = serde_json::from_slice(line).ok()?;
    if line.kind != "assistant" {
        return None;
    }
    if state.project.is_none() {
        state.project = line.cwd.map(|path| clean_path(&path));
    }
    let message = line.message?;
    let usage = message.usage?;
    let model = message.model?;
    if model == "<synthetic>" {
        return None;
    }

    let ts = parse_time(&line.timestamp?)?;
    let place =
        if line.entrypoint.is_some_and(|name| name == "claude-desktop") { &DESKTOP } else { &TERMINAL };
    place.fetch_max(ts, Ordering::Relaxed);
    let written = usage.cache_creation_input_tokens.unwrap_or(0);
    let write_1h =
        usage.cache_creation.and_then(|cache| cache.ephemeral_1h_input_tokens).unwrap_or(0).min(written);
    Some(UsageEvent {
        key: format!("cl:{}", message.id?),
        tool: CLAUDE,
        model: model.into_owned(),
        session: line.session?.into_owned(),
        project: state.project.clone().unwrap_or_default(),
        ts,
        input: usage.input_tokens.unwrap_or(0),
        cache_read: usage.cache_read_input_tokens.unwrap_or(0),
        write_5m: written - write_1h,
        write_1h,
        output: usage.output_tokens.unwrap_or(0),
        thinking: usage.output_tokens_details.and_then(|details| details.thinking_tokens).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_cache_writes_by_lifetime() {
        let line = br#"{"type":"assistant","timestamp":"2026-12-28T01:00:00.000Z","sessionId":"s","cwd":"C:\\kerja","message":{"id":"m1","model":"claude-opus-5-6","usage":{"input_tokens":2,"output_tokens":9,"cache_read_input_tokens":100,"cache_creation_input_tokens":30,"cache_creation":{"ephemeral_1h_input_tokens":20,"ephemeral_5m_input_tokens":10},"output_tokens_details":{"thinking_tokens":4}}}}"#;
        let event = parse(line, &mut State::default()).unwrap();
        assert_eq!((event.write_5m, event.write_1h, event.thinking), (10, 20, 4));
        assert_eq!(event.project, r"C:\kerja");
    }

    #[test]
    fn ignores_synthetic_messages() {
        let line = br#"{"type":"assistant","timestamp":"2026-12-28T01:00:00Z","sessionId":"s","message":{"id":"m","model":"<synthetic>","usage":{}}}"#;
        assert!(parse(line, &mut State::default()).is_none());
    }
}
