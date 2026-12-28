//! Log Codex: `~/.codex/sessions/**/*.jsonl` dan versi terkompresinya.

use std::path::PathBuf;

use memchr::memmem;
use serde::{Deserialize, Serialize};

use super::{CODEX, clean_path, parse_time};
use crate::db::accounts::Limit;
use crate::db::events::UsageEvent;
use crate::paths::home;

pub fn roots() -> [PathBuf; 2] {
    let base = home().join(".codex");
    [base.join("sessions"), base.join("archived_sessions")]
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    session: Option<String>,
    project: String,
    model: String,
}

#[derive(Debug, Default)]
pub struct Parsed {
    pub event: Option<UsageEvent>,
    pub limits: Vec<Limit>,
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    timestamp: String,
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    id: Option<String>,
    cwd: Option<String>,
    model: Option<String>,
    info: Option<Info>,
    rate_limits: Option<RateLimits>,
}

#[derive(Deserialize)]
struct Info {
    total_token_usage: Option<Tokens>,
    last_token_usage: Option<Tokens>,
}

#[derive(Deserialize)]
struct Tokens {
    #[serde(default)]
    input_tokens: i64,
    #[serde(default)]
    cached_input_tokens: i64,
    #[serde(default)]
    cache_write_input_tokens: i64,
    #[serde(default)]
    output_tokens: i64,
    #[serde(default)]
    reasoning_output_tokens: i64,
}

#[derive(Deserialize)]
struct RateLimits {
    limit_id: Option<String>,
    primary: Option<Window>,
    secondary: Option<Window>,
}

#[derive(Deserialize)]
struct Window {
    used_percent: f64,
    window_minutes: Option<i64>,
    resets_at: Option<i64>,
}

pub fn parse(line: &[u8], state: &mut State) -> Option<Parsed> {
    // Penanda jenis selalu ada di awal baris, jadi isi percakapan tidak ikut dicari.
    let head = &line[..line.len().min(400)];
    let interesting = [&b"\"token_count\""[..], b"\"turn_context\"", b"\"session_meta\""]
        .iter()
        .any(|marker| memmem::find(head, marker).is_some());
    if !interesting {
        return None;
    }
    let line: Line = serde_json::from_slice(line).ok()?;
    let payload = line.payload;
    match line.kind.as_str() {
        // Sesi cabang menyalin meta induknya, jadi hanya meta pertama yang dipakai.
        "session_meta" if state.session.is_none() => {
            state.session = payload.id;
            state.project = clean_path(&payload.cwd.unwrap_or_default());
            None
        }
        "turn_context" => {
            state.model = payload.model.unwrap_or_default();
            None
        }
        "event_msg" => {
            let ts = parse_time(&line.timestamp)?;
            Some(Parsed {
                event: payload.info.and_then(|info| usage_event(info, state, ts)),
                limits: payload.rate_limits.map(|limits| windows(limits, ts)).unwrap_or_default(),
            })
        }
        _ => None,
    }
}

fn usage_event(info: Info, state: &State, ts: i64) -> Option<UsageEvent> {
    let total = info.total_token_usage?;
    let last = info.last_token_usage?;
    // Riwayat yang disalin ke sesi cabang membawa total yang sama, sehingga kuncinya juga sama.
    let key = format!(
        "cx:{}:{}:{}:{}",
        total.input_tokens, total.cached_input_tokens, total.output_tokens, total.reasoning_output_tokens
    );
    let cached = last.cached_input_tokens + last.cache_write_input_tokens;
    Some(UsageEvent {
        key,
        tool: CODEX,
        model: if state.model.is_empty() { "unknown".into() } else { state.model.clone() },
        session: state.session.clone().unwrap_or_default(),
        project: state.project.clone(),
        ts,
        input: (last.input_tokens - cached).max(0),
        cache_read: last.cached_input_tokens,
        write_5m: last.cache_write_input_tokens,
        write_1h: 0,
        output: last.output_tokens,
        thinking: last.reasoning_output_tokens,
    })
}

fn windows(limits: RateLimits, ts: i64) -> Vec<Limit> {
    if limits.limit_id.as_deref().is_some_and(|id| id != "codex") {
        return Vec::new();
    }
    [limits.primary, limits.secondary]
        .into_iter()
        .flatten()
        .filter_map(|window| {
            let minutes = window.window_minutes?;
            Some(Limit {
                window: window_name(minutes),
                minutes,
                used: window.used_percent,
                resets_at: window.resets_at.map(|seconds| seconds * 1000),
                observed_at: ts,
                origin: "log".into(),
            })
        })
        .collect()
}

pub fn window_name(minutes: i64) -> String {
    match minutes {
        300 => "five_hour".into(),
        10_080 => "seven_day".into(),
        other => format!("minutes_{other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const META: &[u8] = br#"{"timestamp":"2026-12-28T01:00:00Z","type":"session_meta","payload":{"id":"anak","cwd":"C:\\a"}}"#;
    const PARENT: &[u8] = br#"{"timestamp":"2026-12-28T01:00:00Z","type":"session_meta","payload":{"id":"induk","cwd":"C:\\b"}}"#;
    const COUNT: &[u8] = br#"{"timestamp":"2026-12-28T01:00:01Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":100,"cached_input_tokens":60,"cache_write_input_tokens":10,"output_tokens":5,"reasoning_output_tokens":2},"last_token_usage":{"input_tokens":100,"cached_input_tokens":60,"cache_write_input_tokens":10,"output_tokens":5,"reasoning_output_tokens":2}},"rate_limits":{"limit_id":"codex","primary":{"used_percent":2.5,"window_minutes":300,"resets_at":1798439369},"secondary":null}}}"#;

    #[test]
    fn cached_tokens_are_not_counted_twice() {
        let mut state = State::default();
        assert!(parse(META, &mut state).is_none());
        assert!(parse(PARENT, &mut state).is_none());
        let parsed = parse(COUNT, &mut state).unwrap();
        let event = parsed.event.unwrap();
        assert_eq!((event.input, event.cache_read, event.write_5m, event.output), (30, 60, 10, 5));
        assert_eq!((event.session.as_str(), event.project.as_str()), ("anak", r"C:\a"));
        assert_eq!(parsed.limits[0].window, "five_hour");
        assert_eq!(parsed.limits[0].resets_at, Some(1_798_439_369_000));
    }
}
