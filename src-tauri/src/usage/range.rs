//! Rentang waktu dan pembagian grafik menurut jam atau tanggal setempat.

use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveTime, TimeDelta, TimeZone, Timelike};
use serde::Deserialize;

pub const HOUR_MS: i64 = 3_600_000;

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Filter {
    /// Jumlah hari: 1 berarti 24 jam terakhir.
    pub days: u64,
    /// Satu tanggal `YYYY-MM-DD` untuk melihat rincian per jam.
    pub day: Option<NaiveDate>,
    pub tool: Option<String>,
    pub project: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Range {
    pub start: i64,
    pub end: i64,
    pub previous_start: i64,
    /// Awal setiap batang grafik, urut naik.
    pub buckets: Vec<i64>,
    pub hourly: bool,
}

pub fn resolve(filter: &Filter, now: DateTime<Local>) -> Range {
    if let Some(day) = filter.day {
        let (start, end) = (midnight(day), midnight(day + Days::new(1)));
        return Range {
            start,
            end,
            previous_start: midnight(day - Days::new(1)),
            buckets: (start..end).step_by(HOUR_MS as usize).collect(),
            hourly: true,
        };
    }
    let end = now.timestamp_millis() + 1;
    if filter.days <= 1 {
        let hour = now.with_minute(0).and_then(|t| t.with_second(0)).and_then(|t| t.with_nanosecond(0));
        let last = hour.unwrap_or(now).timestamp_millis();
        let start = last - 23 * HOUR_MS;
        return Range {
            start,
            end,
            previous_start: start - (end - start),
            buckets: (0..24).map(|index| start + index * HOUR_MS).collect(),
            hourly: true,
        };
    }
    let days = filter.days.min(366);
    let first = now.date_naive() - Days::new(days - 1);
    let start = midnight(first);
    Range {
        start,
        end,
        // Periode pembanding sama panjang sampai jam yang sama, jadi hari ini tidak terlihat turun.
        previous_start: start - days as i64 * 24 * HOUR_MS,
        buckets: (0..days).map(|index| midnight(first + Days::new(index))).collect(),
        hourly: false,
    }
}

/// Minggu terlama yang bisa dibuka di laporan.
pub const OLDEST_WEEK: u64 = 12;

/// Minggu penuh mulai Senin. `ago` 1 berarti minggu lalu.
pub fn week(ago: u64, now: DateTime<Local>) -> Range {
    let today = now.date_naive();
    let monday = today - Days::new(u64::from(today.weekday().num_days_from_monday()));
    let first = monday - Days::new(7 * ago.clamp(1, OLDEST_WEEK));
    Range {
        start: midnight(first),
        end: midnight(first + Days::new(7)),
        previous_start: midnight(first - Days::new(7)),
        buckets: (0..7).map(|index| midnight(first + Days::new(index))).collect(),
        hourly: false,
    }
}

impl Range {
    pub fn previous_end(&self) -> i64 {
        self.previous_start + (self.end - self.start)
    }

    pub fn bucket_of(&self, ts: i64) -> usize {
        self.buckets.partition_point(|start| *start <= ts).saturating_sub(1)
    }
}

/// Awal bulan berjalan menurut waktu setempat.
pub fn month_start(now: DateTime<Local>) -> i64 {
    midnight(now.date_naive().with_day(1).unwrap_or_default())
}

/// Zona dengan pergantian jam bisa melewati tengah malam, jadi jam valid pertama yang dipakai.
pub fn midnight(day: NaiveDate) -> i64 {
    let start = day.and_time(NaiveTime::MIN);
    (0..4)
        .find_map(|hour| Local.from_local_datetime(&(start + TimeDelta::hours(hour))).earliest())
        .map_or(0, |time| time.timestamp_millis())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_days_end_today() {
        let now = Local.with_ymd_and_hms(2026, 12, 28, 13, 45, 0).unwrap();
        let range = resolve(&Filter { days: 7, ..Default::default() }, now);
        assert_eq!(range.buckets.len(), 7);
        assert_eq!(range.bucket_of(now.timestamp_millis()), 6);
        assert_eq!(range.bucket_of(range.start), 0);
        assert!(range.previous_end() <= range.start);
    }

    #[test]
    fn a_week_runs_from_monday_to_sunday() {
        // 28 Desember 2026 adalah hari Senin, jadi minggu lalu baru saja selesai.
        for day in [28, 31] {
            let now = Local.with_ymd_and_hms(2026, 12, day, 0, 5, 0).unwrap();
            let range = week(1, now);
            assert_eq!(range.start, midnight(NaiveDate::from_ymd_opt(2026, 12, 21).unwrap()));
            assert_eq!(range.end, midnight(NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()));
            assert_eq!((range.buckets.len(), range.previous_end()), (7, range.start));
        }
    }

    #[test]
    fn past_day_is_split_by_hour() {
        let now = Local.with_ymd_and_hms(2026, 12, 28, 13, 45, 0).unwrap();
        let range = resolve(&Filter { days: 1, ..Default::default() }, now);
        assert_eq!((range.buckets.len(), range.hourly), (24, true));
        assert_eq!(range.bucket_of(now.timestamp_millis()), 23);
    }
}
