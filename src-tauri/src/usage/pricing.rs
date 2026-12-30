//! Harga API per satu juta token. Dipakai untuk menghitung nilai setara, bukan tagihan.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use rusqlite::{Connection, Result};
use serde::{Deserialize, Serialize};

use crate::db::settings;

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
    /// Sebagian model lebih mahal untuk seluruh permintaan yang promptnya melewati batas ini.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long: Option<Long>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Long {
    pub above: i64,
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    #[serde(rename = "cacheWrite5m")]
    pub cache_write_5m: f64,
    #[serde(rename = "cacheWrite1h")]
    pub cache_write_1h: f64,
}

/// Batas prompt panjang yang dikenal. Ringkasan mengelompokkan permintaan menurut batas-batas ini.
pub const LONG_PROMPTS: [i64; 5] = [100_000, 128_000, 200_000, 256_000, 272_000];

impl Price {
    pub fn is_valid(&self) -> bool {
        [self.input, self.output, self.cache_read, self.cache_write_5m, self.cache_write_1h]
            .iter()
            .all(|value| value.is_finite() && *value >= 0.0)
    }

    /// Harga untuk satu permintaan. `prompt` mencakup input baru, baca cache, dan tulis cache.
    fn for_prompt(self, prompt: i64) -> Self {
        match self.long.filter(|long| prompt > long.above) {
            Some(long) => Self {
                input: long.input,
                output: long.output,
                cache_read: long.cache_read,
                cache_write_5m: long.cache_write_5m,
                cache_write_1h: long.cache_write_1h,
                long: None,
            },
            None => self,
        }
    }
}

pub type Overrides = BTreeMap<String, Price>;

/// Harga yang berlaku mulai waktu tertentu.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Dated {
    since: i64,
    #[serde(flatten)]
    price: Price,
}

/// Perubahan harga setelah daftar yang tertanam, urut waktu untuk setiap model.
pub type Book = BTreeMap<String, Vec<Dated>>;

const BOOK: &str = "prices";

pub fn load_book(conn: &Connection) -> Result<Book> {
    let text = settings::read_value(conn, BOOK)?;
    Ok(text.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default())
}

pub fn save_book(conn: &Connection, book: &Book) -> Result<()> {
    settings::write_value(conn, BOOK, &serde_json::to_string(book).expect("harga selalu bisa ditulis"))
}

/// Pemakaian lama tetap memakai harga lamanya, jadi harga baru hanya berlaku mulai sekarang.
/// Mengembalikan jumlah model yang harganya berubah.
pub fn merge(book: &mut Book, latest: &BTreeMap<String, Price>, now: i64) -> usize {
    let mut changed = 0;
    for (name, price) in latest {
        let known = book.get(name).and_then(|dated| dated.last()).map(|last| last.price);
        let known = known.or_else(|| PRICES.get(name).copied());
        if known == Some(*price) {
            continue;
        }
        // Model yang baru dikenal belum punya harga lama, jadi harganya berlaku untuk semua pemakaiannya.
        let since = if known.is_some() { now } else { 0 };
        book.entry(name.clone()).or_default().push(Dated { since, price: *price });
        changed += 1;
    }
    changed
}

/// Semua harga yang dipakai untuk menghitung: isian pengguna, perubahan terbaru, lalu daftar tertanam.
#[derive(Debug, Default)]
pub struct Prices {
    custom: Overrides,
    book: Book,
}

impl Prices {
    pub fn load(conn: &Connection, custom: &Overrides) -> Result<Self> {
        Ok(Self { custom: custom.clone(), book: load_book(conn)? })
    }

    /// Model yang tidak dikenal menghasilkan `None`. Harganya tidak ditebak dari nama yang mirip.
    pub fn find(&self, model: &str, at: i64, prompt: i64) -> Option<Price> {
        self.base(model, at).map(|price| price.for_prompt(prompt))
    }

    fn base(&self, model: &str, at: i64) -> Option<Price> {
        if let Some(price) = self.custom.get(model) {
            return Some(*price);
        }
        self.search(model, |name| self.custom.get(name).copied().or_else(|| self.listed(name, at)))
    }

    /// Harga dari daftar, tanpa isian pengguna.
    pub fn official(&self, model: &str, at: i64) -> Option<Price> {
        self.search(model, |name| self.listed(name, at))
    }

    /// Semua model yang harganya dikenal.
    pub fn names(&self) -> BTreeSet<String> {
        PRICES.keys().chain(self.book.keys()).cloned().collect()
    }

    /// Mencoba nama yang sudah dirapikan, lalu tanpa penanda mode kerjanya.
    fn search(&self, model: &str, find: impl Fn(&str) -> Option<Price>) -> Option<Price> {
        let mut name = normalize(model);
        loop {
            if let Some(price) = find(&name) {
                return Some(price);
            }
            let shorter = MODES.iter().find_map(|mode| name.strip_suffix(mode))?;
            name = shorter.to_owned();
        }
    }

    fn listed(&self, name: &str, at: i64) -> Option<Price> {
        let dated = self.book.get(name).and_then(|all| all.iter().rfind(|one| one.since <= at));
        dated.map(|one| one.price).or_else(|| PRICES.get(name).copied())
    }
}

static PRICES: LazyLock<BTreeMap<String, Price>> =
    LazyLock::new(|| serde_json::from_str(include_str!("prices.json")).expect("prices.json valid"));

/// Penanda mode kerja di akhir nama model yang tidak mengubah harganya.
const MODES: [&str; 7] = ["-minimal", "-low", "-medium", "-high", "-xhigh", "-max", "-thinking"];

pub fn normalize(model: &str) -> String {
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

    fn bundled(model: &str) -> Option<Price> {
        Prices::default().base(model, 0)
    }

    #[test]
    fn known_spellings_share_a_price() {
        let opus = bundled("claude-opus-5-6").unwrap();
        assert_eq!((opus.input, opus.output, opus.cache_read), (4.0, 20.0, 0.2));
        assert_eq!(bundled("anthropic/claude-opus-5.6-thinking"), Some(opus));
        assert_eq!(bundled("claude-haiku-4-5-20251001"), bundled("claude-haiku-4-5"));
        assert!(bundled("gpt-5.6-sol-xhigh").is_some());
    }

    #[test]
    fn lookalikes_have_no_price_until_the_user_sets_one() {
        let model = "claude-opus-5-5-uncensored";
        assert!(bundled(model).is_none());
        let price = bundled("gpt-5.5").unwrap();
        let custom = Overrides::from([(model.into(), price)]);
        let prices = Prices { custom, ..Default::default() };
        assert_eq!(prices.find(model, 0, 0), Some(price));
        // Isian untuk nama dasarnya berlaku juga untuk nama bertanggal dan mode kerjanya.
        let custom = Overrides::from([("claude-opus-5-6".into(), price)]);
        let prices = Prices { custom, ..Default::default() };
        assert_eq!(prices.find("claude-opus-5.6-20260901", 0, 0), Some(price));
        assert_eq!(prices.find("claude-opus-5-6-high", 0, 0), Some(price));
        assert_ne!(prices.official("claude-opus-5-6", 0), Some(price));
    }

    #[test]
    fn long_prompts_cost_more_only_above_their_threshold() {
        let price = |prompt| Prices::default().find("claude-haiku-5-5", 0, prompt).unwrap();
        assert_eq!((price(100_000).input, price(100_000).output), (0.1, 0.5));
        assert_eq!(
            (price(100_001).input, price(100_001).cache_read, price(100_001).cache_write_1h),
            (0.5, 0.05, 1.0)
        );
        assert_eq!(Prices::default().find("gpt-6.3-astra", 0, 272_001).unwrap().output, 60.0);
        let known = PRICES.values().filter_map(|price| price.long);
        assert!(known.into_iter().all(|long| LONG_PROMPTS.contains(&long.above)));
    }

    #[test]
    fn a_price_change_leaves_older_usage_alone() {
        let old = bundled("claude-opus-5-6").unwrap();
        let new = Price { input: 9.0, ..old };
        let latest = BTreeMap::from([("claude-opus-5-6".to_owned(), new), ("model-baru".to_owned(), new)]);
        let mut book = Book::new();
        assert_eq!(merge(&mut book, &latest, 100), 2);
        assert_eq!(merge(&mut book, &latest, 200), 0, "daftar yang sama tidak menambah catatan");
        let prices = Prices { book, ..Default::default() };
        assert_eq!(prices.find("claude-opus-5-6-high", 99, 0), Some(old));
        assert_eq!(prices.find("claude-opus-5-6-high", 100, 0), Some(new));
        assert_eq!(prices.find("model-baru", 1, 0), Some(new));
    }
}
