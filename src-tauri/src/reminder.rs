//! Pengingat: istirahat, jam tidur, keadaan laptop, waktu salat, dan buatan pengguna sendiri. Semuanya dihitung di
//! komputer ini. Maskot yang menyampaikannya bila sedang tampil, selain itu pemberitahuan sistem.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{DateTime, Datelike, Days, Local, NaiveTime, Weekday};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::db::accounts::first_notice;
use crate::db::settings::{self, Settings};
use crate::state::{AppState, SETTINGS_CHANGED};
use crate::{companion, db, notify, prayer, weather};

const EVERY: Duration = Duration::from_secs(10);
/// Yang terlewat lebih lama dari ini, misalnya karena laptopnya tidur, tidak disampaikan lagi.
const LATEST: i64 = 10;
/// Diam selama ini sudah dihitung istirahat.
const BREAK_SECONDS: f32 = 3.0 * 60.0;
#[cfg(windows)]
const SNOOZE: Duration = Duration::from_secs(10 * 60);
/// Jam tidur diingatkan lagi setiap sekian menit, sampai lima jam sesudahnya.
const NIGHT_EVERY: i64 = 45;
const NIGHT_LASTS: i64 = 5 * 60;
const LOW_BATTERY: u8 = 15;
const FULL_MEMORY: u32 = 93;
const LONG_UPTIME_DAYS: u64 = 3;
const LONGEST_TEXT: usize = 120;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Reminder {
    pub id: String,
    pub text: String,
    /// `HH:MM`.
    pub time: String,
    /// `daily`, `workdays`, `weekend`, atau `once`.
    pub days: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Nudge {
    /// Nama kejadiannya di `lines.json`.
    pub kind: &'static str,
    pub title: String,
    pub text: String,
}

/// Keadaan laptopnya. Kosong bila sistemnya tidak bisa memberi tahu.
#[derive(Debug, Clone, Copy, Default)]
pub struct Device {
    pub idle: Option<f32>,
    /// Persen baterai saat tidak dicolok.
    pub battery: Option<u8>,
    pub memory: Option<u32>,
    pub uptime_days: Option<u64>,
}

/// Yang diingat selama Tokki terbuka.
#[derive(Default)]
struct Memory {
    active: f32,
    crowded: u32,
}

static SNOOZED: Mutex<Vec<(Instant, Nudge)>> = Mutex::new(Vec::new());

/// Tombol tundanya hanya ada di kartu maskot Windows.
#[cfg(windows)]
pub fn snooze(nudge: Nudge) {
    SNOOZED.lock().unwrap().push((Instant::now() + SNOOZE, nudge));
}

pub fn parse(time: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(time.trim(), "%H:%M").ok()
}

/// Menit yang sudah lewat sejak jam itu, dalam putaran 24 jam.
fn since(now: DateTime<Local>, time: NaiveTime) -> i64 {
    (prayer::minutes(now.time()) - prayer::minutes(time)).rem_euclid(24 * 60)
}

fn is_day(days: &str, now: DateTime<Local>) -> bool {
    let is_weekend = matches!(now.weekday(), Weekday::Sat | Weekday::Sun);
    match days {
        "workdays" => !is_weekend,
        "weekend" => is_weekend,
        _ => true,
    }
}

/// Kejadian yang waktunya tiba, dengan kunci supaya hanya disampaikan sekali.
struct Due {
    key: String,
    kind: &'static str,
    title: String,
    /// Tulisan pengguna sendiri, yang menggantikan kalimat maskot.
    text: Option<String>,
}

fn due(settings: &Settings, now: DateTime<Local>, device: Device, memory: &mut Memory) -> Vec<Due> {
    let words = |key: &str, values: &[(&str, &str)]| companion::word(&settings.language, key, values);
    let today = now.date_naive();
    let is_here = device.idle.is_none_or(|idle| idle < BREAK_SECONDS);
    let mut found = Vec::new();
    let mut add = |key: String, kind, title: String, text| found.push(Due { key, kind, title, text });

    if let Some(idle) = device.idle {
        memory.active = if idle < BREAK_SECONDS { memory.active + EVERY.as_secs_f32() } else { 0.0 };
        let most = settings.break_minutes as f32 * 60.0;
        if settings.break_minutes > 0 && memory.active >= most {
            memory.active = 0.0;
            let minutes = settings.break_minutes.to_string();
            add(
                format!("break|{}", now.timestamp()),
                "busy",
                words("nudge.break", &[("minutes", &minutes)]),
                None,
            );
        }
    }
    if let Some(bed) = parse(&settings.bedtime) {
        let late = since(now, bed);
        if is_here && late < NIGHT_LASTS && late % NIGHT_EVERY < LATEST {
            // Lewat tengah malam masih malam yang sama.
            let night = if prayer::minutes(now.time()) < NIGHT_LASTS { today - Days::new(1) } else { today };
            let time = now.format("%H.%M").to_string();
            add(
                format!("bed|{night}|{}", late / NIGHT_EVERY),
                "late",
                words("nudge.bed", &[("time", &time)]),
                None,
            );
        }
    }
    if settings.prayer {
        let times = prayer::times(today, &settings.city);
        for (name, time) in prayer::NAMES.into_iter().zip(times) {
            // Jumat siang tetap disebut Zuhur, karena tidak semua orang salat Jumat.
            let label = words(&format!("prayer.{name}"), &[]);
            let clock = time.format("%H.%M").to_string();
            let values = [("name", label.as_str()), ("time", clock.as_str())];
            if since(now, time) < LATEST {
                add(format!("prayer|{today}|{name}"), "prayer", words("nudge.prayer", &values), None);
            } else if settings.prayer_before > 0 {
                let left = (-since(now, time)).rem_euclid(24 * 60);
                if (1..=i64::from(settings.prayer_before)).contains(&left) {
                    let left = left.to_string();
                    let values = [values[0], values[1], ("minutes", left.as_str())];
                    add(format!("soon|{today}|{name}"), "prayer", words("nudge.prayerSoon", &values), None);
                }
            }
        }
    }
    for one in &settings.reminders {
        let Some(time) = parse(&one.time) else { continue };
        if since(now, time) < LATEST && is_day(&one.days, now) && !one.text.trim().is_empty() {
            let text: String = one.text.trim().chars().take(LONGEST_TEXT).collect();
            add(format!("custom|{}|{}|{today}", one.id, one.time), "custom", text, None);
        }
    }
    if settings.remind_device {
        let hour = now.format("%Y-%m-%d %H");
        if let Some(battery) = device.battery.filter(|left| *left <= LOW_BATTERY) {
            let left = battery.to_string();
            add(format!("battery|{hour}"), "battery", words("nudge.battery", &[("left", &left)]), None);
        }
        let is_crowded = device.memory.is_some_and(|used| used >= FULL_MEMORY);
        memory.crowded = if is_crowded { memory.crowded + 1 } else { 0 };
        // Lonjakan sesaat bukan masalah, jadi harus penuh selama satu menit.
        if memory.crowded >= 6 {
            let used = device.memory.unwrap_or(0).to_string();
            add(format!("memory|{hour}"), "memory", words("nudge.memory", &[("used", &used)]), None);
        }
        if let Some(days) = device.uptime_days.filter(|days| is_here && *days >= LONG_UPTIME_DAYS) {
            let days = days.to_string();
            add(format!("uptime|{today}"), "uptime", words("nudge.uptime", &[("days", &days)]), None);
        }
    }
    found
}

/// Berjalan selama Tokki terbuka.
pub fn watch(app: &AppHandle) {
    let mut memory = Memory::default();
    loop {
        std::thread::sleep(EVERY);
        if let Err(error) = check(app, &mut memory) {
            eprintln!("pengingat gagal diperiksa: {error}");
        }
    }
}

fn check(app: &AppHandle, memory: &mut Memory) -> rusqlite::Result<()> {
    let conn = db::open(&app.state::<AppState>().database)?;
    let settings = settings::load(&conn)?;
    let now = Local::now();
    if settings.mascot_weather
        && let Some(sky) = weather::refresh(&settings.city)
    {
        app.emit(crate::state::MASCOT_CHANGED, ()).ok();
        greet(app, &settings, sky);
    }
    let ready: Vec<Nudge> = {
        let mut waiting = SNOOZED.lock().unwrap();
        let is_ready = |one: &(Instant, Nudge)| one.0 <= Instant::now();
        let ready = waiting.iter().filter(|one| is_ready(one)).map(|one| one.1.clone()).collect();
        waiting.retain(|one| !is_ready(one));
        ready
    };
    ready.into_iter().for_each(|nudge| deliver(app, nudge));
    for one in due(&settings, now, device(), memory) {
        if !first_notice(&conn, &format!("nudge|{}", one.key))? {
            continue;
        }
        let line = || companion::next_line(&settings.language, &settings.mascot_kind, one.kind);
        let text = one.text.clone().or_else(line).unwrap_or_default();
        forget_once(app, &conn, &one.key)?;
        deliver(app, Nudge { kind: one.kind, title: one.title, text });
    }
    Ok(())
}

/// Pengingat sekali pakai dihapus dari daftarnya begitu disampaikan.
fn forget_once(app: &AppHandle, conn: &Connection, key: &str) -> rusqlite::Result<()> {
    let Some(id) = key.strip_prefix("custom|").and_then(|rest| rest.split('|').next()) else { return Ok(()) };
    let mut settings = settings::load(conn)?;
    let before = settings.reminders.len();
    settings.reminders.retain(|one| one.id != id || one.days != "once");
    if settings.reminders.len() < before {
        settings::save(conn, &settings)?;
        app.emit(SETTINGS_CHANGED, ()).ok();
    }
    Ok(())
}

fn deliver(app: &AppHandle, nudge: Nudge) {
    #[cfg(windows)]
    if !crate::tray::wants_web() {
        if !crate::native::mascot::window::call(app, &nudge) {
            notify::send(app, &nudge.title, &nudge.text);
        }
        return;
    }
    app.emit("nudge", &nudge).ok();
    notify::send(app, &nudge.title, &nudge.text);
}

/// Komentar tentang cuaca yang baru berubah. Hanya dari maskot, bukan pemberitahuan.
fn greet(app: &AppHandle, settings: &Settings, sky: weather::Sky) {
    let kind = match sky {
        weather::Sky::Rain => "rain",
        weather::Sky::Storm => "storm",
        weather::Sky::Hot => "hot",
        weather::Sky::Fair => return,
    };
    let Some(text) = companion::next_line(&settings.language, &settings.mascot_kind, kind) else { return };
    #[cfg(windows)]
    if !crate::tray::wants_web() {
        return crate::native::mascot::window::mention(text);
    }
    app.emit("nudge", Nudge { kind, title: String::new(), text }).ok();
}

#[cfg(windows)]
pub fn device() -> Device {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut power = SYSTEM_POWER_STATUS::default();
    let mut memory = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let (has_power, has_memory) =
        unsafe { (GetSystemPowerStatus(&mut power).is_ok(), GlobalMemoryStatusEx(&mut memory).is_ok()) };
    // 255 berarti tidak diketahui, dan 128 berarti tanpa baterai.
    let on_battery = has_power && power.ACLineStatus == 0 && power.BatteryFlag & 128 == 0;
    Device {
        idle: Some(crate::native::mascot::idle_seconds()),
        battery: Some(power.BatteryLifePercent).filter(|left| on_battery && *left <= 100),
        memory: has_memory.then_some(memory.dwMemoryLoad),
        uptime_days: Some(unsafe { GetTickCount64() } / 86_400_000),
    }
}

#[cfg(not(windows))]
pub fn device() -> Device {
    Device::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(day: u32, hour: u32, minute: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2027, 1, day, hour, minute, 0).unwrap()
    }

    fn quiet() -> Settings {
        Settings {
            break_minutes: 0,
            bedtime: String::new(),
            remind_device: false,
            prayer: false,
            language: "id".into(),
            ..Default::default()
        }
    }

    fn kinds(settings: &Settings, now: DateTime<Local>, device: Device) -> Vec<(&'static str, String)> {
        let found = due(settings, now, device, &mut Memory::default());
        found.into_iter().map(|one| (one.kind, one.key)).collect()
    }

    #[test]
    fn a_break_is_due_only_after_working_without_one() {
        let settings = Settings { break_minutes: 30, ..quiet() };
        let mut memory = Memory::default();
        let mut tick = |idle: f32| {
            let device = Device { idle: Some(idle), ..Default::default() };
            !due(&settings, at(1, 10, 0), device, &mut memory).is_empty()
        };
        assert!((0..179).all(|_| !tick(1.0)) && tick(1.0));
        assert!((0..100).all(|_| !tick(1.0)));
        // Tiga menit tanpa menyentuh laptop sudah istirahat, jadi hitungannya diulang.
        assert!(!tick(200.0));
        assert!((0..179).all(|_| !tick(1.0)));
    }

    #[test]
    fn bedtime_returns_every_45_minutes_and_belongs_to_one_night() {
        let settings = Settings { bedtime: "23:00".into(), ..quiet() };
        let here = Device { idle: Some(1.0), ..Default::default() };
        let key = |now| kinds(&settings, now, here).into_iter().map(|one| one.1).next();
        assert_eq!(key(at(5, 22, 59)), None);
        assert_eq!(key(at(5, 23, 0)).unwrap(), "bed|2027-01-05|0");
        assert_eq!(key(at(5, 23, 20)), None);
        assert_eq!(key(at(6, 0, 31)).unwrap(), "bed|2027-01-05|2");
        assert_eq!(key(at(6, 4, 1)), None);
        let away = Device { idle: Some(900.0), ..Default::default() };
        assert!(kinds(&settings, at(5, 23, 0), away).is_empty());
    }

    #[test]
    fn custom_reminders_follow_their_days() {
        let one = |id: &str, days: &str| Reminder {
            id: id.into(),
            text: "Minum obat".into(),
            time: "09:00".into(),
            days: days.into(),
        };
        let broken = Reminder { time: "besok".into(), ..one("rusak", "daily") };
        let reminders = vec![one("a", "daily"), one("b", "workdays"), one("c", "weekend"), broken];
        let settings = Settings { reminders, ..quiet() };
        let ids = |now| {
            let found = kinds(&settings, now, Device::default());
            found.into_iter().map(|(_, key)| key.split('|').nth(1).unwrap().to_owned()).collect::<Vec<_>>()
        };
        // 1 Januari 2027 adalah hari Jumat.
        assert_eq!(ids(at(1, 9, 4)), ["a", "b"]);
        assert_eq!(ids(at(2, 9, 0)), ["a", "c"]);
        assert!(ids(at(1, 9, 10)).is_empty() && ids(at(1, 8, 59)).is_empty());
    }

    #[test]
    fn prayers_are_announced_before_and_on_time() {
        let settings = Settings { prayer: true, prayer_before: 10, city: "Jakarta".into(), ..quiet() };
        let maghrib = prayer::times(at(1, 0, 0).date_naive(), "Jakarta")[3];
        let on = at(1, 0, 0) + chrono::TimeDelta::minutes(prayer::minutes(maghrib));
        let keys =
            |now| kinds(&settings, now, Device::default()).into_iter().map(|one| one.1).collect::<Vec<_>>();
        assert_eq!(keys(on), ["prayer|2027-01-01|maghrib"]);
        assert_eq!(keys(on - chrono::TimeDelta::minutes(5)), ["soon|2027-01-01|maghrib"]);
        assert!(keys(on - chrono::TimeDelta::minutes(11)).is_empty());
        assert!(keys(on + chrono::TimeDelta::minutes(10)).is_empty());
    }

    #[test]
    fn a_tired_laptop_speaks_up() {
        let settings = Settings { remind_device: true, ..quiet() };
        let tired = Device { idle: Some(1.0), battery: Some(9), memory: Some(97), uptime_days: Some(4) };
        let mut memory = Memory::default();
        let mut names = || {
            let found = due(&settings, at(1, 10, 0), tired, &mut memory);
            found.into_iter().map(|one| one.kind).collect::<Vec<_>>()
        };
        assert_eq!(names(), ["battery", "uptime"]);
        (0..4).for_each(|_| drop(names()));
        assert_eq!(names(), ["battery", "memory", "uptime"]);
        let fine = Device { idle: Some(1.0), battery: Some(60), memory: Some(50), uptime_days: Some(1) };
        assert!(kinds(&settings, at(1, 10, 0), fine).is_empty());
    }
}
