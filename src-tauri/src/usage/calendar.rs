//! Pemakaian per hari selama satu tahun, untuk kalender di Ringkasan.

use chrono::{DateTime, Datelike, Days, Local};
use rusqlite::{Connection, Result};
use serde::Serialize;

use super::pricing::Prices;
use super::range::{Filter, midnight};
use super::summary::{Totals, rows};

/// Kolom yang tampil, termasuk minggu ini.
const WEEKS: u64 = 53;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Day {
    pub start: i64,
    pub tokens: i64,
    pub cost: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Calendar {
    /// Mulai hari Senin dan berakhir hari ini.
    pub days: Vec<Day>,
    pub active: usize,
    /// Hari beruntun sampai sekarang. Hari ini boleh masih kosong.
    pub streak: usize,
    pub longest: usize,
    /// Letak hari tersibuk di `days`.
    pub busiest: Option<usize>,
}

pub fn build(conn: &Connection, prices: &Prices, now: DateTime<Local>) -> Result<Calendar> {
    let today = now.date_naive();
    let monday = today - Days::new(u64::from(today.weekday().num_days_from_monday()));
    let first = monday - Days::new(7 * (WEEKS - 1));
    let count = (today - first).num_days() as u64 + 1;
    let starts: Vec<i64> = (0..count).map(|index| midnight(first + Days::new(index))).collect();
    let mut totals = vec![Totals::default(); starts.len()];
    for row in rows(conn, starts[0], midnight(today + Days::new(1)), &Filter::default())? {
        let at = starts.partition_point(|start| *start <= row.ts).saturating_sub(1);
        totals[at].add(&row, prices.find(&row.model, row.ts, row.prompt));
    }
    let days = starts.into_iter().zip(totals);
    let days = days.map(|(start, one)| Day { start, tokens: one.tokens, cost: one.cost }).collect();
    Ok(describe(days))
}

fn describe(days: Vec<Day>) -> Calendar {
    let used: Vec<bool> = days.iter().map(|day| day.tokens > 0).collect();
    let run = |days: &[bool]| days.iter().rev().take_while(|used| **used).count();
    let streak = match used.as_slice() {
        [before @ .., false] => run(before),
        all => run(all),
    };
    let busiest = (0..days.len()).filter(|at| used[*at]).max_by_key(|at| days[*at].tokens);
    Calendar {
        active: used.iter().filter(|used| **used).count(),
        streak,
        longest: used.split(|used| !used).map(<[bool]>::len).max().unwrap_or(0),
        busiest,
        days,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};
    use chrono::TimeZone;

    fn streaks(tokens: &[i64]) -> (usize, usize, usize, Option<usize>) {
        let days = tokens.iter().map(|tokens| Day { start: 0, tokens: *tokens, cost: 0.0 }).collect();
        let found = describe(days);
        (found.active, found.streak, found.longest, found.busiest)
    }

    #[test]
    fn an_empty_today_does_not_end_the_streak() {
        assert_eq!(streaks(&[1, 1, 1, 0, 5, 2]), (5, 2, 3, Some(4)));
        assert_eq!(streaks(&[1, 1, 1, 0, 5, 2, 0]), (5, 2, 3, Some(4)));
        assert_eq!(streaks(&[1, 0, 0]), (1, 0, 1, Some(0)));
        assert_eq!(streaks(&[0, 0]), (0, 0, 0, None));
    }

    #[test]
    fn a_year_starts_on_monday_and_ends_today() {
        let conn = db::memory();
        // Hari Kamis.
        let now = Local.with_ymd_and_hms(2026, 12, 31, 13, 0, 0).unwrap();
        let event = |key: &str, ts: i64| UsageEvent {
            key: key.into(),
            tool: "claude",
            ts,
            input: 7,
            ..Default::default()
        };
        let old = now.timestamp_millis() - 400 * 86_400_000;
        db::events::upsert(&conn, &[event("a", now.timestamp_millis()), event("b", old)]).unwrap();
        let found = build(&conn, &Prices::default(), now).unwrap();
        assert_eq!(found.days.len(), 52 * 7 + 4);
        assert_eq!(Local.timestamp_millis_opt(found.days[0].start).unwrap().weekday().to_string(), "Mon");
        assert_eq!((found.days.last().unwrap().tokens, found.active, found.streak), (7, 1, 1));
    }
}
