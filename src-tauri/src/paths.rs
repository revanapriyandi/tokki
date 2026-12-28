//! Lokasi folder rumah dan data aplikasi.

use std::path::PathBuf;

/// `METERAN_HOME` mengarahkan pembacaan log dan login ke folder contoh.
pub fn home() -> PathBuf {
    std::env::var_os("METERAN_HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// `METERAN_DATA_DIR` dipakai saat menguji agar data asli tidak tersentuh.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("METERAN_DATA_DIR") {
        return PathBuf::from(dir);
    }
    config_dir().join("Meteran")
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

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
