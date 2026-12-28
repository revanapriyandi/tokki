//! Harga API per satu juta token. Dipakai untuk menghitung nilai setara, bukan tagihan.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Price {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    #[serde(rename = "cacheWrite5m")]
    pub cache_write_5m: f64,
    #[serde(rename = "cacheWrite1h")]
    pub cache_write_1h: f64,
}

impl Price {
    pub fn is_valid(&self) -> bool {
        [self.input, self.output, self.cache_read, self.cache_write_5m, self.cache_write_1h]
            .iter()
            .all(|value| value.is_finite() && *value >= 0.0)
    }
}

pub type Overrides = BTreeMap<String, Price>;

static PRICES: LazyLock<BTreeMap<String, Price>> =
    LazyLock::new(|| serde_json::from_str(include_str!("prices.json")).expect("prices.json valid"));

/// Penanda mode kerja di akhir nama model yang tidak mengubah harganya.
const MODES: [&str; 7] = ["-minimal", "-low", "-medium", "-high", "-xhigh", "-max", "-thinking"];

/// Model yang tidak dikenal menghasilkan `None`. Harganya tidak ditebak dari nama yang mirip.
pub fn find(model: &str, overrides: &Overrides) -> Option<Price> {
    if let Some(price) = overrides.get(model) {
        return Some(*price);
    }
    let mut name = normalize(model);
    loop {
        if let Some(price) = PRICES.get(&name) {
            return Some(*price);
        }
        let shorter = MODES.iter().find_map(|mode| name.strip_suffix(mode))?;
        name = shorter.to_owned();
    }
}

fn normalize(model: &str) -> String {
    let name = model.rsplit('/').next().unwrap_or(model).to_lowercase();
    let mut name = name.trim_end_matches("[1m]").to_owned();
    if name.starts_with("claude-") {
        name = name.replace('.', "-");
    }
    // Buang tanggal rilis, misalnya `-20251001`.
    if let Some((base, date)) = name.rsplit_once('-')
        && date.len() == 8
        && date.bytes().all(|byte| byte.is_ascii_digit())
    {
        return base.to_owned();
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_spellings_share_a_price() {
        let none = Overrides::new();
        let opus = find("claude-opus-5-6", &none).unwrap();
        assert_eq!((opus.input, opus.output, opus.cache_read), (4.0, 20.0, 0.2));
        assert_eq!(find("anthropic/claude-opus-5.6-thinking", &none), Some(opus));
        assert_eq!(find("claude-haiku-4-5-20251001", &none), find("claude-haiku-4-5", &none));
        assert!(find("gpt-5.6-sol-xhigh", &none).is_some());
    }

    #[test]
    fn lookalikes_have_no_price_until_the_user_sets_one() {
        let model = "claude-opus-5-5-uncensored";
        assert!(find(model, &Overrides::new()).is_none());
        let price = find("gpt-5.5", &Overrides::new()).unwrap();
        assert_eq!(find(model, &Overrides::from([(model.into(), price)])), Some(price));
    }
}
