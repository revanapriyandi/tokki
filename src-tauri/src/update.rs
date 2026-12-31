//! Mencari rilis baru di GitHub dan memasangnya bila diminta. Tidak ada data pengguna yang dikirim.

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
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const INTERVAL_MS: i64 = 4 * 60 * 60 * 1000;
pub const CHECKED_AT: &str = "updateCheckedAt";
/// Pemasangan otomatis yang gagal tidak diulang terus untuk versi yang sama.
const TRIED: &str = "updateTried";

/// Dialog akun menjanjikan belum ada koneksi internet, jadi Tokki menunggu sampai dialog itu dijawab.
pub fn may_connect(conn: &Connection) -> Result<bool> {
    let answered = !connections::consents(conn)?.is_empty();
    Ok(answered || view::list(conn)?.iter().all(|account| account.status != "pending"))
}

/// Versi dari Microsoft Store diperbarui oleh Store, jadi Tokki tidak mencari atau memasang apa pun sendiri.
pub fn is_managed() -> bool {
    #[cfg(windows)]
    return crate::store::packaged();
    #[cfg(not(windows))]
    false
}

/// Beberapa kali sehari.
pub fn check_if_due(
    app: &AppHandle,
    conn: &Connection,
    agent: &Agent,
    settings: &settings::Settings,
) -> Result<()> {
    let last = settings::read_value(conn, CHECKED_AT)?.and_then(|text| text.parse().ok()).unwrap_or(0);
    if is_managed() || !settings.check_updates || !may_connect(conn)? {
        return Ok(());
    }
    if now_ms() - last >= INTERVAL_MS
        && let known = available(conn)?
        && check(app, conn, agent)?
        && let Some(version) = available(conn)?
        && known.as_ref() != Some(&version)
        && settings.notify_updates
    {
        notify::update(app, settings, &version, installs_itself(app, conn, settings)?.is_some());
    }
    #[cfg(windows)]
    if let Some(version) = installs_itself(app, conn, settings)? {
        settings::write_value(conn, TRIED, &version)?;
        if let Err(error) = install(app, agent, true) {
            eprintln!("pembaruan gagal: {error}");
        }
    }
    Ok(())
}

/// Bertanya ke GitHub dan mencatat versi terbarunya. Mengembalikan apakah GitHub menjawab.
pub fn check(app: &AppHandle, conn: &Connection, agent: &Agent) -> Result<bool> {
    settings::write_value(conn, CHECKED_AT, &now_ms().to_string())?;
    let Some(version) = latest(agent).as_ref().and_then(version_of) else { return Ok(false) };
    settings::write_value(conn, "updateVersion", &version)?;
    if is_newer(&version, CURRENT) {
        app.emit(UPDATE_FOUND, ()).ok();
    }
    Ok(true)
}

/// Versi yang boleh dipasang sendiri sekarang. Jendela yang sedang dipakai tidak pernah ditutup tiba-tiba.
fn installs_itself(
    app: &AppHandle,
    conn: &Connection,
    settings: &settings::Settings,
) -> Result<Option<String>> {
    let may = settings.auto_update && is_installed() && !crate::tray::is_main_open(app);
    let tried = settings::read_value(conn, TRIED)?;
    Ok(available(conn)?.filter(|version| may && tried.as_ref() != Some(version)))
}

/// Versi baru yang diketahui, atau `None` bila aplikasi ini sudah yang terbaru.
pub fn available(conn: &Connection) -> Result<Option<String>> {
    if is_managed() {
        return Ok(None);
    }
    Ok(settings::read_value(conn, "updateVersion")?.filter(|version| is_newer(version, CURRENT)))
}

/// Dipasang lewat installer, jadi bisa diganti oleh installer versi berikutnya.
pub fn is_installed() -> bool {
    let program = std::env::current_exe().ok();
    cfg!(windows) && program.is_some_and(|path| path.with_file_name("uninstall.exe").exists())
}

fn latest(agent: &Agent) -> Option<Value> {
    let mut response = agent.get(API).header("Accept", "application/vnd.github+json").call().ok()?;
    (response.status() == 200).then(|| response.body_mut().read_json().ok())?
}

fn version_of(release: &Value) -> Option<String> {
    Some(release["tag_name"].as_str()?.trim_start_matches('v').to_owned())
}

/// Versi yang bukan tiga angka dianggap tidak lebih baru, jadi teks aneh tidak pernah ditampilkan.
fn is_newer(candidate: &str, current: &str) -> bool {
    let parse = |text: &str| -> Option<[u32; 3]> {
        let parts: Vec<u32> = text.split('.').map(str::parse).collect::<std::result::Result<_, _>>().ok()?;
        parts.try_into().ok()
    };
    matches!((parse(candidate), parse(current)), (Some(new), Some(old)) if new > old)
}

#[cfg(windows)]
pub use installer::install;

#[cfg(windows)]
mod installer {
    use std::process::Command;
    use std::time::Duration;

    use serde_json::Value;
    use sha2::{Digest, Sha256};
    use tauri::AppHandle;
    use ureq::Agent;

    use super::{CURRENT, is_newer, latest, version_of};
    use crate::paths::data_dir;

    const MAX_BYTES: u64 = 200 * 1024 * 1024;

    #[derive(Debug, PartialEq)]
    struct Asset {
        name: String,
        url: String,
        sha256: String,
    }

    /// Mengunduh installer, mencocokkan checksum-nya, menjalankannya diam-diam, lalu menutup Tokki. Sesudahnya Tokki
    /// terbuka lagi, dan `hidden` membuatnya kembali ke tray saja.
    pub fn install(app: &AppHandle, agent: &Agent, hidden: bool) -> Result<(), &'static str> {
        let release = latest(agent).ok_or("download")?;
        let asset = asset(&release).ok_or("download")?;
        let bytes = download(&asset)?;
        let folder = data_dir().join("update");
        let file = folder.join(&asset.name);
        // Sisa pembaruan sebelumnya ikut terhapus.
        std::fs::remove_dir_all(&folder).ok();
        std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&file, bytes)).map_err(|_| "start")?;
        // `/R` membuka Tokki lagi setelah terpasang, dan `/ARGS` harus terakhir.
        let reopen: &[&str] = if hidden { &["/ARGS", crate::HIDDEN_FLAG] } else { &[] };
        Command::new(&file).args(["/S", "/R", "/UPDATE"]).args(reopen).spawn().map_err(|_| "start")?;
        app.exit(0);
        Ok(())
    }

    /// Hanya installer dari rilis Tokki sendiri yang diterima.
    fn asset(release: &Value) -> Option<Asset> {
        let version = version_of(release).filter(|version| is_newer(version, CURRENT))?;
        let name = format!("Tokki_{version}_x64-setup.exe");
        let found = release["assets"].as_array()?.iter().find(|asset| asset["name"] == name.as_str())?;
        let url = format!("https://github.com/revanapriyandi/tokki/releases/download/v{version}/{name}");
        let sha256 = found["digest"].as_str()?.strip_prefix("sha256:")?.to_ascii_lowercase();
        (found["browser_download_url"] == url.as_str()).then_some(Asset { name, url, sha256 })
    }

    fn download(asset: &Asset) -> Result<Vec<u8>, &'static str> {
        // GitHub mengalihkan unduhan ke penyimpanannya, jadi pengalihan diikuti di sini saja.
        let config = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(600)))
            .https_only(true)
            .max_redirects(5)
            .build();
        let agent = crate::address::agent(config);
        let mut response = agent.get(&asset.url).call().map_err(|_| "download")?;
        let bytes =
            response.body_mut().with_config().limit(MAX_BYTES).read_to_vec().map_err(|_| "download")?;
        let digest: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        if digest == asset.sha256 { Ok(bytes) } else { Err("checksum") }
    }

    #[cfg(test)]
    mod tests {
        use serde_json::json;

        use super::*;

        fn release(version: &str, url: &str) -> Value {
            let name = format!("Tokki_{version}_x64-setup.exe");
            json!({ "tag_name": format!("v{version}"), "assets": [
                { "name": name, "browser_download_url": format!("{url}/v{version}/{name}"), "digest": "sha256:AB" },
            ]})
        }

        #[test]
        fn only_a_newer_installer_from_this_repository_is_accepted() {
            let home = "https://github.com/revanapriyandi/tokki/releases/download";
            assert_eq!(asset(&release("99.0.0", home)).unwrap().sha256, "ab");
            assert_eq!(asset(&release("99.0.0", "https://contoh.id")), None);
            assert_eq!(asset(&release("0.0.1", home)), None);
        }

        /// Mengunduh installer v0.4.0 yang asli tanpa menjalankannya.
        #[test]
        #[ignore = "memakai internet"]
        fn a_changed_installer_is_refused() {
            let mut asset = Asset {
                name: String::new(),
                url: "https://github.com/revanapriyandi/tokki/releases/download/v0.4.0/Tokki_0.4.0_x64-setup.exe".into(),
                sha256: "ee667ec863d8b9712128cefa80284a0220096c850c502f838f1a6f8f6fac78d6".into(),
            };
            assert_eq!(download(&asset).unwrap().len(), 5_087_719);
            asset.sha256.replace_range(0..1, "f");
            assert_eq!(download(&asset), Err("checksum"));
        }
    }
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
