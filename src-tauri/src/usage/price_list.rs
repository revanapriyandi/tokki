//! Daftar model beserta harganya, untuk disunting di Pengaturan.

use std::collections::BTreeMap;

use rusqlite::{Connection, Result};
use serde::Serialize;

use super::pricing::{Price, Prices};
use super::range::Filter;
use super::summary::{self, Totals};
use crate::db::settings::Settings;
use crate::paths::now_ms;

/// Pemakaian yang ditampilkan di sebelah harganya.
const DAYS: u64 = 90;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPrice {
    pub model: String,
    /// Alat yang memakainya. Kosong bila belum pernah dipakai.
    pub tools: Vec<String>,
    /// Harga dari daftar resmi, tanpa isian pengguna.
    pub official: Option<Price>,
    pub totals: Totals,
}

/// Model yang dipakai lebih dulu, dari yang paling banyak, lalu semua model lain yang dikenal.
pub fn load(conn: &Connection, settings: &Settings) -> Result<Vec<ModelPrice>> {
    let prices = Prices::load(conn, &settings.prices)?;
    let used = summary::build(conn, &Filter { days: DAYS, ..Default::default() }, &prices)?.models;
    let now = now_ms();
    let mut found: BTreeMap<String, ModelPrice> = BTreeMap::new();
    let names = prices.names().into_iter().chain(settings.prices.keys().cloned());
    for model in used.iter().map(|group| group.name.clone()).chain(names) {
        found.entry(model.clone()).or_insert_with(|| ModelPrice {
            official: prices.official(&model, now),
            model,
            tools: Vec::new(),
            totals: Totals::default(),
        });
    }
    for group in used {
        if let Some(entry) = found.get_mut(&group.name) {
            entry.tools.push(group.tool);
            entry.totals = std::mem::take(&mut entry.totals).plus(&group.totals);
        }
    }
    let mut all: Vec<_> = found.into_values().collect();
    all.sort_by_key(|entry| std::cmp::Reverse(entry.totals.tokens));
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn used_models_come_first_and_custom_prices_never_hide_the_official_one() {
        let conn = db::memory();
        let event = |key: &str, tool, model: &str, input| UsageEvent {
            key: key.into(),
            tool,
            model: model.into(),
            ts: now_ms(),
            input,
            ..Default::default()
        };
        let all = [
            event("1", "claude", "claude-opus-5-6", 10),
            event("2", "opencode", "claude-opus-5-6", 5),
            event("3", "codex", "model-aneh", 40),
        ];
        db::events::upsert(&conn, &all).unwrap();
        let mut settings = Settings::default();
        let price = Prices::default().official("gpt-5.5", 0).unwrap();
        settings.prices.insert("claude-opus-5-6".into(), price);
        settings.prices.insert("hanya-isian".into(), price);
        let list = load(&conn, &settings).unwrap();
        assert_eq!((list[0].model.as_str(), list[0].official), ("model-aneh", None));
        assert_eq!((list[1].tools.len(), list[1].totals.tokens), (2, 15));
        assert_eq!(list[1].official.unwrap().input, 4.0);
        assert!(list.iter().any(|entry| entry.model == "hanya-isian") && list.len() > 300);
    }
}
