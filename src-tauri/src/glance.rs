//! Pemakaian sekilas: dua baris pendek untuk taskbar Windows, menu bar macOS, dan panel Linux.

use rusqlite::{Connection, Result};
use tauri::AppHandle;

use crate::db::settings::{self, Settings};
use crate::notify::tool_name;
use crate::paths::now_ms;
use crate::usage::pricing::Prices;
use crate::usage::{live, summary};

/// Taskbar sempit, jadi alat selebihnya hanya disebut jumlahnya.
const SHOWN_TOOLS: usize = 2;

/// Hanya pemakaian hari ini: tokennya, lalu alat yang sedang bekerja.
pub fn lines(conn: &Connection, settings: &Settings) -> Result<[String; 2]> {
    let today = summary::today(conn, &Prices::load(conn, &settings.prices)?)?;
    let now = now_ms();
    let live = live::tools(conn, now)?;
    if settings.taskbar_shows == "cost" {
        return Ok(cost_lines(&today, &live));
    }
    let tokens = format!("{} token", compact(today.totals.tokens, &settings.language));
    if live.is_empty() {
        return Ok([tokens, format!("${:.0}", today.totals.cost)]);
    }
    let used = |tool: &str| today.tools.get(tool).copied().unwrap_or_default();
    if let [only] = live.as_slice() {
        // Tokennya sudah ada di baris pertama, jadi nilainya yang ditampilkan.
        return Ok([tokens, format!("{} ${:.0}", tool_name(&only.tool), used(&only.tool).1)]);
    }
    let describe = |tool: &str| format!("{} {}", tool_name(tool), compact(used(tool).0, &settings.language));
    let mut text: Vec<String> = live.iter().take(SHOWN_TOOLS).map(|one| describe(&one.tool)).collect();
    if live.len() > SHOWN_TOOLS {
        text.push(format!("+{}", live.len() - SHOWN_TOOLS));
    }
    Ok([tokens, text.join(" · ")])
}

/// Nilai hari ini, lalu nilai setiap alat yang sedang bekerja.
fn cost_lines(today: &summary::Today, live: &[live::LiveTool]) -> [String; 2] {
    let one = |tool: &str| today.tools.get(tool).map_or(0.0, |used| used.1);
    let mut text: Vec<String> = live
        .iter()
        .take(SHOWN_TOOLS)
        .map(|tool| format!("{} ${:.0}", tool_name(&tool.tool), one(&tool.tool)))
        .collect();
    if live.len() > SHOWN_TOOLS {
        text.push(format!("+{}", live.len() - SHOWN_TOOLS));
    }
    if text.is_empty() {
        text.push("API".into());
    }
    [format!("${:.2}", today.totals.cost), text.join(" · ")]
}

pub fn refresh(app: &AppHandle, conn: &Connection) -> Result<()> {
    let settings = settings::load(conn)?;
    let text = if settings.taskbar { Some(lines(conn, &settings)?) } else { None };
    #[cfg(windows)]
    crate::taskbar::set(app, text);
    #[cfg(not(windows))]
    if let Some(tray) = app.tray_by_id(crate::tray::ID) {
        // Teks kosong dipakai karena sebagian panel Linux mengabaikan judul yang dihapus.
        tray.set_title(Some(text.map(|lines| lines.join(" · ")).unwrap_or_default())).ok();
    }
    Ok(())
}

/// Tiga angka penting dengan satuan K, M, dan B, sama seperti `compact` di `format.ts`.
pub fn compact(value: i64, language: &str) -> String {
    let units = [(1e9, "B"), (1e6, "M"), (1e3, "K")];
    let Some((size, unit)) = units.into_iter().find(|(size, _)| value as f64 >= size * 0.9995) else {
        return value.to_string();
    };
    let scaled = value as f64 / size;
    let digits = if scaled >= 99.95 {
        0
    } else if scaled >= 9.995 {
        1
    } else {
        2
    };
    let mut text = format!("{scaled:.digits$}");
    if digits > 0 {
        text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    if language != "en" {
        text = text.replace('.', ",");
    }
    text + unit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn the_second_line_names_the_tools_at_work() {
        let conn = db::memory();
        let settings = Settings::default();
        let event = |key: &str, tool| UsageEvent {
            key: key.into(),
            tool,
            ts: now_ms(),
            input: 2_500_000,
            ..Default::default()
        };
        assert_eq!(lines(&conn, &settings).unwrap(), ["0 token", "$0"]);
        db::events::upsert(&conn, &[event("1", "claude")]).unwrap();
        assert_eq!(lines(&conn, &settings).unwrap(), ["2,5M token", "Claude $0"]);
        db::events::upsert(&conn, &[event("2", "codex"), event("3", "gemini")]).unwrap();
        assert!(lines(&conn, &settings).unwrap()[1].ends_with(" · +1"));
    }

    #[test]
    fn numbers_match_the_dashboard() {
        assert_eq!(compact(19_700_000_000, "id"), "19,7B");
        assert_eq!(compact(162_000_000, "en"), "162M");
        assert_eq!(compact(999_950, "en"), "1M");
        assert_eq!(compact(4_540_000, "en"), "4.54M");
        assert_eq!(compact(100_000, "id"), "100K");
        assert_eq!(compact(950, "id"), "950");
    }
}
