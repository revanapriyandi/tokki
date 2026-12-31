//! Biaya pemakaian yang sama bila dikerjakan model lain. Hanya harganya yang dibandingkan, bukan hasil kerjanya.

use std::collections::{BTreeMap, BTreeSet};

use chrono::Local;
use rusqlite::{Connection, Result};
use serde::Serialize;

use super::pricing::{LONG_PROMPTS, Prices, normalize};
use super::range::{self, Filter};
use super::summary::{Row, Totals, rows};
use crate::paths::now_ms;

#[derive(Debug, PartialEq, Serialize)]
pub struct Candidate {
    pub model: String,
    /// Pernah dipakai pengguna.
    pub used: bool,
    pub cost: f64,
}

#[derive(Debug, Default, Serialize)]
pub struct Comparison {
    /// Biaya sebenarnya dari pemakaian yang dibandingkan. Model tanpa harga tidak ikut.
    pub actual: f64,
    /// Termurah dulu.
    pub candidates: Vec<Candidate>,
}

pub fn build(conn: &Connection, filter: &Filter, prices: &Prices) -> Result<Comparison> {
    let range = range::resolve(filter, Local::now());
    let mut actual = Totals::default();
    // Harga pembanding hanya bergantung pada panjang promptnya, jadi pemakaiannya cukup dijumlahkan per tingkat.
    let mut tiers: BTreeMap<usize, Row> = BTreeMap::new();
    for row in rows(conn, range.start, range.end, filter)? {
        let Some(price) = prices.find(&row.model, row.ts, row.prompt) else { continue };
        actual.add(&row, Some(price));
        let tier = LONG_PROMPTS.iter().filter(|above| row.prompt > **above).count();
        match tiers.get_mut(&tier) {
            Some(known) => known.absorb(&row),
            None => {
                tiers.insert(tier, row);
            }
        }
    }
    let mut statement = conn.prepare("SELECT DISTINCT model FROM events")?;
    let used: BTreeSet<String> = statement.query_map([], |row| row.get(0))?.collect::<Result<_>>()?;
    let known: BTreeSet<String> = used.iter().map(|model| normalize(model)).collect();
    let now = now_ms();
    let price = |model: String, used: bool| {
        let mut totals = Totals::default();
        for row in tiers.values() {
            totals.add(row, Some(prices.find(&model, now, row.prompt)?));
        }
        Some(Candidate { model, used, cost: totals.cost })
    };
    let others = prices.names().into_iter().filter(|model| !known.contains(model));
    let mut candidates: Vec<Candidate> = known
        .iter()
        .filter_map(|model| price(model.clone(), true))
        .chain(others.filter_map(|model| price(model, false)))
        .collect();
    candidates.sort_by(|a, b| a.cost.total_cmp(&b.cost).then_with(|| a.model.cmp(&b.model)));
    Ok(Comparison { actual: actual.cost, candidates })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn the_same_tokens_are_priced_with_every_other_model() {
        let conn = db::memory();
        let event = |key: &str, model: &str| UsageEvent {
            key: key.into(),
            tool: "claude",
            model: model.into(),
            ts: now_ms(),
            input: 50_000,
            output: 1_000_000,
            ..Default::default()
        };
        let all = [event("1", "claude-opus-5-6"), event("2", "tanpa-harga")];
        db::events::upsert(&conn, &all).unwrap();
        let filter = Filter { days: 7, ..Default::default() };
        let found = build(&conn, &filter, &Prices::default()).unwrap();
        let cost = |name: &str| found.candidates.iter().find(|one| one.model == name).unwrap();
        // 0,05 juta input dan 1 juta output: 4 dan 20 dolar per juta.
        assert!((found.actual - 20.2).abs() < 1e-9);
        assert!((cost("claude-opus-5-6").cost - found.actual).abs() < 1e-9 && cost("claude-opus-5-6").used);
        assert!(!cost("claude-haiku-4-5").used && cost("claude-haiku-4-5").cost < found.actual);
        assert!(found.candidates.iter().all(|one| one.model != "tanpa-harga"));
        assert!(found.candidates.is_sorted_by(|a, b| a.cost <= b.cost));
    }
}
