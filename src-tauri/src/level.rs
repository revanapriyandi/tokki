//! Level maskot. Pengalamannya dari hari aktif dan sesi, bukan dari token, supaya boros tidak menguntungkan.

use chrono::{Local, Timelike};
use rusqlite::{Connection, Result};
use serde::Serialize;

use crate::db::settings::Settings;
use crate::weather::{self, Sky};

const DAY: i64 = 10;
const SESSION: i64 = 3;
/// Sesi lebih dari ini dalam sehari tidak menambah apa pun.
const MOST_SESSIONS: i64 = 5;

/// Yang bisa dipakai maskot, dan level terbukanya. `spin` adalah gerakan, bukan benda.
pub const REWARDS: [(&str, i64); 5] =
    [("ribbon", 2), ("party", 4), ("spin", 6), ("scholar", 8), ("crown", 12)];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub level: i64,
    pub points: i64,
    /// Pengalaman di awal level ini dan di awal level berikutnya.
    pub from: i64,
    pub to: i64,
}

const fn start(level: i64) -> i64 {
    25 * (level - 1) * level
}

impl Level {
    fn of(points: i64) -> Self {
        let mut level = 1;
        while start(level + 1) <= points {
            level += 1;
        }
        Self { level, points, from: start(level), to: start(level + 1) }
    }

    pub fn has(&self, reward: &str) -> bool {
        REWARDS.iter().any(|(name, level)| *name == reward && *level <= self.level)
    }
}

/// Yang dipakai maskot sekarang: aksesori pilihan pengguna selama levelnya sampai, atau topi yang sesuai jam dan
/// cuacanya, ditambah payung saat hujan.
pub fn worn(settings: &Settings, level: Level, sky: Option<Sky>, hour: u32) -> Vec<&str> {
    let wanted = settings.mascot_wear.as_str();
    let is_night = settings.mascot_hours && !(5..22).contains(&hour);
    let hat = match sky {
        _ if level.has(wanted) && wanted != "spin" => Some(wanted),
        Some(Sky::Hot) => Some("farmer"),
        _ if is_night => Some("nightcap"),
        _ => None,
    };
    let umbrella = matches!(sky, Some(Sky::Rain | Sky::Storm)).then_some("umbrella");
    hat.into_iter().chain(umbrella).collect()
}

/// `worn` untuk saat ini.
pub fn worn_now(settings: &Settings, level: Level) -> Vec<&str> {
    let sky = if settings.mascot_weather { weather::now(&settings.city) } else { None };
    worn(settings, level, sky, Local::now().hour())
}

pub fn read(conn: &Connection) -> Result<Level> {
    let sql = "SELECT count(DISTINCT CASE WHEN session <> '' THEN tool || '/' || session END) FROM events
               GROUP BY date(ts / 1000, 'unixepoch', 'localtime')";
    let mut statement = conn.prepare(sql)?;
    let days = statement.query_map([], |row| row.get::<_, i64>(0))?;
    let points = days.map(|count| Ok(DAY + SESSION * count?.min(MOST_SESSIONS))).sum::<Result<i64>>()?;
    Ok(Level::of(points))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn days_and_sessions_count_but_tokens_do_not() {
        let conn = db::memory();
        let event = |day: i64, session: i64, input| UsageEvent {
            key: format!("{day}-{session}"),
            tool: "pi",
            session: session.to_string(),
            ts: (day * 24 + 12) * 3_600_000,
            input,
            ..Default::default()
        };
        assert_eq!(read(&conn).unwrap(), Level { level: 1, points: 0, from: 0, to: 50 });
        db::events::upsert(&conn, &[event(1, 0, 9_000_000)]).unwrap();
        db::events::upsert(&conn, &(0..9).map(|one| event(2, one, 1)).collect::<Vec<_>>()).unwrap();
        assert_eq!(read(&conn).unwrap().points, 13 + 25);
    }

    #[test]
    fn the_users_choice_wins_over_the_hour_but_not_over_rain() {
        let level = Level::of(150);
        let plain = Settings::default();
        let chosen = Settings { mascot_wear: "ribbon".into(), ..Default::default() };
        let locked = Settings { mascot_wear: "crown".into(), ..Default::default() };
        assert_eq!(worn(&plain, level, None, 23), ["nightcap"]);
        assert!(worn(&plain, level, Some(Sky::Fair), 12).is_empty());
        assert_eq!(worn(&plain, level, Some(Sky::Hot), 12), ["farmer"]);
        assert_eq!(worn(&plain, level, Some(Sky::Rain), 2), ["nightcap", "umbrella"]);
        assert_eq!(worn(&chosen, level, Some(Sky::Storm), 23), ["ribbon", "umbrella"]);
        assert_eq!(worn(&locked, level, None, 1), ["nightcap"]);
    }

    #[test]
    fn rewards_open_at_their_level() {
        let [before, after] = [49, 50].map(Level::of);
        assert_eq!((before.level, after.level, after.from, after.to), (1, 2, 50, 150));
        assert!(!before.has("ribbon") && after.has("ribbon") && !after.has("crown") && !after.has("asing"));
    }
}
