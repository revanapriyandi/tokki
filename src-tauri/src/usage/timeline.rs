//! Kapan setiap sesi bekerja dalam satu hari, untuk garis waktu di Ringkasan.

use std::collections::HashMap;

use rusqlite::{Connection, Result, params};
use serde::Serialize;

use super::range::{Filter, HOUR_MS, Range};
use super::summary::FILTERED;

const DAY_MS: i64 = 24 * HOUR_MS;
/// Jeda yang lebih panjang dari ini berarti sesinya sedang ditinggalkan.
pub const PAUSE_MS: i64 = 10 * 60_000;
/// Sesi terbaru yang dikirim ke antarmuka.
const MOST: usize = 6;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub tool: String,
    pub project: String,
    pub tokens: i64,
    /// Model yang dipakai beserta tokennya, terbanyak dulu.
    pub models: Vec<(String, i64)>,
    /// Awal dan akhir setiap potongan kerja, urut naik.
    pub spans: Vec<(i64, i64)>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Timeline {
    pub start: i64,
    pub end: i64,
    /// Semua sesi dalam rentang ini, termasuk yang tidak ada di `tracks`.
    pub sessions: usize,
    /// Sesi terbanyak yang bekerja pada saat yang sama.
    pub peak: usize,
    /// Yang terakhir bekerja di urutan pertama.
    pub tracks: Vec<Track>,
}

/// Selalu 24 jam terakhir dari rentangnya, karena sesi terlalu singkat untuk terlihat di rentang panjang.
pub fn build(conn: &Connection, range: &Range, filter: &Filter) -> Result<Timeline> {
    let start = range.start.max(range.end - DAY_MS);
    let sql = format!(
        "SELECT session, tool, project, ts, input + cache_read + write_5m + write_1h + output, model
         FROM events WHERE {FILTERED} AND session <> '' ORDER BY ts"
    );
    let mut statement = conn.prepare(&sql)?;
    let mut rows = statement.query(params![start, range.end, filter.tool, filter.project, filter.model])?;
    let mut found: HashMap<(String, String), Track> = HashMap::new();
    while let Some(row) = rows.next()? {
        let (id, tool, time): (String, String, i64) = (row.get(0)?, row.get(1)?, row.get(3)?);
        let project = row.get(2)?;
        let track = found.entry((id, tool)).or_insert_with_key(|(id, tool)| Track {
            id: id.clone(),
            tool: tool.clone(),
            project,
            tokens: 0,
            models: Vec::new(),
            spans: Vec::new(),
        });
        let (tokens, model): (i64, String) = (row.get(4)?, row.get(5)?);
        track.tokens += tokens;
        match track.models.iter_mut().find(|(name, _)| *name == model) {
            Some(known) => known.1 += tokens,
            None => track.models.push((model, tokens)),
        }
        match track.spans.last_mut() {
            Some(span) if time - span.1 <= PAUSE_MS => span.1 = time,
            _ => track.spans.push((time, time)),
        }
    }
    let mut tracks: Vec<Track> = found.into_values().collect();
    let (sessions, peak) = (tracks.len(), peak(&tracks));
    tracks.sort_by(|a, b| b.spans.last().map(|span| span.1).cmp(&a.spans.last().map(|span| span.1)));
    tracks.truncate(MOST);
    for track in &mut tracks {
        track.models.sort_by_key(|(_, tokens)| std::cmp::Reverse(*tokens));
    }
    Ok(Timeline { start, end: range.end, sessions, peak, tracks })
}

fn peak(tracks: &[Track]) -> usize {
    let spans = tracks.iter().flat_map(|track| &track.spans);
    // Pada waktu yang sama, awal dihitung sebelum akhir, jadi potongan sesaat tetap terhitung.
    let mut edges: Vec<(i64, bool)> = spans.flat_map(|span| [(span.0, false), (span.1, true)]).collect();
    edges.sort_unstable();
    let (mut now, mut most) = (0usize, 0);
    for (_, ends) in edges {
        now = if ends { now - 1 } else { now + 1 };
        most = most.max(now);
    }
    most
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn pauses_split_a_session_and_overlaps_are_counted() {
        const MINUTE: i64 = 60_000;
        let conn = db::memory();
        let end = 100 * DAY_MS;
        let event = |session: &str, minutes_ago: i64| UsageEvent {
            key: format!("{session}{minutes_ago}"),
            tool: "claude",
            session: session.into(),
            model: if minutes_ago < 25 { "kecil" } else { "besar" }.into(),
            project: "p".into(),
            ts: end - minutes_ago * MINUTE,
            input: 5,
            ..Default::default()
        };
        // Sesi a berhenti satu jam, sesi b bekerja bersamaan dengan bagian akhirnya.
        let events = [event("a", 90), event("a", 85), event("a", 25), event("a", 20), event("b", 22)];
        db::events::upsert(&conn, &events).unwrap();
        db::events::upsert(&conn, &[event("lama", 25 * 60)]).unwrap();
        let range = Range { start: 0, end, previous_start: 0, buckets: Vec::new(), hourly: false };
        let found = build(&conn, &range, &Filter::default()).unwrap();
        assert_eq!((found.sessions, found.peak, found.start), (2, 2, end - DAY_MS));
        let first = &found.tracks[0];
        assert_eq!((first.id.as_str(), first.tokens, first.spans.len()), ("a", 20, 2));
        assert_eq!(first.models, [("besar".into(), 15), ("kecil".into(), 5)]);
        assert_eq!(first.spans[0], (end - 90 * MINUTE, end - 85 * MINUTE));
    }
}
