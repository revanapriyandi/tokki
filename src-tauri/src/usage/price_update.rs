//! Harga model terbaru dari daftar publik LiteLLM. Tidak ada data pengguna yang dikirim.

use std::collections::BTreeMap;

use rusqlite::{Connection, Result};
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use ureq::Agent;

use super::pricing::{self, LONG_PROMPTS, Long, Price};
use crate::context::sessions::{self, Windows};
use crate::db::settings::{self, Settings};
use crate::paths::now_ms;
use crate::state::USAGE_CHANGED;
use crate::update;

const SOURCE: &str =
    "https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json";
const MAX_BYTES: u64 = 40 * 1024 * 1024;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const RETRY_MS: i64 = 60 * 60 * 1000;
/// Daftar yang jauh lebih pendek berarti formatnya berubah, jadi tidak dipakai.
const FEWEST_MODELS: usize = 50;

const CHECKED_AT: &str = "pricesCheckedAt";
pub const UPDATED_AT: &str = "pricesUpdatedAt";

/// Harga dari pembuat modelnya sendiri, bukan dari penjual ulang. Yang lebih awal didahulukan.
const MAKERS: [&str; 10] = [
    "anthropic",
    "openai",
    "gemini",
    "xai",
    "deepseek",
    "mistral",
    "moonshot",
    "dashscope",
    "zai",
    "cohere_chat",
];

/// Sekali sehari. Kegagalan dicoba lagi satu jam kemudian, dan harga terakhir tetap dipakai.
pub fn check_if_due(app: &AppHandle, conn: &Connection, agent: &Agent, settings: &Settings) -> Result<()> {
    let now = now_ms();
    let last = settings::read_value(conn, CHECKED_AT)?.and_then(|text| text.parse().ok()).unwrap_or(0);
    if !settings.update_prices || now - last < DAY_MS || !update::may_connect(conn)? {
        return Ok(());
    }
    if refresh(app, conn, agent)?.is_none() {
        settings::write_value(conn, CHECKED_AT, &(now - DAY_MS + RETRY_MS).to_string())?;
    }
    Ok(())
}

/// Jumlah harga yang berubah, atau `None` bila daftarnya tidak bisa diambil atau tidak dikenali.
pub fn refresh(app: &AppHandle, conn: &Connection, agent: &Agent) -> Result<Option<usize>> {
    let Some((latest, windows)) = fetch(agent) else { return Ok(None) };
    let now = now_ms();
    let has_new_windows = sessions::load_windows(conn)? != windows;
    sessions::save_windows(conn, &windows)?;
    let mut book = pricing::load_book(conn)?;
    let changed = pricing::merge(&mut book, &latest, now);
    if changed > 0 {
        pricing::save_book(conn, &book)?;
    }
    settings::write_value(conn, CHECKED_AT, &now.to_string())?;
    settings::write_value(conn, UPDATED_AT, &now.to_string())?;
    if changed > 0 || has_new_windows {
        app.emit(USAGE_CHANGED, ()).ok();
    }
    Ok(Some(changed))
}

fn fetch(agent: &Agent) -> Option<(BTreeMap<String, Price>, Windows)> {
    let mut response = agent.get(SOURCE).call().ok()?;
    if response.status() != 200 {
        return None;
    }
    let list: Value = response.body_mut().with_config().limit(MAX_BYTES).read_json().ok()?;
    let prices = convert(&list, price);
    (prices.len() >= FEWEST_MODELS).then(|| (prices, convert(&list, window)))
}

/// Satu keterangan untuk setiap model yang bisa menulis teks.
fn convert<T>(list: &Value, read: impl Fn(&Value) -> Option<T>) -> BTreeMap<String, T> {
    let mut found = BTreeMap::new();
    for maker in MAKERS {
        for (name, model) in list.as_object().into_iter().flatten() {
            let written = matches!(model["mode"].as_str(), Some("chat" | "responses"));
            if !written || model["litellm_provider"].as_str() != Some(maker) {
                continue;
            }
            if let Some(value) = read(model) {
                found.entry(pricing::normalize(name)).or_insert(value);
            }
        }
    }
    found
}

/// Panjang prompt terbesar yang diterima modelnya.
fn window(model: &Value) -> Option<i64> {
    model["max_input_tokens"].as_i64().filter(|most| *most > 0)
}

/// Daftarnya memakai harga per token. Dibulatkan agar tidak ada sisa pecahan biner.
fn cost(model: &Value, field: &str) -> Option<f64> {
    model[field].as_f64().map(|value| (value * 1e12).round() / 1e6)
}

fn price(model: &Value) -> Option<Price> {
    let input = cost(model, "input_cost_per_token")?;
    let cache_write_5m = cost(model, "cache_creation_input_token_cost").unwrap_or(input);
    let price = Price {
        input,
        output: cost(model, "output_cost_per_token")?,
        cache_read: cost(model, "cache_read_input_token_cost").unwrap_or(input),
        cache_write_5m,
        cache_write_1h: cost(model, "cache_creation_input_token_cost_above_1hr").unwrap_or(cache_write_5m),
        long: LONG_PROMPTS.iter().find_map(|above| long(model, *above)),
    };
    // Harga nol untuk model berbayar hampir selalu berarti belum diisi.
    (price.is_valid() && price.input + price.output > 0.0).then_some(price)
}

fn long(model: &Value, above: i64) -> Option<Long> {
    let tier = |field: &str| cost(model, &format!("{field}_above_{}k_tokens", above / 1000));
    let input = tier("input_cost_per_token")?;
    let cache_write_5m = tier("cache_creation_input_token_cost").unwrap_or(input);
    Some(Long {
        above,
        input,
        output: tier("output_cost_per_token")?,
        cache_read: tier("cache_read_input_token_cost").unwrap_or(input),
        cache_write_5m,
        cache_write_1h: tier("cache_creation_input_token_cost_above_1hr").unwrap_or(cache_write_5m),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makers_win_over_resellers_and_units_match() {
        let list = serde_json::json!({
            "claude-opus-5.6": {"litellm_provider": "anthropic", "mode": "chat", "max_input_tokens": 200000, "input_cost_per_token": 4e-6,
                "output_cost_per_token": 2e-5, "cache_read_input_token_cost": 2e-7,
                "cache_creation_input_token_cost": 5e-6, "cache_creation_input_token_cost_above_1hr": 8e-6},
            "azure/gpt-x": {"litellm_provider": "azure", "mode": "chat", "input_cost_per_token": 9e-6,
                "output_cost_per_token": 9e-6},
            "gemini/gemini-x": {"litellm_provider": "gemini", "mode": "chat", "input_cost_per_token": 1e-6,
                "output_cost_per_token": 3e-6},
            "gemini/gambar": {"litellm_provider": "gemini", "mode": "image_generation", "input_cost_per_token": 1e-6,
                "output_cost_per_token": 3e-6},
            "gratis": {"litellm_provider": "xai", "mode": "chat", "input_cost_per_token": 0.0,
                "output_cost_per_token": 0.0},
        });
        assert_eq!(convert(&list, window), Windows::from([("claude-opus-5-6".into(), 200_000)]));
        let prices = convert(&list, price);
        assert_eq!(prices.keys().collect::<Vec<_>>(), ["claude-opus-5-6", "gemini-x"]);
        let opus = prices["claude-opus-5-6"];
        assert_eq!((opus.input, opus.cache_read, opus.cache_write_1h), (4.0, 0.2, 8.0));
        assert_eq!(prices["gemini-x"].cache_read, 1.0);
    }

    /// Memperbarui daftar yang tertanam sebelum rilis:
    /// `TOKKI_PRICES=src/usage/prices.json cargo test live_price_list -- --ignored`
    #[test]
    #[ignore = "mengunduh daftar harga asli"]
    fn live_price_list_is_still_readable() {
        let (latest, windows) = fetch(&crate::accounts::probe::agent()).expect("daftar tidak bisa diambil");
        println!("{:?}", windows.get("claude-opus-5-6"));
        assert!(windows.len() > 100);
        assert!(latest.contains_key("claude-opus-5-6") && latest.len() > 200);
        if let Ok(path) = std::env::var("TOKKI_PRICES") {
            let mut all: BTreeMap<String, Price> =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            all.extend(latest);
            std::fs::write(path, serde_json::to_string_pretty(&all).unwrap() + "\n").unwrap();
        }
    }
}
