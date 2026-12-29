//! Memperkirakan pemakaian sampai akhir hari dan akhir bulan dari kebiasaan pengguna sendiri.
//!
//! Modelnya regresi ridge kecil atas pola jam dan hari, digabung dengan rata-rata sisa hari yang lalu. Ia dilatih
//! ulang di komputer ini setiap kali dipakai. Uji mundurnya ada di `backtest_on_real_usage`.

use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, Days, Local, NaiveDate, TimeZone, Timelike};
use rusqlite::{Connection, Result};
use serde::Serialize;

use super::pricing::Prices;
use super::range::{self, Filter};
use super::summary::{Totals, rows};

/// Kebiasaan yang lebih lama dari ini jarang masih berlaku.
const HISTORY_DAYS: u64 = 75;
const TRAINING_DAYS: usize = 60;
const HABIT_DAYS: usize = 42;
/// Dengan hari lebih sedikit dari ini, tebakannya belum lebih baik dari garis lurus.
const FEWEST_DAYS: usize = 21;
/// Hari yang lebih baru lebih berpengaruh.
const FADE: f64 = 0.95;
const RIDGE: f64 = 2.0;
const FEATURES: usize = 6;
/// Hari yang dipelajari dulu sebelum ketepatannya mulai diukur.
const WARM_UP: usize = 7;
/// Bagian terburuk di setiap sisi yang tidak masuk kisaran.
const TAIL: f64 = 0.08;

type Day = [f64; 24];

/// Kisaran tempat hasilnya jatuh pada sekitar dua dari tiga hari dalam uji mundur.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Forecast {
    pub low: f64,
    pub expected: f64,
    pub high: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forecasts {
    /// `None` selama riwayatnya belum cukup untuk belajar.
    pub tokens_today: Option<Forecast>,
    pub cost_today: Option<Forecast>,
    pub cost_month: Option<f64>,
}

pub fn forecasts(conn: &Connection, prices: &Prices, now: DateTime<Local>) -> Result<Forecasts> {
    let today = now.date_naive();
    let filter = Filter::default();
    let start = range::midnight(today - Days::new(HISTORY_DAYS));
    let mut tokens: BTreeMap<NaiveDate, Day> = BTreeMap::new();
    let mut cost: BTreeMap<NaiveDate, Day> = BTreeMap::new();
    for row in rows(conn, start, i64::MAX, &filter)? {
        let Some(time) = Local.timestamp_millis_opt(row.ts).earliest() else { continue };
        let mut one = Totals::default();
        one.add(&row, prices.find(&row.model, row.ts, row.prompt));
        let (day, hour) = (time.date_naive(), time.hour() as usize);
        tokens.entry(day).or_insert([0.0; 24])[hour] += one.tokens as f64;
        cost.entry(day).or_insert([0.0; 24])[hour] += one.cost;
    }
    let hour = now.hour() as usize;
    let cost_today = predict_day(&series(&cost, today), hour);
    Ok(Forecasts {
        tokens_today: predict_day(&series(&tokens, today), hour),
        cost_today,
        cost_month: cost_today.map(|day| month(&series(&cost, today), day.expected)),
    })
}

/// Hari tanpa pemakaian juga bagian dari kebiasaan, jadi diisi nol. Hari terakhir adalah hari ini.
fn series(found: &BTreeMap<NaiveDate, Day>, today: NaiveDate) -> Vec<(NaiveDate, Day)> {
    let Some(first) = found.keys().next() else { return Vec::new() };
    first
        .iter_days()
        .take_while(|day| *day <= today)
        .map(|day| (day, found.get(&day).copied().unwrap_or([0.0; 24])))
        .collect()
}

fn sum(hours: &[f64]) -> f64 {
    hours.iter().sum()
}

/// Ciri sebuah hari pada jam `hour`, hanya dari yang sudah diketahui saat itu. Ciri ketiga adalah sisa hari
/// menurut kebiasaan.
fn features(days: &[(NaiveDate, Day)], index: usize, hour: usize, scale: f64) -> [f64; FEATURES] {
    let (date, today) = &days[index];
    let past = &days[index.saturating_sub(HABIT_DAYS)..index];
    let mean = |same_weekday: bool| {
        let chosen =
            past.iter().enumerate().filter(|(_, (day, _))| !same_weekday || day.weekday() == date.weekday());
        let (total, weight) = chosen.fold((0.0, 0.0), |(total, weight), (position, (_, hours))| {
            let fade = FADE.powi((past.len() - position) as i32);
            (total + fade * sum(&hours[hour..]), weight + fade)
        });
        (weight > 0.0).then_some(total / weight)
    };
    let habit = mean(false).unwrap_or(0.0);
    let left = (24 - hour) as f64;
    let yesterday = index.checked_sub(1).map_or(0.0, |before| sum(&days[before].1));
    [
        1.0,
        sum(&today[..hour]) / scale,
        sum(&today[hour.saturating_sub(3)..hour]) * left / 6.0 / scale,
        habit / scale,
        mean(true).unwrap_or(habit) / scale,
        yesterday * left / 24.0 / scale,
    ]
}

/// Tebakan total hari terakhir di `days`, saat jam `hour` baru dimulai.
fn predict_day(days: &[(NaiveDate, Day)], hour: usize) -> Option<Forecast> {
    let today = days.len().checked_sub(1)?;
    let used = days[..today].iter().filter(|(_, hours)| sum(hours) > 0.0).count();
    if used < FEWEST_DAYS {
        return None;
    }
    let scale = days[..today].iter().map(|(_, hours)| sum(hours)).sum::<f64>() / used as f64;
    let first = today.saturating_sub(TRAINING_DAYS).max(7);
    let mut samples = Vec::new();
    for index in first..today {
        // Jam di sekitarnya hampir sama perilakunya, jadi ikut dipelajari.
        for near in [hour.saturating_sub(2), hour, (hour + 2).min(23)] {
            let rest = sum(&days[index].1[near..]) / scale;
            samples.push(Sample {
                input: features(days, index, near, scale),
                rest,
                index,
                exact: near == hour,
            });
        }
    }
    let guess = |weights: &[f64; FEATURES], input: &[f64; FEATURES]| {
        let learned: f64 = input.iter().zip(weights).map(|(value, weight)| value * weight).sum();
        (learned.max(0.0) + input[3]) / 2.0
    };
    // Kisarannya diukur dari hari yang belum dipelajari model saat menebaknya. Kesalahan pada hari yang sudah
    // dipelajari selalu tampak terlalu kecil.
    let mut misses = Vec::new();
    for index in (first + WARM_UP).min(today - 1)..today {
        let weights = ridge(&samples, index);
        let asked = samples.iter().filter(|sample| sample.index == index && sample.exact);
        misses.extend(asked.map(|sample| sample.rest - guess(&weights, &sample.input)));
    }
    misses.sort_by(f64::total_cmp);
    let miss = |share: f64| misses[((misses.len() - 1) as f64 * share).round() as usize];
    let weights = ridge(&samples, today);

    // Jam yang sedang berjalan sudah berisi pemakaian, jadi hasilnya tidak boleh lebih kecil dari itu.
    let (done, known) = (sum(&days[today].1[..hour]), sum(&days[today].1));
    let rest = guess(&weights, &features(days, today, hour, scale));
    let total = |rest: f64| (done + rest.max(0.0) * scale).max(known);
    Some(Forecast {
        low: total(rest + miss(TAIL)),
        expected: total(rest),
        high: total(rest + miss(1.0 - TAIL)),
    })
}

/// Biaya yang sudah terjadi, ditambah hari ini, ditambah hari-hari biasa sampai akhir bulan.
fn month(days: &[(NaiveDate, Day)], today: f64) -> f64 {
    let Some(((date, _), past)) = days.split_last() else { return today };
    let done: f64 =
        past.iter().filter(|(day, _)| day.month() == date.month()).map(|(_, hours)| sum(hours)).sum();
    let (total, weight) =
        past.iter().rev().enumerate().fold((0.0, 0.0), |(total, weight), (age, (_, hours))| {
            let fade = FADE.powi(age as i32);
            (total + fade * sum(hours), weight + fade)
        });
    let left = date.iter_days().skip(1).take_while(|day| day.month() == date.month()).count();
    done + today + total / f64::max(weight, 1e-9) * left as f64
}

struct Sample {
    input: [f64; FEATURES],
    rest: f64,
    /// Hari asalnya.
    index: usize,
    /// Tepat pada jam yang ditanyakan.
    exact: bool,
}

/// Kuadrat terkecil berbobot dengan penalti, dari hari sebelum `until`, diselesaikan dengan eliminasi Gauss.
fn ridge(samples: &[Sample], until: usize) -> [f64; FEATURES] {
    let mut table = [[0.0; FEATURES + 1]; FEATURES];
    for sample in samples.iter().filter(|sample| sample.index < until) {
        let weight = FADE.powi((until - sample.index) as i32);
        for row in 0..FEATURES {
            for column in 0..FEATURES {
                table[row][column] += weight * sample.input[row] * sample.input[column];
            }
            table[row][FEATURES] += weight * sample.input[row] * sample.rest;
        }
    }
    for (index, row) in table.iter_mut().enumerate().skip(1) {
        row[index] += RIDGE;
    }
    for pivot in 0..FEATURES {
        let best = (pivot..FEATURES)
            .max_by(|a, b| table[*a][pivot].abs().total_cmp(&table[*b][pivot].abs()))
            .unwrap_or(pivot);
        table.swap(pivot, best);
        let source = table[pivot];
        if source[pivot].abs() < 1e-12 {
            continue;
        }
        for (_, row) in table.iter_mut().enumerate().filter(|(index, _)| *index != pivot) {
            let factor = row[pivot] / source[pivot];
            for (value, from) in row.iter_mut().zip(source).skip(pivot) {
                *value -= factor * from;
            }
        }
    }
    std::array::from_fn(|index| {
        let own = table[index][index];
        if own.abs() < 1e-12 { 0.0 } else { table[index][FEATURES] / own }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kerja jam 9 sampai 17 di hari kerja, libur di akhir pekan.
    fn office(days: u64) -> Vec<(NaiveDate, Day)> {
        let first = NaiveDate::from_ymd_opt(2026, 9, 7).unwrap();
        let day = |date: NaiveDate| {
            let works = date.weekday().num_days_from_monday() < 5;
            (date, std::array::from_fn(|hour| if works && (9..17).contains(&hour) { 100.0 } else { 0.0 }))
        };
        first.iter_days().take(days as usize).map(day).collect()
    }

    #[test]
    fn office_hours_are_not_a_straight_line() {
        // Jumat jam 13: separuh kerja selesai. Garis lurus menebak 738, padahal harinya berakhir di 800.
        let mut days = office(54);
        days.last_mut().unwrap().1[13..].fill(0.0);
        assert_eq!(days.last().unwrap().0.weekday(), chrono::Weekday::Fri);
        let found = predict_day(&days, 13).unwrap();
        assert!((found.expected - 800.0).abs() < 60.0, "{found:?}");
        assert!(found.low <= found.expected && found.expected <= found.high);

        // Sabtu tidak ditebak seramai hari kerja.
        let mut weekend = office(55);
        weekend.last_mut().unwrap().1.fill(0.0);
        assert!(predict_day(&weekend, 9).unwrap().expected < 500.0);
    }

    #[test]
    fn a_short_history_gives_no_guess() {
        assert_eq!(predict_day(&office(20), 12), None);
        assert_eq!(predict_day(&[], 12), None);
    }

    #[test]
    fn the_guess_is_never_below_what_is_already_used() {
        let mut days = office(54);
        days.last_mut().unwrap().1 = [0.0; 24];
        days.last_mut().unwrap().1[22] = 9_000.0;
        assert!(predict_day(&days, 22).unwrap().low >= 9_000.0);
    }

    /// Menebak setiap hari yang sudah lewat hanya dari data sebelumnya, lalu membandingkannya dengan garis lurus:
    /// `TOKKI_SCAN_DB=<database> cargo test backtest -- --ignored --nocapture`
    #[test]
    #[ignore = "membaca pemakaian asli"]
    fn backtest_on_real_usage() {
        let conn = crate::db::open(std::env::var("TOKKI_SCAN_DB").unwrap().as_ref()).unwrap();
        let mut found: BTreeMap<NaiveDate, Day> = BTreeMap::new();
        for row in rows(&conn, 0, i64::MAX, &Filter::default()).unwrap() {
            let time = Local.timestamp_millis_opt(row.ts).unwrap();
            let mut one = Totals::default();
            one.add(&row, None);
            found.entry(time.date_naive()).or_insert([0.0; 24])[time.hour() as usize] += one.tokens as f64;
        }
        let days = series(&found, *found.keys().next_back().unwrap());
        let (mut learned, mut straight, mut inside, mut total, mut count) = (0.0, 0.0, 0, 0.0, 0);
        for index in 1..days.len() - 1 {
            for hour in (6..24).step_by(2) {
                let actual = sum(&days[index].1);
                let mut known = days[index.saturating_sub(HISTORY_DAYS as usize)..=index].to_vec();
                known.last_mut().unwrap().1[hour..].fill(0.0);
                let Some(guess) = predict_day(&known, hour) else { continue };
                learned += (guess.expected - actual).abs();
                straight += (sum(&days[index].1[..hour]) * 24.0 / hour as f64 - actual).abs();
                inside += usize::from((guess.low..=guess.high).contains(&actual));
                total += actual;
                count += 1;
            }
        }
        println!(
            "tebakan {count}: garis lurus {:.1}%, model {:.1}%, hasil di dalam kisaran {:.0}%",
            straight / total * 100.0,
            learned / total * 100.0,
            inside as f64 / count as f64 * 100.0
        );
        assert!(learned < straight);
    }
}
