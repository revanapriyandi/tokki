//! Perjalanan satu sesi: isi konteksnya dari waktu ke waktu, modelnya, dan kapan konteksnya diringkas.

use std::collections::BTreeMap;

use rusqlite::{Connection, Result, params};
use serde::Serialize;

use super::pricing::{self, Prices};
use super::summary::{Group, Row, Totals};
use super::timeline::PAUSE_MS;
use crate::context::sessions;

/// Titik terbanyak di grafiknya.
const POINTS: usize = 160;
/// Prompt di bawah bagian ini dari konteks terakhir bukan kelanjutan biasa.
const DROP: f64 = 0.6;
/// Konteks yang tumbuh kembali naik sedikit demi sedikit, sedangkan akhir subagen langsung melompat.
const JUMP: f64 = 0.3;
/// Rangkaian pendek di akhir sesi belum cukup untuk dibedakan dari subagen.
const SETTLED: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Point {
    pub at: i64,
    pub tokens: i64,
    /// Konteksnya baru saja diringkas.
    pub compacted: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    pub id: String,
    pub tool: String,
    pub project: String,
    pub started_at: i64,
    pub ended_at: i64,
    /// Lama bekerja tanpa jeda panjang.
    pub active_ms: i64,
    pub totals: Totals,
    pub models: Vec<Group>,
    pub points: Vec<Point>,
    pub compactions: usize,
    /// Batas konteks model terakhirnya, bila dikenal.
    pub window: Option<i64>,
}

pub fn detail(conn: &Connection, id: &str, tool: &str, prices: &Prices) -> Result<Option<Detail>> {
    let mut statement = conn.prepare(
        "SELECT ts, tool, model, project, 1, input, cache_read, write_5m, write_1h, output, thinking,
                input + cache_read + write_5m + write_1h
         FROM events WHERE session = ?1 AND tool = ?2 ORDER BY ts",
    )?;
    let events: Vec<Row> = statement.query_map(params![id, tool], Row::read)?.collect::<Result<_>>()?;
    let (Some(first), Some(last)) = (events.first(), events.last()) else { return Ok(None) };
    let mut totals = Totals::default();
    let mut models: BTreeMap<&str, Totals> = BTreeMap::new();
    for event in &events {
        let price = prices.find(&event.model, event.ts, event.prompt);
        totals.add(event, price);
        models.entry(&event.model).or_default().add(event, price);
    }
    let mut models: Vec<Group> = models
        .into_iter()
        .map(|(name, totals)| Group { name: name.into(), tool: tool.into(), totals })
        .collect();
    models.sort_by_key(|group| std::cmp::Reverse(group.totals.tokens));
    let pauses = events.windows(2).map(|pair| pair[1].ts - pair[0].ts);
    let line = context(events.iter().map(|event| (event.ts, event.prompt)));
    let most = line.iter().map(|point| point.tokens).max().unwrap_or(0);
    let windows = sessions::load_windows(conn)?;
    let window = pricing::search(&last.model, |name| windows.get(name).copied());
    Ok(Some(Detail {
        id: id.into(),
        tool: tool.into(),
        project: first.project.clone(),
        started_at: first.ts,
        ended_at: last.ts,
        active_ms: pauses.filter(|pause| *pause <= PAUSE_MS).sum(),
        totals,
        models,
        compactions: line.iter().filter(|point| point.compacted).count(),
        points: thin(&line),
        window: window.filter(|window| most <= *window),
    }))
}

/// Konteks percakapan utamanya. Subagen mencatat prompt pendek dengan nama sesi yang sama, jadi disisihkan.
fn context(prompts: impl Iterator<Item = (i64, i64)>) -> Vec<Point> {
    let mut line: Vec<Point> = Vec::new();
    let mut low: Vec<Point> = Vec::new();
    for (at, tokens) in prompts.filter(|(_, tokens)| *tokens > 0) {
        let point = Point { at, tokens, compacted: false };
        let level = line.last().map_or(0, |last| last.tokens) as f64;
        if (tokens as f64) < level * DROP {
            low.push(point);
            continue;
        }
        let peak = low.iter().map(|one| one.tokens).max().unwrap_or(0);
        if !low.is_empty() && ((tokens - peak) as f64) < level * JUMP {
            settle(&mut line, &mut low);
        }
        low.clear();
        line.push(point);
    }
    if low.len() >= SETTLED {
        settle(&mut line, &mut low);
    }
    line
}

fn settle(line: &mut Vec<Point>, low: &mut Vec<Point>) {
    low[0].compacted = true;
    line.append(low);
}

/// Setiap titik mewakili prompt terpanjang di kelompoknya.
fn thin(line: &[Point]) -> Vec<Point> {
    let join = |points: &[Point]| Point {
        at: points[0].at,
        tokens: points.iter().map(|point| point.tokens).max().unwrap_or(0),
        compacted: points.iter().any(|point| point.compacted),
    };
    line.chunks(line.len().div_ceil(POINTS).max(1)).map(join).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    fn marks(prompts: &[i64]) -> (Vec<i64>, usize) {
        let line = context(prompts.iter().enumerate().map(|(at, tokens)| (at as i64, *tokens)));
        (line.iter().map(|point| point.tokens).collect(), line.iter().filter(|one| one.compacted).count())
    }

    #[test]
    fn a_compaction_is_told_apart_from_a_subagent() {
        // Subagen: turun, lalu langsung kembali ke percakapan utama.
        assert_eq!(marks(&[100, 160, 10, 20, 165]), (vec![100, 160, 165], 0));
        // Diringkas: turun, lalu tumbuh lagi sedikit demi sedikit.
        assert_eq!(marks(&[100, 160, 40, 60, 80, 100]), (vec![100, 160, 40, 60, 80, 100], 1));
        // Baru turun di akhir sesi: belum bisa dipastikan.
        assert_eq!(marks(&[160, 30]), (vec![160], 0));
        let mut long = vec![160];
        long.extend([30; SETTLED]);
        assert_eq!(marks(&long).1, 1);
    }

    #[test]
    fn one_session_adds_up_with_its_models_and_working_time() {
        let conn = db::memory();
        let event = |minute: i64, model: &str, session: &str| UsageEvent {
            key: format!("{session}{minute}"),
            tool: "claude",
            model: model.into(),
            session: session.into(),
            project: "p".into(),
            ts: minute * 60_000,
            input: 1_000_000,
            ..Default::default()
        };
        let all = [
            event(0, "claude-opus-5-6", "a"),
            event(5, "claude-opus-5-6", "a"),
            event(90, "x", "a"),
            event(1, "x", "b"),
        ];
        db::events::upsert(&conn, &all).unwrap();
        let found = detail(&conn, "a", "claude", &Prices::default()).unwrap().unwrap();
        assert_eq!((found.totals.tokens, found.totals.requests, found.active_ms), (3_000_000, 3, 300_000));
        assert_eq!(
            (found.models[0].name.as_str(), found.models[0].totals.tokens),
            ("claude-opus-5-6", 2_000_000)
        );
        assert_eq!(found.points.len(), 3);
        assert!(detail(&conn, "tidak ada", "claude", &Prices::default()).unwrap().is_none());
    }
}
