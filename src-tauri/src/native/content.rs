//! Isi pratinjau: pemakaian hari ini, sudah dalam bentuk teks sesuai bahasa pengguna.

use chrono::{DateTime, Local, TimeZone, Timelike};
use rusqlite::{Connection, Result};

use crate::db::settings::Settings;
use crate::glance::compact;
use crate::usage::live;
use crate::usage::predict;
use crate::usage::pricing::Prices;
use crate::usage::range::Filter;
use crate::usage::summary;

const TOP_MODELS: usize = 3;

/// Teks yang tidak berubah. Sama dengan `src/i18n`.
pub struct Words {
    pub today: &'static str,
    pub value: &'static str,
    pub working: &'static str,
    pub empty: &'static str,
    pub open: &'static str,
}

const INDONESIAN: Words = Words {
    today: "token hari ini",
    value: "nilai setara harga API",
    working: "Sedang bekerja",
    empty: "Belum ada token hari ini",
    open: "Buka Tokki",
};

const ENGLISH: Words = Words {
    today: "tokens today",
    value: "value at API prices",
    working: "Working now",
    empty: "No tokens yet today",
    open: "Open Tokki",
};

pub struct Tool {
    pub id: String,
    pub name: &'static str,
    pub tokens: String,
    pub cost: String,
    /// Model terakhir bila alatnya sedang bekerja.
    pub working: Option<String>,
}

pub struct Model {
    pub tool: String,
    pub name: String,
    pub tokens: String,
    pub share: String,
}

pub struct Hour {
    pub tokens: i64,
    /// Misalnya `13.00: 69,4M`.
    pub text: String,
    pub is_future: bool,
}

pub struct Content {
    pub words: &'static Words,
    /// Tanggal `YYYY-MM-DD`, untuk membuka hari yang sama di jendela utama.
    pub day: String,
    pub is_empty: bool,
    pub tokens: String,
    pub cost: String,
    pub forecast: Option<String>,
    pub hours: Vec<Hour>,
    pub busiest: String,
    pub tools: Vec<Tool>,
    pub models: Vec<Model>,
}

impl Content {
    pub fn load(conn: &Connection, settings: &Settings, now: DateTime<Local>) -> Result<Self> {
        let language = settings.language.as_str();
        let english = language == "en";
        let prices = Prices::load(conn, &settings.prices)?;
        let day = now.date_naive();
        let today = summary::build(conn, &Filter { day: Some(day), ..Default::default() }, &prices)?;
        let live = live::tools(conn, now.timestamp_millis())?;
        let guess = predict::forecasts(conn, &prices, now)?.tokens_today;

        let hours: Vec<Hour> = today
            .buckets
            .iter()
            .map(|bucket| {
                let tokens = bucket.tools.values().map(|totals| totals.tokens).sum();
                let text = format!("{}: {}", clock(bucket.start, english), compact(tokens, language));
                Hour { tokens, text, is_future: bucket.start > now.timestamp_millis() }
            })
            .collect();
        let peak = hours.iter().max_by_key(|hour| hour.tokens).map_or("", |hour| &hour.text);
        let busiest = format!("{} {peak}", if english { "Busiest at" } else { "Paling ramai" });
        let all = today.totals.tokens.max(1) as f64;
        Ok(Self {
            words: if english { &ENGLISH } else { &INDONESIAN },
            day: day.to_string(),
            is_empty: today.totals.tokens == 0,
            tokens: compact(today.totals.tokens, language),
            cost: money(today.totals.cost, english),
            forecast: guess.map(|guess| {
                let [low, expected, high] =
                    [guess.low, guess.expected, guess.high].map(|value| compact(value as i64, language));
                if english {
                    format!("Today is likely to end at {expected}, within {low} to {high}.")
                } else {
                    format!("Hari ini diperkirakan berakhir di {expected}, kisaran {low} sampai {high}.")
                }
            }),
            busiest,
            hours,
            tools: today
                .tools
                .iter()
                .map(|group| Tool {
                    name: name(&group.tool),
                    tokens: compact(group.totals.tokens, language),
                    cost: money(group.totals.cost, english),
                    working: live.iter().find(|one| one.tool == group.tool).map(|one| one.model.clone()),
                    id: group.tool.clone(),
                })
                .collect(),
            models: today
                .models
                .iter()
                .take(TOP_MODELS)
                .map(|group| Model {
                    tool: group.tool.clone(),
                    name: group.name.clone(),
                    tokens: compact(group.totals.tokens, language),
                    share: percent(group.totals.tokens as f64 / all, english),
                })
                .collect(),
        })
    }

    /// Dibacakan pembaca layar saat pratinjau terbuka.
    pub fn spoken(&self) -> String {
        if self.is_empty {
            return format!("Tokki. {}", self.words.empty);
        }
        let tools = self.tools.iter().map(|tool| format!("{} {}", tool.name, tool.tokens));
        let tools = tools.collect::<Vec<_>>().join(", ");
        format!("Tokki. {} {}, {}. {tools}", self.tokens, self.words.today, self.cost)
    }
}

fn name(tool: &str) -> &'static str {
    match tool {
        "claude" => "Claude Code",
        "codex" => "Codex",
        "opencode" => "OpenCode",
        "copilot" => "Copilot",
        "gemini" => "Gemini CLI",
        "qwen" => "Qwen Code",
        "kilo" => "Kilo Code",
        "hermes" => "Hermes",
        "pi" => "Pi",
        _ => "AI",
    }
}

fn clock(time: i64, english: bool) -> String {
    let hour = Local.timestamp_millis_opt(time).earliest().map_or(0, |time| time.hour());
    if english {
        let half = if hour < 12 { "AM" } else { "PM" };
        format!("{}:00 {half}", (hour + 11) % 12 + 1)
    } else {
        format!("{hour:02}.00")
    }
}

fn money(value: f64, english: bool) -> String {
    let cents = (value * 100.0).round().max(0.0) as u64;
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(if english { ',' } else { '.' });
        }
        grouped.push(digit);
    }
    let cents = cents % 100;
    if english { format!("${grouped}.{cents:02}") } else { format!("US${grouped},{cents:02}") }
}

fn percent(share: f64, english: bool) -> String {
    let tenths = (share * 1000.0).round();
    let text = match tenths {
        0.0 if share > 0.0 => "<0.1%".to_owned(),
        _ if tenths % 10.0 == 0.0 => format!("{:.0}%", tenths / 10.0),
        _ => format!("{:.1}%", tenths / 10.0),
    };
    if english { text } else { text.replace('.', ",") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn numbers_follow_the_language() {
        assert_eq!(money(1234567.891, false), "US$1.234.567,89");
        assert_eq!(money(146.2, true), "$146.20");
        assert_eq!((percent(0.999, false), percent(0.0002, true)), ("99,9%".into(), "<0.1%".into()));
        assert_eq!(percent(1.0, true), "100%");
    }

    #[test]
    fn todays_usage_becomes_rows() {
        let conn = db::memory();
        let now = Local::now();
        let settings = Settings::default();
        assert!(Content::load(&conn, &settings, now).unwrap().is_empty);
        let event = UsageEvent {
            key: "1".into(),
            tool: "claude",
            model: "claude-opus-5-6".into(),
            ts: now.timestamp_millis(),
            input: 2_000_000,
            ..Default::default()
        };
        db::events::upsert(&conn, &[event]).unwrap();
        let content = Content::load(&conn, &settings, now).unwrap();
        assert_eq!((content.tokens.as_str(), content.cost.as_str()), ("2M", "US$8,00"));
        assert_eq!(content.tools[0].working.as_deref(), Some("claude-opus-5-6"));
        assert_eq!(content.models[0].share, "100%");
        assert!(content.spoken().contains("Claude Code 2M"));
    }
}
