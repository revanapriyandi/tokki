//! Isi menu ikon tray: tindakan, dan limit setiap akun yang sedang dipakai.

use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

use crate::accounts::view::AccountView;
use crate::db::accounts::Limit;
use crate::notify::is_current;

/// Menu yang terlalu panjang sulit dibaca. Selebihnya ada di tab Limit.
const ACCOUNTS: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// Nama tindakan dan tulisannya.
    Action(&'static str, String),
    /// Keterangan yang tidak bisa diklik.
    Note(String),
    Split,
}

#[derive(Debug, Clone, Default)]
pub struct Facts<'a> {
    pub accounts: &'a [AccountView],
    /// Alat yang sedang bekerja menurut lognya, yang terbaru di depan.
    pub live: Vec<String>,
    /// Versi baru yang bisa dipasang.
    pub version: Option<String>,
    /// `None` selama keadaannya belum diketahui.
    pub mascot_hidden: Option<bool>,
    /// Teks pemakaian di taskbar sedang dinyalakan.
    pub taskbar: Option<bool>,
    pub english: bool,
    pub now: i64,
}

pub fn lines(facts: &Facts) -> Vec<Line> {
    let say = |id: &'static str, indonesian: &str, english: &str| {
        Line::Action(id, if facts.english { english } else { indonesian }.to_owned())
    };
    let mut all = Vec::new();
    if let Some(version) = &facts.version {
        let (indonesian, english) =
            (format!("Pasang versi {version}..."), format!("Install version {version}..."));
        all.extend([say("update", &indonesian, &english), Line::Split]);
    }
    all.push(say("open", "Buka Tokki", "Open Tokki"));
    all.push(say("preview", "Lihat sekilas", "Quick look"));
    all.push(say("place", "Atur ulang posisi jendela", "Reset window position"));
    match facts.mascot_hidden {
        Some(true) => all.push(say("mascot", "Tampilkan maskot", "Show mascot")),
        Some(false) => all.push(say("mascot", "Sembunyikan maskot", "Hide mascot")),
        None => {}
    }
    let place = match std::env::consts::OS {
        "windows" => "taskbar",
        "macos" => "menu bar",
        _ => "panel",
    };
    if let Some(on) = facts.taskbar {
        let (indonesian, english) = if on {
            (format!("Sembunyikan pemakaian dari {place}"), format!("Hide usage from the {place}"))
        } else {
            (format!("Tampilkan pemakaian di {place}"), format!("Show usage in the {place}"))
        };
        all.push(say("taskbar", &indonesian, &english));
    }
    all.push(Line::Split);
    let is_live = |tool: &str| facts.live.iter().any(|one| one == tool);
    let used = facts.accounts.iter().filter(|account| account.active && account.allowed == Some(true));
    let mut used: Vec<_> = used.collect();
    used.sort_by_key(|account| !is_live(account.tool));
    // Alat yang bekerja tanpa akun tersambung tetap disebut, supaya limit alat lain tidak dikira miliknya.
    for tool in facts.live.iter().filter(|tool| !used.iter().any(|account| account.tool == tool.as_str())) {
        let state = working(facts.english);
        all.push(Line::Note(format!("{} · {state}", name(tool))));
        if ["claude", "codex", "copilot"].contains(&tool.as_str()) {
            all.push(say(
                "connect",
                "Sambungkan akunnya untuk melihat limit...",
                "Connect its account to see limits...",
            ));
        }
        all.push(Line::Split);
    }
    for account in used.into_iter().take(ACCOUNTS) {
        all.extend(account_notes(account, facts));
        all.push(Line::Split);
    }
    all.push(say("check", "Cek semua akun", "Check all accounts"));
    all.push(say("rescan", "Baca ulang log", "Read the logs again"));
    all.push(say("settings", "Pengaturan...", "Settings..."));
    // Di luar Windows belum ada halaman pembaruan, dan versi baru yang sudah ditemukan ada di baris teratas.
    if cfg!(windows) && !crate::update::is_managed() && facts.version.is_none() {
        all.push(say("updates", "Cek pembaruan...", "Check for updates..."));
    }
    all.push(Line::Split);
    all.push(say("restart", "Mulai ulang Tokki", "Restart Tokki"));
    all.push(say("quit", "Keluar", "Quit"));
    all
}

fn account_notes(account: &AccountView, facts: &Facts) -> Vec<Line> {
    let english = facts.english;
    let name = name(account.tool);
    let plan = account.plan.as_deref().map(|plan| {
        let mut letters = plan.chars();
        letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
    });
    let title = plan.map_or(name.to_owned(), |plan| format!("{name} · {plan}"));
    let is_live = facts.live.iter().any(|tool| tool == account.tool);
    let title = if is_live { format!("{title} · {}", working(english)) } else { title };
    let mut notes = vec![Line::Note(title)];
    for limit in account.limits.iter().filter(|limit| is_current(limit, facts.now)) {
        let reset = limit.resets_at.and_then(local).map(|time| moment(time, english));
        let reset = match (reset, english) {
            (Some(time), false) => format!(" · direset {time}"),
            (Some(time), true) => format!(" · resets {time}"),
            (None, _) => String::new(),
        };
        notes.push(Line::Note(format!("{}: {:.0}%{reset}", window(limit, english), limit.used)));
    }
    if notes.len() == 1 {
        notes.push(Line::Note(
            if english { "No limits known yet" } else { "Limitnya belum diketahui" }.into(),
        ));
    }
    // Waktu pastinya, bukan "sekian menit lalu", supaya menunya tidak perlu disusun ulang setiap menit.
    if let Some(time) = account.checked_at.and_then(local) {
        let time = moment(time, english);
        notes.push(Line::Note(if english {
            format!("Updated {time}")
        } else {
            format!("Diperbarui {time}")
        }));
    }
    notes
}

fn name(tool: &str) -> &str {
    if tool == "claude" { "Claude Code" } else { crate::notify::tool_name(tool) }
}

fn working(english: bool) -> &'static str {
    if english { "working now" } else { "sedang bekerja" }
}

fn window(limit: &Limit, english: bool) -> String {
    let name = match (limit.window.as_str(), english) {
        ("five_hour", false) => "Jatah 5 jam",
        ("five_hour", true) => "5-hour limit",
        ("seven_day", false) => "Mingguan, semua model",
        ("seven_day", true) => "Weekly, all models",
        ("seven_day_opus", false) => "Mingguan, Opus",
        ("seven_day_opus", true) => "Weekly, Opus",
        ("seven_day_sonnet", false) => "Mingguan, Sonnet",
        ("seven_day_sonnet", true) => "Weekly, Sonnet",
        ("mcp", false) => "Alat MCP bulanan",
        ("mcp", true) => "Monthly MCP tools",
        ("premium", false) => "Kredit premium",
        ("premium", true) => "Premium credits",
        ("credit", false) => "Kredit",
        ("credit", true) => "Credits",
        // Antigravity membagi jatah per model, jadi namanya sudah nama model.
        (name, _) if limit.minutes <= 0 => name,
        _ => {
            let (count, unit) = match limit.minutes {
                minutes if minutes >= 1440 => (minutes / 1440, if english { "-day" } else { "hari" }),
                minutes => (minutes / 60, if english { "-hour" } else { "jam" }),
            };
            return if english { format!("{count}{unit} limit") } else { format!("Jatah {count} {unit}") };
        }
    };
    name.to_owned()
}

fn local(time: i64) -> Option<DateTime<Local>> {
    Local.timestamp_millis_opt(time).earliest()
}

fn moment(time: DateTime<Local>, english: bool) -> String {
    let months = if english {
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
    } else {
        ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"]
    };
    let (day, month) = (time.day(), months[time.month0() as usize]);
    if english {
        time.format(&format!("{month} {day}, %-I:%M %p")).to_string()
    } else {
        format!("{day} {month}, {:02}.{:02}", time.hour(), time.minute())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::Origin;

    fn account(tool: &'static str, limits: &[(&str, i64, f64)], resets_at: Option<i64>) -> AccountView {
        AccountView {
            id: tool.into(),
            tool,
            email: "rahasia@contoh.id".into(),
            plan: Some("pro".into()),
            source: "",
            origin: Origin::Detected,
            allowed: Some(true),
            active: true,
            auto_check: true,
            checkable: true,
            switchable: false,
            status: "connected".into(),
            checked_at: resets_at,
            next_at: None,
            expires_at: None,
            limits: limits
                .iter()
                .map(|(window, minutes, used)| Limit {
                    window: (*window).into(),
                    minutes: *minutes,
                    used: *used,
                    resets_at,
                    observed_at: 0,
                    origin: "api".into(),
                })
                .collect(),
            history: Default::default(),
        }
    }

    #[test]
    fn the_menu_lists_the_limits_of_accounts_in_use() {
        let reset = Local.with_ymd_and_hms(2026, 12, 30, 18, 40, 0).unwrap().timestamp_millis();
        let claude = account("claude", &[("five_hour", 300, 16.4), ("tiga", 4320, 55.0)], Some(reset));
        let idle = AccountView { active: false, ..account("codex", &[("premium", 0, 1.0)], None) };
        let accounts = [claude, idle];
        let facts = Facts { accounts: &accounts, now: reset - 1, ..Default::default() };
        let notes: Vec<_> = lines(&facts)
            .into_iter()
            .filter_map(|line| if let Line::Note(text) = line { Some(text) } else { None })
            .collect();
        assert_eq!(
            notes,
            [
                "Claude Code · Pro",
                "Jatah 5 jam: 16% · direset 30 Des, 18.40",
                "Jatah 3 hari: 55% · direset 30 Des, 18.40",
                "Diperbarui 30 Des, 18.40",
            ]
        );
        // Jatah yang sudah direset tidak ditampilkan lagi, dan emailnya tidak pernah ikut.
        let later = format!("{:?}", lines(&Facts { now: reset + 1, english: true, ..facts }));
        assert!(later.contains("No limits known yet") && later.contains("Updated Dec 30, 6:40 PM"));
        assert!(!later.contains("rahasia"));
    }

    #[test]
    fn tools_at_work_are_all_named_and_never_replaced_by_another() {
        let codex = [account("codex", &[("five_hour", 300, 5.0)], None)];
        let text = |live: &[&str]| {
            let live = live.iter().map(|tool| (*tool).to_owned()).collect();
            format!("{:?}", lines(&Facts { accounts: &codex, live, ..Default::default() }))
        };
        let claude = text(&["claude"]);
        assert!(claude.contains("Claude Code · sedang bekerja") && claude.contains("connect"));
        assert!(!claude.contains("Codex · Pro · sedang bekerja"));
        let both = text(&["claude", "codex"]);
        assert!(
            both.contains("Claude Code · sedang bekerja") && both.contains("Codex · Pro · sedang bekerja")
        );
    }

    #[test]
    fn a_new_version_and_the_mascot_get_their_own_action() {
        let ids = |facts: Facts| {
            let id = |line| if let Line::Action(id, _) = line { Some(id) } else { None };
            lines(&facts).into_iter().filter_map(id).collect::<Vec<_>>()
        };
        let plain = ids(Facts::default());
        assert_eq!(plain.contains(&"updates"), cfg!(windows));
        let always: Vec<_> = plain.into_iter().filter(|id| *id != "updates").collect();
        assert_eq!(always, ["open", "preview", "place", "check", "rescan", "settings", "restart", "quit"]);
        let full =
            ids(Facts { version: Some("9.0.0".into()), mascot_hidden: Some(true), ..Default::default() });
        let taskbar = |on| format!("{:?}", lines(&Facts { taskbar: Some(on), ..Default::default() }));
        assert!(taskbar(false).contains("Tampilkan pemakaian di") && taskbar(true).contains("Sembunyikan"));
        assert!(full[0] == "update" && full.contains(&"mascot") && !full.contains(&"updates"));
    }
}
