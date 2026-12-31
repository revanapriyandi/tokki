//! Sesi yang baru berhenti setelah lama bekerja. Log tidak mencatat akhir sesi, jadi selesainya ditebak
//! dari log yang berhenti bertambah.

use rusqlite::{Connection, Result, params};

use super::pricing::Prices;
use super::summary::{Row, Totals};
use super::timeline::PAUSE_MS;

const MINUTE: i64 = 60_000;
/// Sepi selama ini berarti selesai. Perintah yang berjalan lama bisa membuat log diam beberapa menit.
pub const QUIET_MS: i64 = 5 * MINUTE;
/// Yang sudah berhenti lebih lama dari ini bukan kabar baru lagi.
const NEWS_MS: i64 = 30 * MINUTE;
/// Kerja yang lebih singkat dari ini biasanya masih ditunggui penggunanya.
const LONG_MS: i64 = 10 * MINUTE;
const DAY_MS: i64 = 24 * 60 * MINUTE;

#[derive(Debug)]
pub struct Finished {
    pub session: String,
    pub tool: String,
    pub project: String,
    pub started_at: i64,
    pub ended_at: i64,
    pub totals: Totals,
}

pub fn find(conn: &Connection, now: i64, prices: &Prices) -> Result<Vec<Finished>> {
    let mut statement = conn.prepare(
        "SELECT session, tool, max(ts) FROM events WHERE ts > ?1 AND session <> ''
         GROUP BY session, tool HAVING max(ts) <= ?2",
    )?;
    let quiet: Vec<(String, String)> = statement
        .query_map(params![now - NEWS_MS, now - QUIET_MS], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_>>()?;
    let mut found = Vec::new();
    for (session, tool) in quiet {
        found.extend(
            last_stretch(conn, session, tool, now, prices)?
                .filter(|one| one.ended_at - one.started_at >= LONG_MS),
        );
    }
    Ok(found)
}

/// Potongan kerja terakhir, sejak jeda panjang sebelumnya.
fn last_stretch(
    conn: &Connection,
    session: String,
    tool: String,
    now: i64,
    prices: &Prices,
) -> Result<Option<Finished>> {
    let mut statement = conn.prepare(
        "SELECT ts, tool, model, project, 1, input, cache_read, write_5m, write_1h, output, thinking,
                input + cache_read + write_5m + write_1h
         FROM events WHERE ts > ?1 AND session = ?2 AND tool = ?3 ORDER BY ts",
    )?;
    let events: Vec<Row> =
        statement.query_map(params![now - DAY_MS, session, tool], Row::read)?.collect::<Result<_>>()?;
    let pause = events.windows(2).rposition(|pair| pair[1].ts - pair[0].ts > PAUSE_MS);
    let stretch = &events[pause.map_or(0, |at| at + 1)..];
    let (Some(first), Some(last)) = (stretch.first(), stretch.last()) else { return Ok(None) };
    let mut totals = Totals::default();
    for event in stretch {
        totals.add(event, prices.find(&event.model, event.ts, event.prompt));
    }
    let (started_at, ended_at, project) = (first.ts, last.ts, last.project.clone());
    Ok(Some(Finished { session, tool, project, started_at, ended_at, totals }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn only_long_work_that_just_went_quiet_is_finished() {
        let conn = db::memory();
        let now = 10 * DAY_MS;
        let event = |session: &str, ago: i64| UsageEvent {
            key: format!("{session}{ago}"),
            tool: "claude",
            session: session.into(),
            project: "p".into(),
            ts: now - ago * MINUTE,
            input: 10,
            ..Default::default()
        };
        let spread = |session: &str, agos: &[i64]| -> Vec<UsageEvent> {
            agos.iter().map(|ago| event(session, *ago)).collect()
        };
        let all = [
            // Dua jam lalu bekerja juga, tetapi itu potongan yang berbeda.
            spread("selesai", &[150, 140, 27, 20, 13, 6]),
            spread("masih jalan", &[30, 22, 14, 6, 1]),
            spread("singkat", &[9, 7]),
            spread("sudah lama", &[80, 72, 64, 56]),
        ];
        db::events::upsert(&conn, &all.concat()).unwrap();
        let found = find(&conn, now, &Prices::default()).unwrap();
        assert_eq!(found.len(), 1);
        let one = &found[0];
        assert_eq!((one.session.as_str(), one.totals.tokens), ("selesai", 40));
        assert_eq!((one.started_at, one.ended_at), (now - 27 * MINUTE, now - 6 * MINUTE));
    }
}
