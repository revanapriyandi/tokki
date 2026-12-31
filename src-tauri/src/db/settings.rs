//! Pengaturan pengguna, disimpan sebagai satu dokumen JSON.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Result};
use serde::{Deserialize, Serialize};

use crate::reminder::Reminder;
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
    /// Kabar saat jatah kembali penuh dan saat anggaran tercapai. Hanya berlaku bila `notify` menyala.
    pub notify_resets: bool,
    pub notify_budget: bool,
    /// Konteks sesi yang sedang berjalan hampir penuh.
    pub notify_context: bool,
    /// Laporan minggu lalu sudah siap.
    pub notify_weekly: bool,
    /// Sesi yang lama bekerja baru saja berhenti.
    pub notify_finished: bool,
    pub warn_percent: f64,
    pub critical_percent: f64,
    pub monthly_budget: Option<f64>,
    /// Batas biaya bulanan menurut folder proyeknya.
    pub project_budgets: BTreeMap<String, f64>,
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
    /// Angka utama di taskbar: `tokens` atau `cost`.
    pub taskbar_shows: String,
    /// Besar tampilan jendela utama, 1 berarti ukuran biasa.
    pub zoom: f64,
    pub reduce_motion: bool,
    /// Kapan maskot muncul: `off`, `minimized`, atau `hidden` (juga saat ditutup ke tray).
    pub mascot: String,
    /// `boss`, `cool`, `cute`, `rabbit`, atau `image`.
    pub mascot_kind: String,
    pub mascot_coat: String,
    /// Aksesori dari hadiah level. Kosong berarti polos.
    pub mascot_wear: String,
    pub mascot_size: String,
    /// Sesekali berjalan sendiri di layar.
    pub mascot_walk: bool,
    /// Tunduk pada gravitasi: jatuh saat dilepas, dan di Windows juga naik ke jendela lain.
    pub mascot_desk: bool,
    /// Sesekali menyapa lebih dulu dengan kalimat bawaannya.
    /// Lama bekerja tanpa jeda sebelum disuruh istirahat. Nol berarti mati.
    pub break_minutes: u32,
    /// `HH:MM`, atau kosong bila tidak diingatkan tidur.
    pub bedtime: String,
    /// Baterai hampir habis, memori penuh, dan laptop yang tidak pernah dimatikan.
    pub remind_device: bool,
    pub prayer: bool,
    /// Menit sebelum waktunya. Nol berarti hanya tepat waktu.
    pub prayer_before: u32,
    /// Untuk jadwal salat dan cuaca, dari daftar di `prayer.rs`.
    pub city: String,
    pub reminders: Vec<Reminder>,
    /// Topi tidur di malam hari.
    pub mascot_hours: bool,
    /// Payung saat hujan dan caping saat panas. Menanyakan cuaca kota itu ke Open-Meteo, jadi mati sejak awal.
    pub mascot_weather: bool,
    pub mascot_talks: bool,
    /// Membesar dan bermalasan di tengah layar saat laptopnya menganggur. Hanya di Windows.
    pub mascot_lazes: bool,
    /// Yang menjawab obrolan: `off`, `claude`, atau `codex`, lewat CLI resminya.
    pub mascot_ai: String,
    /// Sapaan baru dari AI sekali sehari. Memakai jatah akun, jadi mati sejak awal.
    pub mascot_fresh: bool,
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
            notify_resets: true,
            notify_budget: true,
            notify_context: true,
            notify_weekly: true,
            notify_finished: true,
            warn_percent: 75.0,
            critical_percent: 90.0,
            monthly_budget: None,
            project_budgets: BTreeMap::new(),
            close_to_tray: true,
            check_updates: true,
            notify_updates: true,
            auto_update: false,
            scan_seconds: 30,
            disabled_sources: Vec::new(),
            update_prices: true,
            taskbar: false,
            taskbar_shows: "tokens".into(),
            zoom: 1.0,
            reduce_motion: false,
            mascot: "minimized".into(),
            mascot_kind: "boss".into(),
            mascot_coat: "black".into(),
            mascot_wear: String::new(),
            mascot_size: "medium".into(),
            mascot_walk: true,
            mascot_desk: true,
            break_minutes: 60,
            bedtime: "23:00".into(),
            remind_device: true,
            prayer: false,
            prayer_before: 10,
            city: "Jakarta".into(),
            reminders: Vec::new(),
            mascot_hours: true,
            mascot_weather: false,
            mascot_talks: true,
            mascot_lazes: true,
            mascot_ai: "auto".into(),
            mascot_fresh: false,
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
        self.zoom = if self.zoom.is_finite() { self.zoom.clamp(0.8, 1.5) } else { 1.0 };
        self.scan_seconds = self.scan_seconds.clamp(10, 600);
        self.warn_percent = self.warn_percent.clamp(1.0, 99.0);
        self.critical_percent = self.critical_percent.clamp(self.warn_percent, 100.0);
        self.monthly_budget = self.monthly_budget.filter(|value| *value > 0.0);
        self.project_budgets.retain(|_, value| value.is_finite() && *value > 0.0);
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

/// Pengaturan dari berkas. Berkas JSON lain ditolak, bukan diam-diam menjadi pengaturan bawaan.
pub fn parse(text: &str) -> Option<Settings> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value.get("intervalMinutes").and(value.get("language"))?;
    serde_json::from_value::<Settings>(value).ok().map(Settings::sanitized)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settings_file_survives_a_round_trip_and_other_files_are_refused() {
        let settings = Settings { zoom: 1.25, language: "en".into(), ..Default::default() };
        let text = serde_json::to_string(&settings).unwrap();
        assert_eq!(parse(&text), Some(settings));
        assert_eq!(parse(&text.replace("1.25", "99")).unwrap().zoom, 1.5);
        assert!(parse("{\"tokens\": 1}").is_none() && parse("bukan json").is_none());
    }
}
