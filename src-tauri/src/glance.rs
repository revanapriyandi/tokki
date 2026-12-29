//! Pemakaian sekilas: dua baris pendek untuk taskbar Windows, menu bar macOS, dan panel Linux.

use rusqlite::{Connection, Result};
use tauri::AppHandle;

use crate::accounts::view;
use crate::db::settings::{self, Settings};
use crate::notify::{is_current, tool_name};
use crate::paths::now_ms;
use crate::usage::summary;

/// Baris pertama selalu token hari ini. Baris kedua jatah tertinggi, atau biaya bila belum ada data limit.
pub fn lines(conn: &Connection, settings: &Settings) -> Result<[String; 2]> {
    let today = summary::today(conn, &settings.prices)?;
    let now = now_ms();
    let peak = view::list(conn)?
        .iter()
        .filter(|account| account.active && account.allowed == Some(true))
        .flat_map(|account| account.limits.iter().map(move |limit| (account.tool, limit)))
        .filter(|(_, limit)| is_current(limit, now))
        .max_by(|(_, a), (_, b)| a.used.total_cmp(&b.used))
        .map(|(tool, limit)| format!("{} {:.0}%", tool_name(tool), limit.used));
    let tokens = format!("{} token", compact(today.tokens, &settings.language));
    Ok([tokens, peak.unwrap_or_else(|| format!("${:.0}", today.cost))])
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
fn compact(value: i64, language: &str) -> String {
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
    use super::compact;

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
