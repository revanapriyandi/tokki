//! Cuaca untuk maskot, dari Open-Meteo. Mati sejak awal. Yang dikirim hanya letak kota pilihan pengguna.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::address;
use crate::paths::now_ms;
use crate::prayer;

const EVERY_MS: i64 = 60 * 60_000;
const STALE_MS: i64 = 3 * EVERY_MS;
const HOT: f64 = 33.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sky {
    Fair,
    Rain,
    Storm,
    Hot,
}

struct Known {
    city: String,
    sky: Option<Sky>,
    asked_at: i64,
    read_at: i64,
}

static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

/// Cuaca terakhir di kota itu, bila belum basi.
pub fn now(city: &str) -> Option<Sky> {
    let known = KNOWN.lock().unwrap();
    known.as_ref().filter(|one| one.city == city && now_ms() - one.read_at < STALE_MS)?.sky
}

/// Membaca cuacanya paling sering sekali sejam. Mengembalikan cuaca baru bila berubah.
pub fn refresh(city: &str) -> Option<Sky> {
    let before = now(city);
    {
        let mut known = KNOWN.lock().unwrap();
        if known.as_ref().is_some_and(|one| one.city == city && now_ms() - one.asked_at < EVERY_MS) {
            return None;
        }
        let read_at = known.as_ref().filter(|one| one.city == city).map_or(0, |one| one.read_at);
        *known = Some(Known { city: city.into(), sky: before, asked_at: now_ms(), read_at });
    }
    let sky = fetch(prayer::place(city))?;
    if let Some(one) = KNOWN.lock().unwrap().as_mut().filter(|one| one.city == city) {
        (one.sky, one.read_at) = (Some(sky), now_ms());
    }
    (before != Some(sky)).then_some(sky)
}

fn fetch((latitude, longitude): (f64, f64)) -> Option<Sky> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={latitude:.2}&longitude={longitude:.2}\
         &current=weather_code,temperature_2m"
    );
    let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).build();
    let answer: Value = address::agent(config).get(&url).call().ok()?.body_mut().read_json().ok()?;
    let current = &answer["current"];
    Some(read(current["weather_code"].as_i64()?, current["temperature_2m"].as_f64()?))
}

/// Kode cuaca WMO.
fn read(code: i64, heat: f64) -> Sky {
    match code {
        95..=99 => Sky::Storm,
        51..=67 | 80..=82 => Sky::Rain,
        _ if heat >= HOT => Sky::Hot,
        _ => Sky::Fair,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rain_matters_more_than_heat() {
        let found =
            [(0, 29.0), (2, 34.5), (61, 35.0), (81, 24.0), (95, 30.0)].map(|(code, heat)| read(code, heat));
        assert_eq!(found, [Sky::Fair, Sky::Hot, Sky::Rain, Sky::Rain, Sky::Storm]);
    }

    #[test]
    #[ignore = "membaca cuaca asli"]
    fn the_service_still_answers() {
        println!("{:?}", fetch(prayer::place("Jakarta")).unwrap());
    }
}
