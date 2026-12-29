//! Log Qwen Code: `~/.qwen/projects/<proyek>/chats/*.jsonl`.
//!
//! Bentuknya mengikuti `ChatRecord` di repositori Qwen Code.

use std::path::PathBuf;

use memchr::memmem;
use serde_json::Value;

use super::{QWEN, clean_path, parse_time};
use crate::db::events::UsageEvent;
use crate::paths::home;

pub fn root() -> PathBuf {
    home().join(".qwen").join("projects")
}

pub fn parse(line: &[u8]) -> Option<UsageEvent> {
    memmem::find(line, b"\"usageMetadata\"")?;
    let line: Value = serde_json::from_slice(line).ok()?;
    let usage = line["usageMetadata"].as_object().filter(|_| line["type"] == "assistant")?;
    let count = |name: &str| usage.get(name).and_then(Value::as_i64).unwrap_or(0);
    let cached = count("cachedContentTokenCount");
    let output = count("candidatesTokenCount");
    Some(UsageEvent {
        // Sesi cabang menyalin catatan induknya dengan `uuid` yang sama.
        key: format!("qw:{}", line["uuid"].as_str()?),
        tool: QWEN,
        model: line["model"].as_str().unwrap_or("unknown").to_owned(),
        session: line["sessionId"].as_str().unwrap_or_default().to_owned(),
        project: clean_path(line["cwd"].as_str().unwrap_or_default()),
        ts: parse_time(line["timestamp"].as_str()?)?,
        input: (count("promptTokenCount") - cached).max(0),
        cache_read: cached,
        output,
        // Qwen memakai hitungan OpenAI, jadi token berpikir sudah termasuk di dalam output.
        thinking: count("thoughtsTokenCount").min(output),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_usage_from_assistant_records_only() {
        let line = br#"{"uuid":"u","sessionId":"s","timestamp":"2026-12-29T01:00:00Z","type":"assistant","cwd":"C:\\kerja","model":"qwen3-coder","usageMetadata":{"promptTokenCount":100,"cachedContentTokenCount":40,"candidatesTokenCount":20,"thoughtsTokenCount":5,"totalTokenCount":120}}"#;
        let event = parse(line).unwrap();
        assert_eq!((event.input, event.cache_read, event.output, event.thinking), (60, 40, 20, 5));
        assert_eq!(event.project, r"C:\kerja");
        assert!(parse(br#"{"uuid":"u","type":"system","usageMetadata":{}}"#).is_none());
    }
}
