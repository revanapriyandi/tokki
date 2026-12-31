//! Lokasi folder rumah dan data aplikasi.

use std::path::PathBuf;

/// `TOKKI_HOME` mengarahkan pembacaan log dan login ke folder contoh.
pub fn home() -> PathBuf {
    std::env::var_os("TOKKI_HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// `TOKKI_DATA_DIR` dipakai saat menguji agar data asli tidak tersentuh.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("TOKKI_DATA_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    if let Some(dir) = crate::store::data_dir() {
        return dir;
    }
    config_dir().join("Tokki")
}

/// Folder data aplikasi milik pengguna di setiap sistem operasi.
pub fn config_dir() -> PathBuf {
    if cfg!(target_os = "macos") {
        return home().join("Library/Application Support");
    }
    let (variable, fallback) =
        if cfg!(windows) { ("APPDATA", "AppData/Roaming") } else { ("XDG_CONFIG_HOME", ".config") };
    std::env::var_os(variable).map(PathBuf::from).unwrap_or_else(|| home().join(fallback))
}

/// Data aplikasi Claude Desktop. Ikut berpindah bersama `TOKKI_HOME`, supaya uji tidak membaca data asli.
pub fn claude_desktop_dir() -> PathBuf {
    if std::env::var_os("TOKKI_HOME").is_some() {
        return home().join("Claude");
    }
    config_dir().join("Claude")
}

/// Folder ini memuat email, nama proyek, dan login tambahan. Di Windows, izinnya sudah mengikuti AppData.
#[cfg(unix)]
pub fn keep_private(folder: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
pub fn keep_private(_: &std::path::Path) -> std::io::Result<()> {
    Ok(())
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
