//! Pemberitahuan Windows. Setiap ambang hanya diberitahukan sekali per periode.

use chrono::{Datelike, Local, TimeZone};
use rusqlite::{Connection, Result};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::accounts::view;
use crate::context::sessions;
use crate::db::accounts::{Limit, first_notice, forget_notice};
use crate::db::settings::Settings;
use crate::paths::now_ms;
use crate::usage::pricing::Prices;
use crate::usage::{finished, range, summary};

const HOUR_MS: i64 = 3_600_000;
const RESET_NEWS_MS: i64 = 6 * HOUR_MS;
/// Konteks harus turun sejauh ini di bawah batas sebelum bisa dikabarkan lagi, misalnya setelah diringkas.
const CONTEXT_SLACK: f64 = 20.0;
/// Laporan minggu lalu tidak lagi dikabarkan setelah hari Rabu.
const WEEKLY_NEWS_DAYS: u32 = 3;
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

fn folder_name(path: &str) -> &str {
    path.split(['\\', '/']).rfind(|part| !part.is_empty()).unwrap_or(path)
}

/// Kabar sekali setiap kali konteks sebuah sesi yang sedang berjalan hampir penuh.
pub fn contexts(app: &AppHandle, conn: &Connection, settings: &Settings) -> Result<()> {
    if !settings.notify || !settings.notify_context {
        return Ok(());
    }
    let now = now_ms();
    for session in sessions::recent(conn, now)? {
        let Some(used) = session.live_percent(now) else { continue };
        if !is_context_news(conn, &session.id, used, settings.warn_percent)? {
            continue;
        }
        let (name, used) = (tool_name(&session.tool), used.round());
        let project = folder_name(&session.project);
        let (title, body) = if settings.language == "en" {
            (format!("{name}: context is {used}% full"), "Wrap up or compact it before it is done for you.")
        } else {
            (format!("{name}: konteks terisi {used}%"), "Rapikan atau ringkas sebelum diringkas otomatis.")
        };
        send(app, &title, &if project.is_empty() { body.into() } else { format!("{project}. {body}") });
    }
    Ok(())
}

fn is_context_news(conn: &Connection, session: &str, used: f64, limit: f64) -> Result<bool> {
    let key = format!("context|{session}");
    if used < limit - CONTEXT_SLACK {
        forget_notice(conn, &key)?;
    }
    Ok(used >= limit && first_notice(conn, &key)?)
}

/// Sesi yang lama bekerja baru saja berhenti. Setiap potongan kerja dikabarkan sekali.
pub fn finished(app: &AppHandle, conn: &Connection, settings: &Settings) -> Result<()> {
    if !settings.notify || !settings.notify_finished {
        return Ok(());
    }
    for one in finished::find(conn, now_ms(), &Prices::load(conn, &settings.prices)?)? {
        if !first_notice(conn, &format!("finished|{}|{}", one.session, one.started_at))? {
            continue;
        }
        let name = tool_name(&one.tool);
        let project = folder_name(&one.project);
        let minutes = (one.ended_at - one.started_at) / 60_000;
        let tokens = crate::glance::compact(one.totals.tokens, &settings.language);
        let is_english = settings.language == "en";
        let title = match (project.is_empty(), is_english) {
            (true, true) => format!("{name} has finished"),
            (true, false) => format!("{name} selesai bekerja"),
            (false, true) => format!("{name} has finished in {project}"),
            (false, false) => format!("{name} selesai di {project}"),
        };
        let mut body = match (minutes / 60, minutes % 60, is_english) {
            (0, minutes, true) => format!("{minutes} min, {tokens} tokens"),
            (0, minutes, false) => format!("{minutes} menit, {tokens} token"),
            (hours, minutes, true) => format!("{hours} h {minutes} min, {tokens} tokens"),
            (hours, minutes, false) => format!("{hours} jam {minutes} menit, {tokens} token"),
        };
        if one.totals.cost > 0.0 {
            body += &if is_english {
                format!(", worth ${:.2}", one.totals.cost)
            } else {
                format!(", setara ${:.2}", one.totals.cost).replace('.', ",")
            };
        }
        send(app, &title, &format!("{body}."));
    }
    Ok(())
}

/// Laporan minggu lalu, dikabarkan sekali di awal minggu.
pub fn weekly(app: &AppHandle, conn: &Connection, settings: &Settings) -> Result<()> {
    let today = Local::now();
    let is_early = today.weekday().num_days_from_monday() < WEEKLY_NEWS_DAYS;
    if !settings.notify || !settings.notify_weekly || !is_early {
        return Ok(());
    }
    if !first_notice(conn, &format!("week|{}", range::week(1, today).start))? {
        return Ok(());
    }
    let report = summary::week(conn, 1, &Prices::load(conn, &settings.prices)?)?.totals;
    if report.tokens == 0 {
        return Ok(());
    }
    let tokens = crate::glance::compact(report.tokens, &settings.language);
    let (title, body) = if settings.language == "en" {
        ("Your weekly report is ready", format!("{tokens} tokens, worth ${:.0} at API prices.", report.cost))
    } else {
        ("Laporan mingguan sudah siap", format!("{tokens} token, setara ${:.0} harga API.", report.cost))
    };
    send(app, title, &body);
    Ok(())
}

/// Anggaran sebuah proyek hampir habis atau sudah terlewati, masing-masing sekali sebulan.
pub fn project_budgets(app: &AppHandle, conn: &Connection, settings: &Settings) -> Result<()> {
    if !settings.notify || !settings.notify_budget || settings.project_budgets.is_empty() {
        return Ok(());
    }
    let today = Local::now();
    let prices = Prices::load(conn, &settings.prices)?;
    for (path, spent) in summary::project_costs(conn, range::month_start(today), &prices)? {
        let Some(budget) = settings.project_budgets.get(&path) else { continue };
        let used = spent / budget * 100.0;
        let level = match used {
            used if used >= 100.0 => "full",
            used if used >= settings.critical_percent => "near",
            _ => continue,
        };
        let key = format!("project|{}|{path}|{budget}|{level}", today.format("%Y-%m"));
        if !first_notice(conn, &key)? {
            continue;
        }
        let name = folder_name(&path);
        let (title, body) = if settings.language == "en" {
            (
                format!("{name}: {used:.0}% of its budget used"),
                format!("${spent:.0} of ${budget:.0} this month."),
            )
        } else {
            (
                format!("{name}: anggaran terpakai {used:.0}%"),
                format!("${spent:.0} dari ${budget:.0} bulan ini."),
            )
        };
        send(app, &title, &body);
    }
    Ok(())
}

/// Perintah dari maskot tidak bisa dikerjakan. Jawaban atas tindakan pengguna, jadi selalu dikirim.
#[cfg(windows)]
pub fn refused(app: &AppHandle, settings: &Settings, is_auto_arranged: bool) {
    let (title, body) = match (settings.language == "en", is_auto_arranged) {
        (true, true) => (
            "Windows arranges these icons itself",
            "Right-click the desktop, choose View, and turn off Auto arrange icons first.",
        ),
        (true, false) => ("That did not work", "Windows did not allow it, or the file is gone."),
        (false, true) => (
            "Ikonnya ditata sendiri oleh Windows",
            "Klik kanan desktop, pilih View, lalu matikan Auto arrange icons dulu.",
        ),
        (false, false) => {
            ("Perintahnya tidak berhasil", "Windows menolaknya, atau berkasnya sudah tidak ada.")
        }
    };
    send(app, title, body);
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
    #[cfg(windows)]
    if crate::store::packaged() {
        if let Err(error) = crate::store::notify(title, body) {
            eprintln!("pemberitahuan gagal: {error}");
        }
        return;
    }
    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        eprintln!("pemberitahuan gagal: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::{HOUR_MS, is_context_news, period};

    #[test]
    fn a_full_context_is_news_once_until_it_is_compacted() {
        let conn = crate::db::memory();
        let news = |used| is_context_news(&conn, "s", used, 75.0).unwrap();
        assert_eq!([74.0, 76.0, 90.0, 60.0, 80.0].map(news), [false, true, false, false, false]);
        assert_eq!([20.0, 78.0].map(news), [false, true]);
    }

    #[test]
    fn a_reset_that_shifts_by_seconds_stays_one_period() {
        for reset in [15 * HOUR_MS, 15 * HOUR_MS + HOUR_MS / 2] {
            assert_eq!(period(reset - 1000), period(reset + 1000));
        }
        assert_ne!(period(15 * HOUR_MS), period(20 * HOUR_MS));
    }
}
