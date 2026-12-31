//! Teks antarmuka serta penulisan angka dan waktu, sama dengan versi web di `src/i18n` dan `src/lib/format.ts`.

use std::collections::HashMap;
use std::sync::OnceLock;

use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

const MINUTE: i64 = 60_000;
type Table = HashMap<String, String>;

fn table(english: bool) -> &'static Table {
    static TABLES: [OnceLock<Table>; 2] = [const { OnceLock::new() }; 2];
    const TEXTS: [&str; 2] =
        [include_str!("../../../src/i18n/id.json"), include_str!("../../../src/i18n/en.json")];
    let index = usize::from(english);
    TABLES[index].get_or_init(|| serde_json::from_str(TEXTS[index]).expect("kamus berbentuk JSON"))
}

#[derive(Clone, Copy)]
pub struct Words {
    table: &'static Table,
    pub english: bool,
}

impl Words {
    pub fn new(language: &str) -> Self {
        let english = language == "en";
        Self { table: table(english), english }
    }

    pub fn has(&self, key: &str) -> bool {
        self.table.contains_key(key)
    }

    pub fn t(&self, key: &str) -> &'static str {
        debug_assert!(self.has(key), "teks {key} tidak ada");
        self.table.get(key).map_or("", String::as_str)
    }

    /// Mengisi `{nama}` di dalam teks.
    pub fn fill(&self, key: &str, values: &[(&str, &str)]) -> String {
        values
            .iter()
            .fold(self.t(key).to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
    }

    fn separators(&self) -> (char, char) {
        if self.english { (',', '.') } else { ('.', ',') }
    }

    pub fn number(&self, value: i64) -> String {
        let digits = value.unsigned_abs().to_string();
        let mut text = String::new();
        if value < 0 {
            text.push('-');
        }
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                text.push(self.separators().0);
            }
            text.push(digit);
        }
        text
    }

    pub fn compact(&self, value: i64) -> String {
        crate::glance::compact(value, if self.english { "en" } else { "id" })
    }

    /// Angka dengan paling banyak `places` desimal, tanpa nol di belakang.
    fn decimal(&self, value: f64, places: usize) -> String {
        let text = format!("{value:.places$}");
        let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
        if self.english { text.to_owned() } else { text.replace('.', ",") }
    }

    pub fn percent(&self, share: f64) -> String {
        if share > 0.0 && share < 0.0005 {
            return format!("<{}%", self.decimal(0.1, 1));
        }
        format!("{}%", self.decimal(share * 100.0, 1))
    }

    pub fn whole_percent(&self, share: f64) -> String {
        format!("{:.0}%", (share * 100.0).round())
    }

    /// Harga per satu juta token, tanpa membuang pecahan kecilnya.
    pub fn rate(&self, value: f64) -> String {
        format!("${}", self.decimal(value, 4))
    }

    pub fn money(&self, value: f64) -> String {
        let cents = (value.abs() * 100.0).round() as i64;
        let sign = if value < 0.0 && cents > 0 { "-" } else { "" };
        let unit = if self.english { "$" } else { "US$" };
        format!("{sign}{unit}{}{}{:02}", self.number(cents / 100), self.separators().1, cents % 100)
    }

    /// Lebih pendek, untuk sumbu grafik.
    pub fn money_axis(&self, value: f64) -> String {
        if value > 0.0 && value < 5.0 {
            return self.money(value);
        }
        format!("{}{}", if self.english { "$" } else { "US$" }, self.number(value.round() as i64))
    }

    pub fn bytes(&self, value: u64) -> String {
        let gigabytes = value as f64 / 1e9;
        if gigabytes < 1.0 {
            return format!("{} MB", self.number((value as f64 / 1e6).round() as i64));
        }
        let places = 2usize.saturating_sub(gigabytes.log10().floor() as usize);
        format!("{} GB", self.decimal(gigabytes, places))
    }

    fn weekday_name(&self, time: DateTime<Local>) -> &'static str {
        const NAMES: [[&str; 7]; 2] = [
            ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"],
            ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"],
        ];
        NAMES[usize::from(self.english)][time.weekday().num_days_from_monday() as usize]
    }

    fn month_name(&self, time: DateTime<Local>) -> &'static str {
        self.month(time.month0() as usize)
    }

    /// Nama bulan, mulai dari nol.
    pub fn month(&self, index: usize) -> &'static str {
        const NAMES: [[&str; 12]; 2] = [
            [
                "Januari",
                "Februari",
                "Maret",
                "April",
                "Mei",
                "Juni",
                "Juli",
                "Agustus",
                "September",
                "Oktober",
                "November",
                "Desember",
            ],
            [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
        ];
        NAMES[usize::from(self.english)][index]
    }

    pub fn weekday_short(&self, time: i64) -> &'static str {
        &self.weekday_name(at(time))[..3]
    }

    /// Misalnya `29 Des`.
    pub fn day(&self, time: i64) -> String {
        let time = at(time);
        let month = &self.month_name(time)[..3];
        if self.english { format!("{month} {}", time.day()) } else { format!("{} {month}", time.day()) }
    }

    /// Misalnya `Selasa, 29 Desember`.
    pub fn weekday(&self, time: i64) -> String {
        let time = at(time);
        let (name, month) = (self.weekday_name(time), self.month_name(time));
        if self.english {
            format!("{name}, {month} {}", time.day())
        } else {
            format!("{name}, {} {month}", time.day())
        }
    }

    pub fn time(&self, time: i64) -> String {
        let time = at(time);
        if self.english {
            let (afternoon, hour) = time.hour12();
            format!("{hour:02}:{:02} {}", time.minute(), if afternoon { "PM" } else { "AM" })
        } else {
            format!("{:02}.{:02}", time.hour(), time.minute())
        }
    }

    /// Misalnya `Selasa 13.00`.
    pub fn hour_of_week(&self, time: i64) -> String {
        format!("{} {}", self.weekday_name(at(time)), self.time(time))
    }

    pub fn date_time(&self, time: i64) -> String {
        format!("{}, {}, {}", self.weekday_short(time), self.day(time), self.time(time))
    }

    pub fn relative(&self, time: i64, now: i64) -> String {
        let round = |value: i64, unit: i64| (value as f64 / unit as f64 + 0.5).floor() as i64;
        let minutes = round(time - now, MINUTE);
        if minutes.abs() < 60 {
            return self.distance(minutes, ["menit", "minute"], &[(0, ["menit ini", "this minute"])]);
        }
        if minutes.abs() < 48 * 60 {
            return self.distance(round(minutes, 60), ["jam", "hour"], &[]);
        }
        let near = [(2, ["lusa", ""]), (-2, ["kemarin dulu", ""])];
        self.distance(round(minutes, 1440), ["hari", "day"], &near)
    }

    fn distance(&self, count: i64, unit: [&str; 2], named: &[(i64, [&str; 2])]) -> String {
        let language = usize::from(self.english);
        if let Some((_, names)) =
            named.iter().find(|(value, names)| *value == count && !names[language].is_empty())
        {
            return names[language].to_owned();
        }
        let (size, unit) = (count.abs(), unit[language]);
        match (self.english, count < 0) {
            (false, true) => format!("{size} {unit} yang lalu"),
            (false, false) => format!("dalam {size} {unit}"),
            (true, past) => {
                let plural = if size == 1 { "" } else { "s" };
                if past { format!("{size} {unit}{plural} ago") } else { format!("in {size} {unit}{plural}") }
            }
        }
    }
}

fn at(time: i64) -> DateTime<Local> {
    Local.timestamp_millis_opt(time).earliest().unwrap_or_default()
}

/// Tanggal setempat dalam bentuk `YYYY-MM-DD`.
pub fn iso_day(time: i64) -> String {
    at(time).date_naive().to_string()
}

pub fn folder_name(path: &str) -> &str {
    path.split(['\\', '/']).rfind(|part| !part.is_empty()).unwrap_or(path)
}

pub fn mask_email(email: &str) -> String {
    // Nama kunci API ditulis pengguna sendiri, bukan alamat email.
    let Some((name, domain)) = email.split_once('@') else { return email.to_owned() };
    let letters: Vec<char> = name.chars().collect();
    let part = |range: &[char]| range.iter().collect::<String>();
    // Dua huruf di kedua ujung cukup untuk membedakan akun yang mirip.
    if letters.len() > 5 {
        format!("{}•••{}@{domain}", part(&letters[..2]), part(&letters[letters.len() - 2..]))
    } else {
        format!("{}•••@{domain}", part(&letters[..letters.len().min(1)]))
    }
}

/// Mencocokkan setiap kata, tanpa peduli huruf besar dan urutannya.
pub fn matches(query: &str, texts: &[&str]) -> bool {
    let text = texts.join(" ").to_lowercase();
    query.to_lowercase().split_whitespace().all(|word| text.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hasil yang diharapkan diambil dari `Intl` di versi web.
    #[test]
    fn writes_numbers_and_times_like_the_web_version() {
        let time = Local.with_ymd_and_hms(2026, 12, 29, 14, 5, 0).unwrap().timestamp_millis();
        let (hour, day) = (60 * MINUTE, 24 * 60 * MINUTE);
        let all = |language: &str| {
            let words = Words::new(language);
            let ago = |shift: i64| words.relative(time + shift, time);
            [
                words.number(1_234_567),
                words.compact(19_700_000_000),
                words.percent(0.1234),
                words.percent(1.0),
                words.percent(0.0001),
                words.whole_percent(0.42),
                words.money(1234.5),
                words.money(-1.0),
                words.money_axis(2.5),
                words.money_axis(1500.0),
                words.day(time),
                words.weekday(time),
                words.hour_of_week(time),
                words.time(time - 14 * hour),
                words.time(time - 2 * hour),
                words.date_time(time),
                words.bytes(3_210_000_000),
                words.bytes(12_000_000),
                ago(0),
                ago(-MINUTE),
                ago(5 * MINUTE),
                ago(-hour),
                ago(3 * hour),
                ago(-2 * day),
                ago(2 * day),
                ago(-3 * day),
            ]
            .join("|")
        };
        assert_eq!(
            all("id"),
            "1.234.567|19,7B|12,3%|100%|<0,1%|42%|US$1.234,50|-US$1,00|US$2,50|US$1.500|29 Des|Selasa, 29 Desember|\
             Selasa 14.05|00.05|12.05|Sel, 29 Des, 14.05|3,21 GB|12 MB|menit ini|1 menit yang lalu|dalam 5 menit|\
             1 jam yang lalu|dalam 3 jam|kemarin dulu|lusa|3 hari yang lalu"
        );
        assert_eq!(
            all("en"),
            "1,234,567|19.7B|12.3%|100%|<0.1%|42%|$1,234.50|-$1.00|$2.50|$1,500|Dec 29|Tuesday, December 29|\
             Tuesday 02:05 PM|12:05 AM|12:05 PM|Tue, Dec 29, 02:05 PM|3.21 GB|12 MB|this minute|1 minute ago|\
             in 5 minutes|1 hour ago|in 3 hours|2 days ago|in 2 days|3 days ago"
        );
    }

    #[test]
    fn hides_emails_and_shortens_folders() {
        assert_eq!(mask_email("nama@contoh.id"), "n•••@contoh.id");
        assert_eq!(mask_email("namapanjang@contoh.id"), "na•••ng@contoh.id");
        assert_eq!(mask_email("kerja"), "kerja");
        assert_eq!(folder_name("C:\\Users\\a\\Projects\\Tokki"), "Tokki");
        assert!(matches("tok  KERJA", &["C:/kerja/Tokki", "Codex"]) && !matches("tok x", &["Tokki"]));
    }
}
