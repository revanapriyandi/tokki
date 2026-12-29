//! Memberi tahu bila ada rilis baru di GitHub. Tidak ada data pengguna yang dikirim.

use rusqlite::{Connection, Result};
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use ureq::Agent;

use crate::accounts::view;
use crate::db::{connections, settings};
use crate::notify;
use crate::paths::now_ms;
use crate::state::UPDATE_FOUND;

const API: &str = "https://api.github.com/repos/revanapriyandi/tokki/releases/latest";
pub const PAGE: &str = "https://github.com/revanapriyandi/tokki/releases/latest";
const INTERVAL_MS: i64 = 24 * 60 * 60 * 1000;

/// Dialog akun menjanjikan belum ada koneksi internet, jadi Tokki menunggu sampai dialog itu dijawab.
pub fn may_connect(conn: &Connection) -> Result<bool> {
    let answered = !connections::consents(conn)?.is_empty();
    Ok(answered || view::list(conn)?.iter().all(|account| account.status != "pending"))
}

/// Sekali sehari.
pub fn check_if_due(
    app: &AppHandle,
    conn: &Connection,
    agent: &Agent,
    settings: &settings::Settings,
) -> Result<()> {
    let last = settings::read_value(conn, "updateCheckedAt")?.and_then(|text| text.parse().ok()).unwrap_or(0);
    let now = now_ms();
    if !settings.check_updates || now - last < INTERVAL_MS || !may_connect(conn)? {
        return Ok(());
    }
    settings::write_value(conn, "updateCheckedAt", &now.to_string())?;
    let Some(version) = latest(agent) else { return Ok(()) };
    if is_newer(&version, env!("CARGO_PKG_VERSION"))
        && settings::read_value(conn, "updateVersion")?.as_ref() != Some(&version)
    {
        settings::write_value(conn, "updateVersion", &version)?;
        app.emit(UPDATE_FOUND, ()).ok();
        notify::update(app, settings, &version);
    }
    Ok(())
}

/// Versi baru yang diketahui, atau `None` bila aplikasi ini sudah yang terbaru.
pub fn available(conn: &Connection) -> Result<Option<String>> {
    Ok(settings::read_value(conn, "updateVersion")?
        .filter(|version| is_newer(version, env!("CARGO_PKG_VERSION"))))
}

fn latest(agent: &Agent) -> Option<String> {
    let mut response = agent.get(API).header("Accept", "application/vnd.github+json").call().ok()?;
    let body: Value = (response.status() == 200).then(|| response.body_mut().read_json().ok())??;
    Some(body["tag_name"].as_str()?.trim_start_matches('v').to_owned())
}

/// Versi yang bukan tiga angka dianggap tidak lebih baru, jadi teks aneh tidak pernah ditampilkan.
fn is_newer(candidate: &str, current: &str) -> bool {
    let parse = |text: &str| -> Option<[u32; 3]> {
        let parts: Vec<u32> = text.split('.').map(str::parse).collect::<std::result::Result<_, _>>().ok()?;
        parts.try_into().ok()
    };
    matches!((parse(candidate), parse(current)), (Some(new), Some(old)) if new > old)
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn compares_numbers_not_text() {
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.2.0-beta", "0.1.0"));
        assert!(!is_newer("<b>9</b>", "0.1.0"));
    }
}
