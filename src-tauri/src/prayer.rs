//! Jadwal salat, dihitung di komputer ini dari letak matahari dengan kriteria Kementerian Agama: Subuh 20 derajat,
//! Isya 18 derajat, Asar bayangan sekali panjang benda, dan ihtiyat dua menit.

use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveTime, Offset, TimeZone, Timelike};

pub const NAMES: [&str; 5] = ["fajr", "dhuhr", "asr", "maghrib", "isha"];
const CAUTION: f64 = 2.0 / 60.0;

/// Nama, lintang, dan bujurnya, urut abjad.
pub const CITIES: [(&str, f64, f64); 44] = [
    ("Ambon", -3.70, 128.18),
    ("Balikpapan", -1.27, 116.83),
    ("Banda Aceh", 5.55, 95.32),
    ("Bandar Lampung", -5.43, 105.26),
    ("Bandung", -6.92, 107.61),
    ("Banjarmasin", -3.32, 114.59),
    ("Batam", 1.13, 104.05),
    ("Bekasi", -6.24, 107.00),
    ("Bengkulu", -3.80, 102.26),
    ("Bogor", -6.60, 106.80),
    ("Cirebon", -6.73, 108.55),
    ("Denpasar", -8.65, 115.22),
    ("Depok", -6.40, 106.82),
    ("Gorontalo", 0.54, 123.06),
    ("Jakarta", -6.17, 106.82),
    ("Jambi", -1.61, 103.61),
    ("Jayapura", -2.54, 140.70),
    ("Kendari", -3.99, 122.51),
    ("Kuala Lumpur", 3.15, 101.69),
    ("Kupang", -10.17, 123.61),
    ("Makassar", -5.15, 119.43),
    ("Malang", -7.98, 112.63),
    ("Mamuju", -2.68, 118.89),
    ("Manado", 1.47, 124.84),
    ("Manokwari", -0.86, 134.06),
    ("Mataram", -8.58, 116.12),
    ("Medan", 3.59, 98.67),
    ("Padang", -0.95, 100.35),
    ("Palangka Raya", -2.21, 113.92),
    ("Palembang", -2.99, 104.76),
    ("Palu", -0.90, 119.87),
    ("Pangkalpinang", -2.13, 106.11),
    ("Pekanbaru", 0.51, 101.45),
    ("Pontianak", -0.03, 109.34),
    ("Samarinda", -0.50, 117.15),
    ("Semarang", -6.97, 110.42),
    ("Serang", -6.12, 106.15),
    ("Singapura", 1.35, 103.82),
    ("Surabaya", -7.26, 112.75),
    ("Surakarta", -7.57, 110.83),
    ("Tangerang", -6.18, 106.63),
    ("Tanjungpinang", 0.92, 104.45),
    ("Ternate", 0.79, 127.38),
    ("Yogyakarta", -7.80, 110.37),
];

/// Kota yang tidak dikenal dianggap Jakarta.
pub fn place(city: &str) -> (f64, f64) {
    let known = CITIES.iter().find(|(name, ..)| *name == city);
    known.map_or((-6.17, 106.82), |(_, latitude, longitude)| (*latitude, *longitude))
}

fn sun(day: NaiveDate) -> (f64, f64) {
    // Hari sejak 1 Januari 2000 pukul 12.
    let days = f64::from(day.num_days_from_ce() - 730_120) - 0.5;
    let turn = |angle: f64| angle.rem_euclid(360.0).to_radians();
    let anomaly = turn(357.529 + 0.985_600_28 * days);
    let mean = (280.459 + 0.985_647_36 * days).rem_euclid(360.0);
    let along = turn(mean + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin());
    let tilt = (23.439 - 0.000_000_36 * days).to_radians();
    let ascension = (tilt.cos() * along.sin()).atan2(along.cos()).to_degrees().rem_euclid(360.0);
    // Selisihnya bisa melompati satu putaran di sekitar ekuinoks.
    let equation = (mean - ascension + 180.0).rem_euclid(360.0) - 180.0;
    ((tilt.sin() * along.sin()).asin(), equation / 15.0)
}

/// Lima waktu salat dalam jam, menurut selisih zona waktu `offset` dalam jam.
fn hours(day: NaiveDate, (latitude, longitude): (f64, f64), offset: f64) -> [f64; 5] {
    let (lean, equation) = sun(day);
    let latitude = latitude.to_radians();
    let noon = 12.0 + offset - longitude / 15.0 - equation;
    // Jam sejak tengah hari sampai matahari setinggi `height` derajat.
    let until = |height: f64| {
        let share = (height.to_radians().sin() - latitude.sin() * lean.sin()) / (latitude.cos() * lean.cos());
        share.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
    };
    let shade = 1.0 / (1.0 + (latitude - lean).abs().tan());
    let times = [
        noon - until(-20.0),
        noon,
        noon + until(shade.atan().to_degrees()),
        noon + until(-0.833),
        noon + until(-18.0),
    ];
    times.map(|time| time + CAUTION)
}

/// Lima waktu salat pada hari itu, dibulatkan ke menit berikutnya.
pub fn times(day: NaiveDate, city: &str) -> [NaiveTime; 5] {
    let noon = Local.from_local_datetime(&day.and_hms_opt(12, 0, 0).unwrap_or_default()).earliest();
    let offset =
        noon.map_or(7.0, |at: DateTime<Local>| f64::from(at.offset().fix().local_minus_utc()) / 3600.0);
    hours(day, place(city), offset).map(clock)
}

fn clock(hours: f64) -> NaiveTime {
    let minutes = (hours * 60.0).ceil().rem_euclid(1440.0) as u32;
    NaiveTime::from_hms_opt(minutes / 60, minutes % 60, 0).unwrap_or_default()
}

pub fn minutes(time: NaiveTime) -> i64 {
    i64::from(time.hour() * 60 + time.minute())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jadwal Kemenag dari api.myquran.com, diambil 1 Januari 2027.
    #[test]
    fn it_agrees_with_the_ministry_within_two_minutes() {
        let known = [
            ((2027, 1, 1), ["04:19", "11:59", "15:25", "18:13", "19:29"]),
            ((2026, 6, 21), ["04:40", "11:58", "15:19", "17:51", "19:05"]),
        ];
        for ((year, month, day), expected) in known {
            let day = NaiveDate::from_ymd_opt(year, month, day).unwrap();
            let found = hours(day, place("Jakarta"), 7.0).map(clock);
            for (index, text) in expected.into_iter().enumerate() {
                let wanted = NaiveTime::parse_from_str(text, "%H:%M").unwrap();
                let far = (minutes(found[index]) - minutes(wanted)).abs();
                assert!(far <= 2, "{} {}: {} bukan {text}", day, NAMES[index], found[index]);
            }
        }
    }
}
