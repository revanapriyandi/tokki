//! Token setiap proyek dan model per hari atau per jam, untuk memutar ulang peta gelembung.

use std::collections::HashMap;

use rusqlite::{Connection, Result};
use serde::Serialize;

use super::range::{Filter, Range};
use super::summary::rows;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Track {
    pub name: String,
    pub tool: String,
    /// Satu angka untuk setiap langkah.
    pub tokens: Vec<i64>,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Replay {
    /// Awal setiap langkah, urut naik.
    pub steps: Vec<i64>,
    pub hourly: bool,
    pub projects: Vec<Track>,
    pub models: Vec<Track>,
}

pub fn build(conn: &Connection, range: &Range, filter: &Filter) -> Result<Replay> {
    let count = range.buckets.len();
    let mut found: [HashMap<(String, String), Vec<i64>>; 2] = Default::default();
    for row in rows(conn, range.start, range.end, filter)? {
        let at = range.bucket_of(row.ts);
        let tokens = row.tokens();
        for (groups, name) in found.iter_mut().zip([&row.project, &row.model]) {
            let key = (name.clone(), row.tool.clone());
            groups.entry(key).or_insert_with(|| vec![0; count])[at] += tokens;
        }
    }
    let [projects, models] = found.map(|groups| {
        let track = |((name, tool), tokens)| Track { name, tool, tokens };
        let mut tracks: Vec<Track> = groups.into_iter().map(track).collect();
        tracks.sort_by(|a, b| (&a.tool, &a.name).cmp(&(&b.tool, &b.name)));
        tracks
    });
    Ok(Replay { steps: range.buckets.clone(), hourly: range.hourly, projects, models })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};
    use crate::usage::range::HOUR_MS;

    #[test]
    fn every_token_lands_in_its_own_step() {
        let conn = db::memory();
        let event = |key: &str, hour: i64, project: &str| UsageEvent {
            key: key.into(),
            tool: "claude",
            model: "m".into(),
            project: project.into(),
            ts: hour * HOUR_MS + 5,
            input: 3,
            output: 2,
            ..Default::default()
        };
        db::events::upsert(&conn, &[event("a", 0, "p"), event("b", 2, "p"), event("c", 2, "q")]).unwrap();
        let buckets = vec![0, HOUR_MS, 2 * HOUR_MS];
        let range = Range { start: 0, end: 3 * HOUR_MS, previous_start: 0, buckets, hourly: true };
        let found = build(&conn, &range, &Filter::default()).unwrap();
        let tokens = |tracks: &[Track]| tracks.iter().map(|one| one.tokens.clone()).collect::<Vec<_>>();
        assert_eq!(tokens(&found.projects), [[5, 0, 5], [0, 0, 5]]);
        assert_eq!(tokens(&found.models), [[5, 0, 10]]);
    }
}
