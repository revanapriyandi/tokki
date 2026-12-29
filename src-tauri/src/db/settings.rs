//! Pengaturan pengguna, disimpan sebagai satu dokumen JSON.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Result};
use serde::{Deserialize, Serialize};

use crate::usage::pricing::Price;

pub const MIN_INTERVAL_MINUTES: i64 = 30;
pub const MIN_GAP_SECONDS: i64 = 30;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub hide_emails: bool,
    pub auto_check: bool,
    pub interval_minutes: i64,
    pub gap_seconds: i64,
    pub pause_on_metered: bool,
    pub notify: bool,
    pub warn_percent: f64,
    pub critical_percent: f64,
    pub monthly_budget: Option<f64>,
    pub close_to_tray: bool,
    pub check_updates: bool,
    /// Satu pemberitahuan untuk setiap versi baru.
    pub notify_updates: bool,
    /// Memasang versi baru sendiri. Hanya berlaku untuk pemasangan lewat installer Windows.
    pub auto_update: bool,
    /// Seberapa sering log dibaca.
    pub scan_seconds: u64,
    /// Alat yang lognya tidak dibaca.
    pub disabled_sources: Vec<String>,
    /// Harga model mengikuti daftar terbaru.
    pub update_prices: bool,
    /// Token dan limit di taskbar Windows, menu bar macOS, atau panel Linux.
    pub taskbar: bool,
    /// Kapan maskot muncul: `off`, `minimized`, atau `hidden` (juga saat ditutup ke tray).
    pub mascot: String,
    /// `boss`, `cool`, `cute`, `rabbit`, atau `image`.
    pub mascot_kind: String,
    pub mascot_coat: String,
    pub mascot_size: String,
    /// Sesekali berjalan sendiri di layar.
    pub mascot_walk: bool,
    /// Akun yang diikuti. Kosong berarti semua akun yang sedang dipakai.
    pub mascot_account: String,
    pub prices: BTreeMap<String, Price>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "id".into(),
            theme: "system".into(),
            hide_emails: false,
            auto_check: true,
            interval_minutes: 60,
            gap_seconds: 60,
            pause_on_metered: true,
            notify: true,
            warn_percent: 75.0,
            critical_percent: 90.0,
            monthly_budget: None,
            close_to_tray: true,
            check_updates: true,
            notify_updates: true,
            auto_update: false,
            scan_seconds: 30,
            disabled_sources: Vec::new(),
            update_prices: true,
            taskbar: false,
            mascot: "minimized".into(),
            mascot_kind: "boss".into(),
            mascot_coat: "black".into(),
            mascot_size: "medium".into(),
            mascot_walk: true,
            mascot_account: String::new(),
            prices: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// Batas bawah ini melindungi akun dari permintaan yang terlalu rapat.
    pub fn sanitized(mut self) -> Self {
        self.interval_minutes = self.interval_minutes.clamp(MIN_INTERVAL_MINUTES, 24 * 60);
        self.gap_seconds = self.gap_seconds.clamp(MIN_GAP_SECONDS, 600);
        self.scan_seconds = self.scan_seconds.clamp(10, 600);
        self.warn_percent = self.warn_percent.clamp(1.0, 99.0);
        self.critical_percent = self.critical_percent.clamp(self.warn_percent, 100.0);
        self.monthly_budget = self.monthly_budget.filter(|value| *value > 0.0);
        self.prices.retain(|_, price| price.is_valid());
        self
    }
}

pub fn load(conn: &Connection) -> Result<Settings> {
    Ok(read_value(conn, "settings")?
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .unwrap_or_default()
        .sanitized())
}

pub fn read_value(conn: &Connection, key: &str) -> Result<Option<String>> {
    conn.query_row("SELECT value FROM kv WHERE key = ?1", [key], |row| row.get(0)).optional()
}

pub fn write_value(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute("INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)", [key, value])?;
    Ok(())
}

pub fn save(conn: &Connection, settings: &Settings) -> Result<()> {
    let text = serde_json::to_string(settings).expect("pengaturan selalu dapat ditulis sebagai JSON");
    write_value(conn, "settings", &text)
}
