//! Pembukaan singkat, sekali untuk setiap versi. Yang baru dipasang lewat installer Windows sudah melihatnya di sana.

use rusqlite::{Connection, Result};
use tauri::State;

use crate::db::{self, settings, settings::Settings};
use crate::state::AppState;

const SEEN: &str = "openingVersion";
const VERSION: &str = env!("CARGO_PKG_VERSION");
#[cfg(windows)]
const WELCOMED: &str = "--welcomed";

/// Benar hanya untuk panggilan pertama di versi ini.
fn is_new(conn: &Connection) -> Result<bool> {
    let is_new = settings::read_value(conn, SEEN)?.as_deref() != Some(VERSION);
    if is_new {
        settings::write_value(conn, SEEN, VERSION)?;
    }
    Ok(is_new)
}

/// Di Windows digambar memenuhi layar. Antarmuka web memintanya sendiri lewat `take_opening`.
#[cfg(windows)]
pub fn play(settings: &Settings) {
    if crate::tray::wants_web() || std::env::var_os(crate::TEST_WINDOW).is_some() {
        return;
    }
    let is_welcomed = std::env::args().any(|argument| argument == WELCOMED);
    let is_new = db::open(&crate::paths::data_dir().join("tokki.db")).and_then(|conn| is_new(&conn));
    let is_calm = settings.reduce_motion || !crate::native::app::window::animates();
    if is_new.unwrap_or(false) && !is_welcomed && !is_calm {
        crate::native::stage::opening(&settings.language);
    }
}

#[cfg(not(windows))]
pub fn play(_: &Settings) {}

#[tauri::command(async)]
pub fn take_opening(state: State<AppState>) -> bool {
    db::open(&state.database).and_then(|conn| is_new(&conn)).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    #[test]
    fn each_version_opens_once() {
        let conn = crate::db::memory();
        assert!(super::is_new(&conn).unwrap());
        assert!(!super::is_new(&conn).unwrap());
        crate::db::settings::write_value(&conn, super::SEEN, "0.0.1").unwrap();
        assert!(super::is_new(&conn).unwrap());
    }
}
