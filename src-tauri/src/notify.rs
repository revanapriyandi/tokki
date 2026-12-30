//! Pemberitahuan Windows. Setiap ambang hanya diberitahukan sekali per periode.

use chrono::{Local, TimeZone};
use rusqlite::{Connection, Result};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::accounts::view;
use crate::db::accounts::{Limit, first_notice};
use crate::db::settings::Settings;
use crate::paths::now_ms;
use crate::usage::pricing::Prices;
use crate::usage::{range, summary};

const HOUR_MS: i64 = 3_600_000;
const RESET_NEWS_MS: i64 = 6 * HOUR_MS;
const RESET_SLACK_MS: i64 = HOUR_MS / 8;

/// Waktu reset bisa bergeser beberapa detik antarjawaban, dan biasanya jatuh tepat di jam bulat.
/// Batas pembulatannya digeser agar 14.59.59 dan 15.00.01 tetap satu periode.
fn period(resets_at: i64) -> i64 {
    (resets_at + RESET_SLACK_MS) / HOUR_MS
}

pub fn limits(app: &AppHandle, conn: &Connection, settings: &Settings) -> Result<()> {
    if !settings.notify {
        return Ok(());
    }
    let now = now_ms();
    for account in view::list(conn)?.iter().filter(|account| account.allowed == Some(true)) {
        for limit in account.limits.iter().filter(|limit| limit.origin != "cache" && is_current(limit, now)) {
            let level = match limit.used {
                used if used >= settings.critical_percent => "critical",
                used if used >= settings.warn_percent => "warn",
                _ => continue,
            };
            let period = period(limit.resets_at.unwrap_or(0));
            let key = format!("{}|{}|{period}|{level}", account.id, limit.window);
            if first_notice(conn, &key)? {
                let name = tool_name(account.tool);
                send(app, &limit_title(settings, name, limit), &limit_body(settings, limit));
            }
        }
    }
    Ok(())
}

/// Jawaban atas tindakan pengguna sendiri, jadi tetap dikirim walau pemberitahuan limit dimatikan.
pub fn connected(app: &AppHandle, settings: &Settings, tool: &str, name: &str) {
    let service = tool_name(tool);
    let (title, body) = if settings.language == "en" {
        (format!("{service} is connected"), "Its limits are being checked.")
    } else {
        (format!("{service} terhubung"), "Limitnya sedang dicek.")
    };
    let hides = settings.hide_emails && name.contains('@');
    send(app, &title, &if hides { body.to_owned() } else { format!("{name}. {body}") });
}

/// Akun atau kunci API yang tadinya berfungsi kini ditolak penyedianya.
pub fn rejected(app: &AppHandle, settings: &Settings, tool: &str, name: &str) {
    if !settings.notify {
        return;
    }
    let is_key = tool.ends_with("-api");
    let service = tool_name(tool);
    let (title, body) = match (settings.language == "en", is_key) {
        (true, true) => (format!("{service}: the API key stopped working"), "Replace it in Connections."),
        (true, false) => {
            (format!("{service}: the login was refused"), "Sign in again to keep seeing its limits.")
        }
        (false, true) => (format!("{service}: kunci API-nya ditolak"), "Ganti kuncinya di Koneksi."),
        (false, false) => {
            (format!("{service}: loginnya ditolak"), "Masuk lagi supaya limitnya tetap terbaca.")
        }
    };
    let body = if settings.hide_emails && !is_key { body.to_owned() } else { format!("{name}. {body}") };
    send(app, &title, &body);
}

/// Kabar bahwa jatah yang tadinya menipis sudah penuh lagi. Reset yang sudah lama lewat tidak dikabarkan.
pub fn resets(app: &AppHandle, conn: &Connection, settings: &Settings) -> Result<()> {
    if !settings.notify || !settings.notify_resets {
        return Ok(());
    }
    let now = now_ms();
    for account in view::list(conn)?.iter().filter(|account| account.allowed == Some(true)) {
        for limit in account.limits.iter().filter(|limit| limit.origin != "cache") {
            let Some(time) = limit.resets_at.filter(|time| (now - RESET_NEWS_MS..=now).contains(time)) else {
                continue;
            };
            let key = format!("{}|{}|{}|reset", account.id, limit.window, period(time));
            if limit.used >= settings.warn_percent && first_notice(conn, &key)? {
                let (name, window) = (tool_name(account.tool), window_name(settings, limit));
                let title = if settings.language == "en" {
                    format!("{name}: the {window} has reset")
                } else {
                    format!("{name}: {window} kembali penuh")
                };
                send(app, &title, &account.email_hint(settings.hide_emails));
            }
        }
    }
    Ok(())
}

pub fn budget(app: &AppHandle, conn: &Connection, settings: &Settings) -> Result<()> {
    let Some(budget) = settings.monthly_budget.filter(|_| settings.notify && settings.notify_budget) else {
        return Ok(());
    };
    let today = Local::now();
    let spent = summary::cost_since(conn, range::month_start(today), &Prices::load(conn, &settings.prices)?)?;
    if spent >= budget && first_notice(conn, &format!("budget|{}|{budget}", today.format("%Y-%m")))? {
        let (title, body) = if settings.language == "en" {
            ("Monthly budget reached", format!("API-equivalent value is ${spent:.0} of ${budget:.0}."))
        } else {
            ("Anggaran bulan ini tercapai", format!("Nilai setara API ${spent:.0} dari ${budget:.0}."))
        };
        send(app, title, &body);
    }
    Ok(())
}

pub fn is_current(limit: &Limit, now: i64) -> bool {
    limit.resets_at.is_none_or(|time| time > now)
}

pub fn tool_name(tool: &str) -> &str {
    match tool {
        "claude" => "Claude",
        "codex" => "Codex",
        "antigravity" => "Antigravity",
        "copilot" => "Copilot",
        "opencode" => "OpenCode",
        "gemini" => "Gemini",
        "qwen" => "Qwen",
        "kilo" => "Kilo",
        "hermes" => "Hermes",
        "pi" => "Pi",
        "openrouter-api" => "OpenRouter",
        "openai-api" => "OpenAI",
        "anthropic-api" => "Anthropic",
        "gemini-api" => "Gemini",
        "deepseek-api" => "DeepSeek",
        "xai-api" => "xAI",
        "mistral-api" => "Mistral",
        "groq-api" => "Groq",
        "moonshot-api" => "Kimi",
        "zai-api" => "Z.ai",
        "qwen-api" => "Qwen",
        "cohere-api" => "Cohere",
        "together-api" => "Together AI",
        "fireworks-api" => "Fireworks AI",
        "cerebras-api" => "Cerebras",
        "huggingface-api" => "Hugging Face",
        "kimi-code-api" => "Kimi Code",
        "minimax-api" => "MiniMax",
        "custom-api" => "Custom API",
        other => other,
    }
}

fn window_name(settings: &Settings, limit: &Limit) -> &'static str {
    match (limit.window.as_str(), settings.language == "en") {
        ("five_hour", false) => "jatah 5 jam",
        ("five_hour", true) => "5-hour limit",
        ("seven_day", false) => "jatah mingguan",
        ("seven_day", true) => "weekly limit",
        ("premium", false) => "kredit premium",
        ("premium", true) => "premium credits",
        (_, false) => "jatah",
        (_, true) => "limit",
    }
}

fn limit_title(settings: &Settings, name: &str, limit: &Limit) -> String {
    let (used, window) = (limit.used.round(), window_name(settings, limit));
    if settings.language == "en" {
        format!("{name}: {used}% of the {window} used")
    } else {
        format!("{name}: {window} terpakai {used}%")
    }
}

fn limit_body(settings: &Settings, limit: &Limit) -> String {
    let time = limit
        .resets_at
        .and_then(|time| Local.timestamp_millis_opt(time).earliest())
        .map(|time| time.format("%d/%m %H:%M").to_string());
    match (time, settings.language == "en") {
        (Some(time), true) => format!("Resets {time}."),
        (Some(time), false) => format!("Kembali penuh {time}."),
        (None, _) => String::new(),
    }
}

pub fn update(app: &AppHandle, settings: &Settings, version: &str, installing: bool) {
    let (title, body) = match (settings.language == "en", installing) {
        (true, false) => (format!("Tokki {version} is available"), "Open Tokki to get it."),
        (true, true) => (format!("Updating Tokki to {version}"), "It opens again by itself."),
        (false, false) => (format!("Tokki {version} tersedia"), "Buka Tokki untuk memasangnya."),
        (false, true) => (format!("Tokki diperbarui ke {version}"), "Nanti terbuka lagi sendiri."),
    };
    send(app, &title, body);
}

pub fn send(app: &AppHandle, title: &str, body: &str) {
    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        eprintln!("pemberitahuan gagal: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::{HOUR_MS, period};

    #[test]
    fn a_reset_that_shifts_by_seconds_stays_one_period() {
        for reset in [15 * HOUR_MS, 15 * HOUR_MS + HOUR_MS / 2] {
            assert_eq!(period(reset - 1000), period(reset + 1000));
        }
        assert_ne!(period(15 * HOUR_MS), period(20 * HOUR_MS));
    }
}
