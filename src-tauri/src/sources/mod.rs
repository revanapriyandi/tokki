//! Pembaca log lokal dari setiap alat AI.

pub mod claude;
pub mod codex;
pub mod copilot;
pub mod gemini;
pub mod hermes;
pub mod lines;
pub mod opencode;
pub mod pi;
pub mod qwen;
pub mod scan;

use serde::Serialize;

pub const CLAUDE: &str = "claude";
pub const CODEX: &str = "codex";
pub const OPENCODE: &str = "opencode";
pub const COPILOT: &str = "copilot";
pub const GEMINI: &str = "gemini";
pub const QWEN: &str = "qwen";
pub const KILO: &str = "kilo";
pub const HERMES: &str = "hermes";
pub const PI: &str = "pi";
pub const ANTIGRAVITY: &str = "antigravity";

#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub scanning: bool,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub finished_at: Option<i64>,
}

pub fn parse_time(text: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(text).ok().map(|time| time.timestamp_millis())
}

/// Menyamakan penulisan folder yang sama, misalnya `c:/kerja/` dan `\\?\C:\kerja`.
pub fn clean_path(path: &str) -> String {
    let path = path.trim_start_matches(r"\\?\");
    let mut path =
        if path.as_bytes().get(1) == Some(&b':') { path.replace('/', r"\") } else { path.to_owned() };
    if let Some(drive) = path.get_mut(..1) {
        drive.make_ascii_uppercase();
    }
    path.trim_end_matches(['/', '\\']).to_owned()
}

#[cfg(test)]
mod tests {
    use super::clean_path;

    #[test]
    fn spellings_of_one_folder_match() {
        assert_eq!(clean_path(r"\\?\c:\kerja\"), r"C:\kerja");
        assert_eq!(clean_path("c:/kerja"), r"C:\kerja");
        assert_eq!(clean_path("/home/a/"), "/home/a");
        assert_eq!(clean_path(""), "");
    }
}
