//! Menghitung semua angka dashboard dari satu kueri, sehingga setiap bagian selalu sejalan.

use std::collections::BTreeMap;

use chrono::{Datelike, Local, TimeZone, Timelike};
use rusqlite::{Connection, Result, params};
use serde::Serialize;

use super::pricing::{LONG_PROMPTS, Price, Prices};
use super::range::{self, Filter, Range};
use super::timeline::{self, Timeline};

/// Sesi teratas yang dikirim ke antarmuka.
const TOP_SESSIONS: usize = 50;

/// Semua zona waktu sejajar dengan kelipatan 15 menit.
const SLOT_MS: i64 = 900_000;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub tokens: i64,
    pub input: i64,
    pub cache_read: i64,
    pub cache_write: i64,
    pub output: i64,
    pub thinking: i64,
    pub requests: i64,
    pub cost: f64,
    /// Selisih dibanding membayar seluruh input tanpa cache.
    pub savings: f64,
    pub unpriced_tokens: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub name: String,
    pub tool: String,
    #[serde(flatten)]
    pub totals: Totals,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolGroup {
    pub tool: String,
    pub sessions: i64,
    #[serde(flatten)]
    pub totals: Totals,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub tool: String,
    pub project: String,
    pub started_at: i64,
    #[serde(flatten)]
    pub totals: Totals,
}

/// Token dan biaya untuk satu jam pada satu hari dalam seminggu.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Hour {
    pub tokens: i64,
    pub cost: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bucket {
    pub start: i64,
    pub tools: BTreeMap<String, Totals>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub hourly: bool,
    pub sessions: i64,
    pub totals: Totals,
    pub previous: Totals,
    pub tools: Vec<ToolGroup>,
    pub buckets: Vec<Bucket>,
    pub models: Vec<Group>,
    pub projects: Vec<Group>,
    pub top_sessions: Vec<Session>,
    /// Tujuh hari mulai Senin, masing-masing 24 jam waktu setempat.
    pub activity: Vec<[Hour; 24]>,
    /// Semua proyek dalam rentang ini, untuk pilihan filter.
    pub project_options: Vec<String>,
    /// Semua model dalam rentang ini, yang paling sering dipakai dulu.
    pub model_options: Vec<String>,
    pub timeline: Timeline,
}

pub struct Row {
    pub ts: i64,
    pub tool: String,
    pub model: String,
    pub project: String,
    /// Prompt terpendek di kelompok ini. Semua anggotanya berada di sisi batas harga yang sama.
    pub prompt: i64,
    requests: i64,
    input: i64,
    cache_read: i64,
    write_5m: i64,
    write_1h: i64,
    output: i64,
    thinking: i64,
}

impl Row {
    /// Urutan kolomnya sama dengan kueri di `rows`.
    pub fn read(row: &rusqlite::Row) -> Result<Self> {
        Ok(Self {
            ts: row.get(0)?,
            tool: row.get(1)?,
            model: row.get(2)?,
            project: row.get(3)?,
            requests: row.get(4)?,
            input: row.get(5)?,
            cache_read: row.get(6)?,
            write_5m: row.get(7)?,
            write_1h: row.get(8)?,
            output: row.get(9)?,
            thinking: row.get(10)?,
            prompt: row.get(11)?,
        })
    }

    pub fn tokens(&self) -> i64 {
        self.input + self.cache_read + self.write_5m + self.write_1h + self.output
    }

    /// Menambahkan token baris lain yang harganya setingkat.
    pub fn absorb(&mut self, other: &Self) {
        self.requests += other.requests;
        self.input += other.input;
        self.cache_read += other.cache_read;
        self.write_5m += other.write_5m;
        self.write_1h += other.write_1h;
        self.output += other.output;
        self.thinking += other.thinking;
    }
}

impl Totals {
    pub fn plus(mut self, other: &Self) -> Self {
        self.tokens += other.tokens;
        self.input += other.input;
        self.cache_read += other.cache_read;
        self.cache_write += other.cache_write;
        self.output += other.output;
        self.thinking += other.thinking;
        self.requests += other.requests;
        self.cost += other.cost;
        self.savings += other.savings;
        self.unpriced_tokens += other.unpriced_tokens;
        self
    }

    pub fn add(&mut self, row: &Row, price: Option<Price>) {
        let written = row.write_5m + row.write_1h;
        let tokens = row.input + row.cache_read + written + row.output;
        self.tokens += tokens;
        self.input += row.input;
        self.cache_read += row.cache_read;
        self.cache_write += written;
        self.output += row.output;
        self.thinking += row.thinking;
        self.requests += row.requests;
        let Some(price) = price else {
            self.unpriced_tokens += tokens;
            return;
        };
        let cached = row.cache_read as f64 * price.cache_read
            + row.write_5m as f64 * price.cache_write_5m
            + row.write_1h as f64 * price.cache_write_1h;
        let uncached = (row.cache_read + written) as f64 * price.input;
        self.cost += (row.input as f64 * price.input + row.output as f64 * price.output + cached) / 1e6;
        self.savings += (uncached - cached) / 1e6;
    }
}

/// Hermes hanya mencatat jumlah per sesi, jadi panjang prompt tiap permintaannya tidak diketahui.
const PROMPT: &str = "CASE WHEN tool = 'hermes' THEN 0 ELSE input + cache_read + write_5m + write_1h END";

/// Kelompok panjang prompt, agar permintaan yang lebih mahal tidak tercampur dengan yang biasa.
fn tier() -> String {
    LONG_PROMPTS.map(|above| format!("({PROMPT} > {above})")).join(" + ")
}

pub const FILTERED: &str = "ts >= ?1 AND ts < ?2 AND (?3 IS NULL OR tool = ?3)
    AND (?4 IS NULL OR project = ?4) AND (?5 IS NULL OR model = ?5)";

pub fn rows(conn: &Connection, start: i64, end: i64, filter: &Filter) -> Result<Vec<Row>> {
    let sql = format!(
        "SELECT ts / {SLOT_MS} * {SLOT_MS} AS slot, tool, model, project, count(*), sum(input),
                sum(cache_read), sum(write_5m), sum(write_1h), sum(output), sum(thinking), min({PROMPT}), {} AS tier
         FROM events WHERE {FILTERED} GROUP BY slot, tool, model, project, tier",
        tier()
    );
    let mut statement = conn.prepare(&sql)?;
    statement.query_map(params![start, end, filter.tool, filter.project, filter.model], Row::read)?.collect()
}

fn total(rows: &[Row], prices: &Prices) -> Totals {
    let mut totals = Totals::default();
    for row in rows {
        totals.add(row, prices.find(&row.model, row.ts, row.prompt));
    }
    totals
}

pub fn cost_since(conn: &Connection, start: i64, prices: &Prices) -> Result<f64> {
    Ok(total(&rows(conn, start, i64::MAX, &Filter::default())?, prices).cost)
}

/// Biaya setiap proyek sejak `start`, termahal dulu. Pemakaian tanpa folder tidak ikut.
pub fn project_costs(conn: &Connection, start: i64, prices: &Prices) -> Result<Vec<(String, f64)>> {
    let mut found: BTreeMap<String, Totals> = BTreeMap::new();
    for row in rows(conn, start, i64::MAX, &Filter::default())? {
        let price = prices.find(&row.model, row.ts, row.prompt);
        found.entry(row.project.clone()).or_default().add(&row, price);
    }
    found.remove("");
    let mut found: Vec<_> = found.into_iter().map(|(path, totals)| (path, totals.cost)).collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    Ok(found)
}

pub struct Today {
    pub totals: Totals,
    /// Token dan biaya menurut alat.
    pub tools: BTreeMap<String, (i64, f64)>,
}

/// Sejak tengah malam waktu setempat.
pub fn today(conn: &Connection, prices: &Prices) -> Result<Today> {
    let filter = Filter { day: Some(Local::now().date_naive()), ..Default::default() };
    let range = range::resolve(&filter, Local::now());
    let mut today = Today { totals: Totals::default(), tools: BTreeMap::new() };
    for row in rows(conn, range.start, range.end, &filter)? {
        let before = (today.totals.tokens, today.totals.cost);
        today.totals.add(&row, prices.find(&row.model, row.ts, row.prompt));
        let tool = today.tools.entry(row.tool).or_default();
        tool.0 += today.totals.tokens - before.0;
        tool.1 += today.totals.cost - before.1;
    }
    Ok(today)
}

pub fn build(conn: &Connection, filter: &Filter, prices: &Prices) -> Result<Summary> {
    build_range(conn, range::resolve(filter, Local::now()), filter, prices)
}

/// Minggu penuh `ago` minggu yang lalu, dibanding minggu sebelumnya.
pub fn week(conn: &Connection, ago: u64, prices: &Prices) -> Result<Summary> {
    build_range(conn, range::week(ago, Local::now()), &Filter::default(), prices)
}

fn build_range(conn: &Connection, range: Range, filter: &Filter, prices: &Prices) -> Result<Summary> {
    let current = rows(conn, range.start, range.end, filter)?;
    let previous = rows(conn, range.previous_start, range.previous_end(), filter)?;
    let sessions = sessions(conn, &range, filter)?;

    let mut buckets: Vec<Bucket> =
        range.buckets.iter().map(|start| Bucket { start: *start, tools: BTreeMap::new() }).collect();
    let mut tools: BTreeMap<String, Totals> = BTreeMap::new();
    let mut models: BTreeMap<(String, String), Totals> = BTreeMap::new();
    let mut projects: BTreeMap<(String, String), Totals> = BTreeMap::new();
    let mut activity = vec![[Hour::default(); 24]; 7];
    for row in &current {
        let price = prices.find(&row.model, row.ts, row.prompt);
        if let Some(time) = Local.timestamp_millis_opt(row.ts).earliest() {
            let mut one = Totals::default();
            one.add(row, price);
            let hour = &mut activity[time.weekday().num_days_from_monday() as usize][time.hour() as usize];
            hour.tokens += one.tokens;
            hour.cost += one.cost;
        }
        let bucket = &mut buckets[range.bucket_of(row.ts)];
        bucket.tools.entry(row.tool.clone()).or_default().add(row, price);
        tools.entry(row.tool.clone()).or_default().add(row, price);
        models.entry((row.model.clone(), row.tool.clone())).or_default().add(row, price);
        projects.entry((row.project.clone(), row.tool.clone())).or_default().add(row, price);
    }

    let mut tools: Vec<ToolGroup> = tools
        .into_iter()
        .map(|(tool, totals)| ToolGroup { sessions: sessions.get(&tool).copied().unwrap_or(0), tool, totals })
        .collect();
    tools.sort_by_key(|group| std::cmp::Reverse(group.totals.tokens));

    Ok(Summary {
        hourly: range.hourly,
        sessions: sessions.values().sum(),
        totals: total(&current, prices),
        previous: total(&previous, prices),
        tools,
        buckets,
        models: groups(models),
        projects: groups(projects),
        top_sessions: top_sessions(conn, &range, filter, prices)?,
        activity,
        project_options: project_options(conn, &range, filter)?,
        model_options: model_options(conn, &range, filter)?,
        timeline: timeline::build(conn, &range, filter)?,
    })
}

fn groups(found: BTreeMap<(String, String), Totals>) -> Vec<Group> {
    let mut groups: Vec<Group> =
        found.into_iter().map(|((name, tool), totals)| Group { name, tool, totals }).collect();
    groups.sort_by_key(|group| std::cmp::Reverse(group.totals.tokens));
    groups
}

fn top_sessions(conn: &Connection, range: &Range, filter: &Filter, prices: &Prices) -> Result<Vec<Session>> {
    let sql = format!(
        "SELECT session, tool, model, min(project), min(ts), count(*), sum(input), sum(cache_read),
                sum(write_5m), sum(write_1h), sum(output), sum(thinking), min({PROMPT}), {} AS tier
         FROM events WHERE {FILTERED} AND session <> '' GROUP BY session, tool, model, tier",
        tier()
    );
    let mut statement = conn.prepare(&sql)?;
    let mut rows =
        statement.query(params![range.start, range.end, filter.tool, filter.project, filter.model])?;
    let mut found: BTreeMap<(String, String), Session> = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let (id, tool, project): (String, String, String) = (row.get(0)?, row.get(1)?, row.get(3)?);
        let part = Row {
            ts: row.get(4)?,
            tool: tool.clone(),
            model: row.get(2)?,
            project: project.clone(),
            requests: row.get(5)?,
            input: row.get(6)?,
            cache_read: row.get(7)?,
            write_5m: row.get(8)?,
            write_1h: row.get(9)?,
            output: row.get(10)?,
            thinking: row.get(11)?,
            prompt: row.get(12)?,
        };
        let session = found.entry((id.clone(), tool.clone())).or_insert(Session {
            id,
            tool,
            project,
            started_at: part.ts,
            totals: Totals::default(),
        });
        session.started_at = session.started_at.min(part.ts);
        session.totals.add(&part, prices.find(&part.model, part.ts, part.prompt));
    }
    let mut sessions: Vec<Session> = found.into_values().collect();
    sessions.sort_by_key(|session| std::cmp::Reverse(session.totals.tokens));
    sessions.truncate(TOP_SESSIONS);
    Ok(sessions)
}

fn sessions(conn: &Connection, range: &Range, filter: &Filter) -> Result<BTreeMap<String, i64>> {
    let sql = format!("SELECT tool, count(DISTINCT session) FROM events WHERE {FILTERED} GROUP BY tool");
    let mut statement = conn.prepare(&sql)?;
    statement
        .query_map(params![range.start, range.end, filter.tool, filter.project, filter.model], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect()
}

fn project_options(conn: &Connection, range: &Range, filter: &Filter) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT project FROM events
         WHERE ts >= ?1 AND ts < ?2 AND (?3 IS NULL OR tool = ?3) AND project <> ''
         GROUP BY project ORDER BY count(*) DESC LIMIT 200",
    )?;
    statement.query_map(params![range.start, range.end, filter.tool], |row| row.get(0))?.collect()
}

fn model_options(conn: &Connection, range: &Range, filter: &Filter) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT model FROM events
         WHERE ts >= ?1 AND ts < ?2 AND (?3 IS NULL OR tool = ?3) AND (?4 IS NULL OR project = ?4)
         GROUP BY model ORDER BY count(*) DESC LIMIT 200",
    )?;
    let found =
        statement.query_map(params![range.start, range.end, filter.tool, filter.project], |row| row.get(0));
    found?.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn every_section_adds_up_to_the_same_total() {
        let conn = db::memory();
        let now = Local::now().timestamp_millis();
        let base = UsageEvent {
            key: "1".into(),
            tool: "claude",
            model: "claude-opus-5-6".into(),
            session: "s".into(),
            project: "p".into(),
            ts: now,
            input: 1_000_000,
            cache_read: 1_000_000,
            write_5m: 1_000_000,
            write_1h: 1_000_000,
            output: 1_000_000,
            thinking: 10,
        };
        let unknown = UsageEvent { key: "2".into(), tool: "opencode", model: "x".into(), ..base.clone() };
        db::events::upsert(&conn, &[base, unknown]).unwrap();

        let filter = Filter { days: 7, ..Default::default() };
        let summary = build(&conn, &filter, &Prices::default()).unwrap();
        // 4 + 0,2 + 5 + 8 + 20 dolar untuk masing-masing satu juta token.
        assert!((summary.totals.cost - 37.2).abs() < 1e-9);
        assert!((summary.totals.savings - (12.0 - 13.2)).abs() < 1e-9);
        assert_eq!(summary.totals.unpriced_tokens, 5_000_000);
        let charted: i64 = summary.buckets.iter().flat_map(|b| b.tools.values()).map(|t| t.tokens).sum();
        let listed: i64 = summary.models.iter().map(|group| group.totals.tokens).sum();
        assert_eq!((charted, listed), (10_000_000, 10_000_000));
        assert_eq!(summary.sessions, 2);
        let only = Filter { model: Some("x".into()), ..filter };
        let one = build(&conn, &only, &Prices::default()).unwrap();
        assert_eq!((one.totals.tokens, one.sessions, one.top_sessions.len()), (5_000_000, 1, 1));
        assert_eq!(one.model_options.len(), 2, "pilihan model lain tetap ada");
        let costs = project_costs(&conn, 0, &Prices::default()).unwrap();
        assert!(costs.len() == 1 && (costs[0].1 - 37.2).abs() < 1e-9);
        let active: i64 = summary.activity.iter().flatten().map(|hour| hour.tokens).sum();
        let by_session: i64 = summary.top_sessions.iter().map(|session| session.totals.tokens).sum();
        assert_eq!((active, by_session), (10_000_000, 10_000_000));
    }
}
