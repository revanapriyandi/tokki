//! Kilas balik satu tahun: angka besar, irama kerja, dan yang paling sering dipakai.

use std::collections::HashMap;

use chrono::{DateTime, Datelike, Days, Local, NaiveDate, TimeZone, Timelike};
use rusqlite::{Connection, Result, params};
use serde::Serialize;

use super::pricing::Prices;
use super::range::{Filter, midnight};
use super::summary::{Totals, rows};

/// Model dan proyek yang disebut.
const MOST: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rank {
    pub name: String,
    /// Alat yang paling banyak memakainya.
    pub tool: String,
    pub tokens: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recap {
    pub year: i32,
    pub totals: Totals,
    pub sessions: i64,
    /// Hari pertama yang tercatat di tahun itu.
    pub first_day: i64,
    pub active: usize,
    pub longest: usize,
    pub busiest_day: i64,
    pub busiest_tokens: i64,
    pub months: [i64; 12],
    pub hours: [i64; 24],
    pub tools: Vec<Rank>,
    pub models: Vec<Rank>,
    pub projects: Vec<Rank>,
}

/// Sepanjang Januari yang dikenang masih tahun sebelumnya, selama ada catatannya.
pub fn build(conn: &Connection, prices: &Prices, now: DateTime<Local>) -> Result<Option<Recap>> {
    let this = now.year();
    let years = if now.month() == 1 { [this - 1, this] } else { [this, this - 1] };
    for year in years {
        if let Some(found) = of_year(conn, prices, year)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn of_year(conn: &Connection, prices: &Prices, year: i32) -> Result<Option<Recap>> {
    let first = |year| NaiveDate::from_ymd_opt(year, 1, 1).map_or(0, midnight);
    let (start, end) = (first(year), first(year + 1));
    let mut recap = Recap { year, ..Default::default() };
    let mut days: HashMap<NaiveDate, i64> = HashMap::new();
    let mut groups: [HashMap<String, HashMap<String, i64>>; 3] = Default::default();
    for row in rows(conn, start, end, &Filter::default())? {
        let Some(at) = Local.timestamp_millis_opt(row.ts).single() else { continue };
        let tokens = row.tokens();
        recap.totals.add(&row, prices.find(&row.model, row.ts, row.prompt));
        recap.months[at.month0() as usize] += tokens;
        recap.hours[at.hour() as usize] += tokens;
        *days.entry(at.date_naive()).or_default() += tokens;
        for (group, name) in groups.iter_mut().zip([&row.tool, &row.model, &row.project]) {
            *group.entry(name.clone()).or_default().entry(row.tool.clone()).or_default() += tokens;
        }
    }
    days.retain(|_, tokens| *tokens > 0);
    let Some((busiest, most)) = days.iter().max_by_key(|(day, tokens)| (**tokens, **day)) else {
        return Ok(None);
    };
    (recap.busiest_day, recap.busiest_tokens) = (midnight(*busiest), *most);
    recap.first_day = days.keys().min().map_or(0, |day| midnight(*day));
    recap.active = days.len();
    recap.longest = days
        .keys()
        .filter(|day| !days.contains_key(&(**day - Days::new(1))))
        .map(|day| (0..).take_while(|step| days.contains_key(&(*day + Days::new(*step)))).count())
        .max()
        .unwrap_or(0);
    let sql = "SELECT count(DISTINCT tool || '/' || session) FROM events WHERE ts >= ?1 AND ts < ?2 AND session <> ''";
    recap.sessions = conn.query_row(sql, params![start, end], |row| row.get(0))?;
    // Pemakaian tanpa folder bukan proyek.
    groups[2].remove("");
    [recap.tools, recap.models, recap.projects] = groups.map(ranked);
    Ok(Some(recap))
}

fn ranked(group: HashMap<String, HashMap<String, i64>>) -> Vec<Rank> {
    let rank = |(name, tools): (String, HashMap<String, i64>)| {
        let tokens = tools.values().sum();
        let tool = tools.into_iter().max_by_key(|(_, tokens)| *tokens).map_or(String::new(), |one| one.0);
        Rank { name, tool, tokens }
    };
    let mut found: Vec<Rank> = group.into_iter().map(rank).filter(|one| one.tokens > 0).collect();
    found.sort_by(|a, b| b.tokens.cmp(&a.tokens).then_with(|| a.name.cmp(&b.name)));
    found.truncate(MOST);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn january_still_remembers_the_year_before() {
        let conn = db::memory();
        let at = |year, month, day, hour| Local.with_ymd_and_hms(year, month, day, hour, 5, 0).unwrap();
        let event = |key: &str, time: DateTime<Local>, project: &str, input| UsageEvent {
            key: key.into(),
            tool: "claude",
            model: "m".into(),
            session: key.into(),
            project: project.into(),
            ts: time.timestamp_millis(),
            input,
            ..Default::default()
        };
        let all = [
            event("a", at(2026, 12, 30, 23), "p", 5),
            event("b", at(2026, 12, 31, 23), "q", 9),
            event("c", at(2026, 3, 1, 8), "", 2),
            event("d", at(2027, 1, 1, 0), "p", 100),
        ];
        db::events::upsert(&conn, &all).unwrap();
        let found = |now| build(&conn, &Prices::default(), now).unwrap().unwrap();
        let old = found(at(2027, 1, 9, 9));
        assert_eq!((old.year, old.totals.tokens, old.sessions), (2026, 16, 3));
        assert_eq!((old.active, old.longest, old.busiest_tokens), (3, 2, 9));
        assert_eq!((old.months[11], old.months[2], old.hours[23]), (14, 2, 14));
        assert_eq!(old.projects.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), ["q", "p"]);
        assert_eq!(found(at(2027, 2, 1, 9)).year, 2027);
        assert!(build(&db::memory(), &Prices::default(), at(2027, 1, 9, 9)).unwrap().is_none());
    }
}
