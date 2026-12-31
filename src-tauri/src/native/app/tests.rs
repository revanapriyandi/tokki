//! Memakai seluruh jendela seperti pengguna, dengan data contoh dan tanpa layar.

use std::collections::HashMap;

use accesskit::Role;
use chrono::{Days, Local};

use super::model::{Command, Dialog, Grouping, State, Tab, Updates, View};
use crate::accounts::Origin;
use crate::accounts::view::AccountView;
use crate::commands::Connections;
use crate::context::Report;
use crate::context::checkup::Issue;
use crate::context::memory::{MemoryFile, Preview};
use crate::context::search::Hit;
use crate::context::sessions::SessionContext;
use crate::context::talks::Talk;
use crate::db::accounts::Limit;
use crate::db::{self, events::UsageEvent, settings::Settings};
use crate::level::Level;
use crate::native::canvas::Canvas;
use crate::native::theme::{DARK, LIGHT, Theme};
use crate::native::ui::{Input, Key, Node, Request, Ui, keys};
use crate::native::words::Words;
use crate::permissions::{Access, Permissions};
use crate::sources::Progress;
use crate::sync;
use crate::tools::{ServerView, ToolView};
use crate::usage::live::LiveTool;
use crate::usage::predict::{Forecast, Forecasts};
use crate::usage::price_list;
use crate::usage::pricing::Prices;
use crate::usage::range::{self, Filter};
use crate::usage::{calendar, compare, replay};
use crate::usage::{session, summary};

mod site;

const HOUR: i64 = 3_600_000;
const TABS: [Tab; 13] = [
    Tab::Reminders,
    Tab::General,
    Tab::Display,
    Tab::Taskbar,
    Tab::Alerts,
    Tab::Updates,
    Tab::Permissions,
    Tab::Prices,
    Tab::Sync,
    Tab::Accounts,
    Tab::Mascot,
    Tab::Shortcuts,
    Tab::About,
];

struct Window {
    ui: Ui,
    state: State,
    clock: f64,
    conn: rusqlite::Connection,
}

fn events(now: i64) -> Vec<UsageEvent> {
    let mut all = Vec::new();
    for day in 0..40i64 {
        let models = [
            ("claude", "claude-opus-5-6", "C:/kerja/toko-daring", 9),
            ("codex", "gpt-6.3-astra", "C:/kerja/aplikasi-kasir", 5),
            ("claude", "claude-haiku-5-5", "C:/kerja/situs-profil", 2),
            ("gemini", "gemini-3.8-flash", "C:/kerja/toko-daring", 1),
            ("codex", "model-tanpa-harga", "", 1),
        ];
        for (index, (tool, model, project, weight)) in models.into_iter().enumerate() {
            // Jumlah permintaannya dibuat berbeda supaya urutannya bisa diuji.
            for part in 0..if index == 4 { 1 } else { 3i64 } {
                let size =
                    weight * (3 + (day * 7 + part * 5 + index as i64) % 6) * if day == 2 { 6 } else { 1 };
                all.push(UsageEvent {
                    key: format!("{day}/{index}/{part}"),
                    tool,
                    model: model.into(),
                    session: format!("sesi-{}-{index}", day / 2),
                    project: project.into(),
                    ts: now - day * 24 * HOUR - part * 3 * HOUR - index as i64 * 60_000,
                    input: size * 20_000,
                    cache_read: size * 900_000 * i64::from(index != 1) + size * 30_000,
                    write_5m: size * 40_000,
                    output: size * 9_000,
                    thinking: size * 3_000,
                    ..Default::default()
                });
            }
        }
    }
    all
}

fn limit(window: &str, minutes: i64, used: f64, resets_at: i64, now: i64) -> Limit {
    Limit {
        window: window.into(),
        minutes,
        used,
        resets_at: Some(resets_at),
        observed_at: now - 120_000,
        origin: "api".into(),
    }
}

fn account(
    id: &str,
    tool: &'static str,
    status: &str,
    active: bool,
    limits: Vec<Limit>,
    now: i64,
) -> AccountView {
    let history: HashMap<_, _> = limits
        .iter()
        .map(|limit| {
            let start = limit.resets_at.unwrap_or(now) - limit.minutes * 60_000;
            let step = (now - start) / 5;
            let points =
                (0..=5).map(|index| (start + step * index, limit.used * index as f64 / 5.0)).collect();
            (limit.window.clone(), points)
        })
        .collect();
    let allowed = match status {
        "pending" => None,
        "declined" => Some(false),
        _ => Some(true),
    };
    AccountView {
        id: id.into(),
        tool,
        email: format!("{id}@contoh.id"),
        plan: Some("max".into()),
        source: if tool == "claude" { "Claude Code" } else { "Codex" },
        origin: Origin::Detected,
        allowed,
        active,
        auto_check: true,
        checkable: allowed == Some(true) && status != "signedOut",
        switchable: !active && allowed == Some(true),
        status: status.into(),
        checked_at: Some(now - 5 * 60_000),
        next_at: Some(now + 55 * 60_000),
        expires_at: Some(now + 72 * HOUR),
        limits,
        history,
    }
}

fn context(now: i64) -> Report {
    let session = |id: &str, tool: &str, model: &str, project: &str, tokens, window| SessionContext {
        id: id.into(),
        tool: tool.into(),
        model: model.into(),
        project: project.into(),
        last_used: now - tokens,
        tokens,
        window,
    };
    let file = |name: &str, tool: &str, project: &str, is_memory, tokens| MemoryFile {
        path: format!("C:/contoh/{project}/{name}"),
        name: name.into(),
        tool: tool.into(),
        project: project.into(),
        is_memory,
        tokens,
        modified: now - tokens as i64 * HOUR,
        issues: if is_memory { vec![Issue::Copy] } else { Vec::new() },
        ..Default::default()
    };
    Report {
        sessions: vec![
            session("a", "claude", "claude-opus-5-6", "C:/kerja/toko-daring", 171_000, Some(200_000)),
            session("b", "codex", "gpt-6.3-astra", "C:/kerja/aplikasi-kasir", 640_000, None),
            session("c", "gemini", "gemini-3.8-flash", "", 700_000, Some(1_000_000)),
        ],
        files: vec![
            file("CLAUDE.md", "claude", "", false, 7),
            file("AGENTS.md", "", "C:/kerja/toko-daring", false, 41),
            file("harga-barang.md", "claude", "C:/kerja/toko-daring", true, 180),
        ],
    }
}

impl Window {
    fn new(theme: &'static Theme) -> Self {
        let conn = db::memory();
        let now = Local::now().timestamp_millis();
        db::events::upsert(&conn, &events(now)).unwrap();
        let accounts = vec![
            account(
                "kerja-utama",
                "claude",
                "connected",
                true,
                vec![
                    limit("five_hour", 300, 62.0, now + 2 * HOUR, now),
                    limit("seven_day", 10_080, 81.0, now + 70 * HOUR, now),
                    limit("seven_day_opus", 10_080, 24.0, now + 70 * HOUR, now),
                    limit("seven_day_sonnet", 10_080, 3.0, now + 70 * HOUR, now),
                ],
                now,
            ),
            account(
                "tim",
                "codex",
                "connected",
                true,
                vec![limit("five_hour", 300, 18.0, now + 3 * HOUR, now)],
                now,
            ),
            account(
                "cadangan",
                "codex",
                "connected",
                false,
                vec![limit("seven_day", 10_080, 41.0, now + 90 * HOUR, now)],
                now,
            ),
            account(
                "jarang",
                "codex",
                "connected",
                false,
                vec![limit("seven_day", 10_080, 0.0, now + 90 * HOUR, now)],
                now,
            ),
            account("lama", "claude", "expired", false, Vec::new(), now),
            account("baru", "codex", "pending", false, Vec::new(), now),
            account("ditolak", "codex", "declined", false, Vec::new(), now),
            account("keluar", "codex", "signedOut", false, Vec::new(), now),
        ];
        let tool = |name, installed, tracked| ToolView {
            name,
            installed,
            location: "C:/Program Files/Contoh".into(),
            last_used: Some(now - 3 * HOUR),
            tracked,
            key: if name == "Claude Code" { "claude" } else { name },
        };
        let source = |tool, requests| sync::Source {
            tool,
            location: "C:/log/contoh".into(),
            present: requests > 0,
            enabled: true,
            requests,
            last_used: Some(now - HOUR),
        };
        let guess = Forecast { low: 4e8, expected: 5.2e8, high: 7.2e8 };
        let state = State {
            settings: Some(
                Settings { monthly_budget: Some(900.0), hide_emails: true, ..Default::default() }.into(),
            ),
            accounts: Some(accounts.into()),
            connections: Some(
                Connections {
                    tools: vec![
                        tool("Claude Code", true, true),
                        tool("Codex", true, true),
                        tool("Gemini CLI", true, true),
                        tool("Cursor", true, false),
                        tool("Windsurf", false, false),
                        tool("Aider", true, false),
                        tool("Zed", true, false),
                    ],
                    servers: vec![
                        ServerView { name: "Ollama", port: 11434, online: true },
                        ServerView { name: "LM Studio", port: 1234, online: false },
                    ],
                    metered: false,
                }
                .into(),
            ),
            forecasts: Some(
                Forecasts { tokens_today: Some(guess), cost_today: Some(guess), cost_month: Some(980.0) }
                    .into(),
            ),
            month_cost: Some(512.4),
            live: vec![LiveTool {
                tool: "claude".into(),
                last_used: now - 30_000,
                model: "claude-opus-5-6".into(),
                project: "C:/kerja/toko-daring".into(),
            }],
            progress: Some(Progress { finished_at: Some(now - 20_000), ..Default::default() }),
            sync: Some(
                sync::Status {
                    sources: vec![
                        source("claude", 81_204),
                        source("codex", 20_118),
                        source("gemini", 40),
                        source("pi", 0),
                    ],
                    database_bytes: 42_000_000,
                    prices_updated_at: Some(now - 9 * HOUR),
                    accounts_checked_at: Some(now - HOUR),
                }
                .into(),
            ),
            permissions: Some(Permissions {
                notifications: Access::Blocked,
                startup: Access::Off,
                tray: Access::Allowed,
            }),
            updates: Updates {
                available: Some("9.1.0".into()),
                checked_at: Some(now - 2 * HOUR),
                installed: true,
                ..Default::default()
            },
            context: Some(context(now).into()),
            reviewed: true,
            view: View::Tokens,
            ..Default::default()
        };
        let canvas = Canvas::new(1550, 1075, 1.25).unwrap().with_app_font();
        let mut window = Self { ui: Ui::new(canvas, theme, Words::new("id")), state, clock: 0.0, conn };
        // Tanpa animasi, jadi setiap langkah langsung selesai.
        window.ui.still = true;
        window.answer();
        window.load_prices();
        window.settle();
        window.state.commands.clear();
        window
    }

    /// Memuat ringkasan seperti yang dikerjakan thread pekerja.
    fn answer(&mut self) {
        let prices = Prices::load(&self.conn, &self.state.settings().prices).unwrap();
        let built = summary::build(&self.conn, &self.state.filter(), &prices).unwrap();
        (self.state.summary, self.state.loading) = (Some(built.into()), false);
        let calendar = calendar::build(&self.conn, &prices, Local::now()).unwrap();
        self.state.calendar = Some(calendar.into());
        let report = summary::week(&self.conn, self.state.report_week, &prices).unwrap();
        self.state.report = Some(report.into());
        let found = compare::build(&self.conn, &self.state.compare_filter(), &prices).unwrap();
        self.state.comparison = Some(found.into());
        let now = Local::now();
        if let Some((filter, slot)) = &mut self.state.replay {
            *slot = replay::build(&self.conn, &range::resolve(filter, now), filter).ok().map(Into::into);
        }
        self.state.recap_year = Some(2026);
        self.state.level = Some(Level { level: 9, points: 1905, from: 1800, to: 2250 });
        self.state.project_costs = summary::project_costs(&self.conn, 0, &prices).unwrap();
        if let Some((id, tool)) = self.state.session_key() {
            let detail = session::detail(&self.conn, &id, &tool, &prices).unwrap();
            self.state.session = detail.map(Into::into);
        }
    }

    fn load_prices(&mut self) {
        let list = price_list::load(&self.conn, &self.state.settings()).unwrap();
        self.state.price_list = Some(list.into());
    }

    fn frame(&mut self, input: Input) {
        self.clock += 0.016;
        self.ui.now = Local::now().timestamp_millis();
        self.ui.words = Words::new(&self.state.settings().language);
        let Self { ui, state, clock, .. } = self;
        ui.frame(input, *clock, |ui| super::draw(ui, state));
    }

    /// Bingkai kedua memastikan ukuran yang baru diketahui sudah terpakai.
    fn settle(&mut self) {
        self.clock += 1.0;
        self.frame(Input::default());
        self.frame(Input::default());
    }

    fn find(&self, label: &str) -> Node {
        let top = self.ui.nodes.iter().map(|node| node.layer).max().unwrap();
        let known = self.ui.nodes.iter().filter(|node| node.layer == top && node.clickable);
        let exact = known.clone().find(|node| node.label == label);
        let found = exact.or_else(|| known.clone().find(|node| node.label.contains(label)));
        let names = || known.map(|node| node.label.clone()).collect::<Vec<_>>();
        found.cloned().unwrap_or_else(|| panic!("{label} tidak ada di {:#?}", names()))
    }

    fn has(&self, text: &str) -> bool {
        self.ui.nodes.iter().any(|node| node.label.contains(text) || node.value.contains(text))
    }

    /// Klik memakai letak sebenarnya, supaya bagian yang tertutup ikut ketahuan.
    fn click(&mut self, label: &str) {
        let node = self.find(label);
        self.frame(Input { requests: vec![Request::Focus(node.id)], ..Default::default() });
        let area = self.find(label).area;
        let mouse = Some((area.x + area.w / 2.0, area.y + area.h / 2.0));
        self.frame(Input { mouse, ..Default::default() });
        self.frame(Input { mouse, pressed: true, down: true, ..Default::default() });
        self.frame(Input { mouse, released: true, ..Default::default() });
        self.settle();
    }

    fn key(&mut self, code: u16) {
        self.frame(Input { keys: vec![Key { code, ctrl: false, shift: false }], ..Default::default() });
        self.settle();
    }

    fn write(&mut self, text: &str) {
        self.frame(Input { text: text.into(), ..Default::default() });
        self.settle();
    }

    fn commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.state.commands)
    }
}

#[test]
fn every_view_opens_from_its_tab_and_from_its_key() {
    let mut window = Window::new(&DARK);
    for (key, view, name) in [
        ("3", View::Cost, "Biaya"),
        ("4", View::Limits, "Limit"),
        ("5", View::Connections, "Koneksi"),
        ("6", View::Context, "Konteks"),
        ("1", View::Overview, "Ringkasan"),
        ("2", View::Tokens, "Token"),
    ] {
        window.write(key);
        assert_eq!(window.state.view, view);
        window.state.view = View::Tokens;
        window.settle();
        window.click(name);
        assert_eq!(window.state.view, view);
    }
}

#[test]
fn filters_ask_for_a_new_summary() {
    let mut window = Window::new(&DARK);
    window.click("30 hari");
    let wanted = Filter { days: 30, ..Default::default() };
    assert!(window.commands().contains(&Command::LoadSummary(wanted)));
    window.answer();
    window.settle();

    // Klik alat di daftar menyaring, klik lagi melepasnya.
    window.click("Codex, ");
    assert_eq!(window.state.tool.as_deref(), Some("codex"));
    window.answer();
    window.settle();
    assert_eq!(window.state.summary.as_ref().unwrap().tools.len(), 1);
    window.click("Codex, ");
    assert_eq!(window.state.tool, None);

    // Menu pilihan bisa dipakai dengan papan ketik saja.
    window.click("Alat");
    window.write("g");
    window.key(keys::ENTER);
    assert_eq!(window.state.tool.as_deref(), Some("gemini"));
    window.click("Alat");
    window.key(keys::ESCAPE);
    assert_eq!(window.state.tool.as_deref(), Some("gemini"));
}

#[test]
fn a_day_opens_by_the_hour_and_escape_returns() {
    let mut window = Window::new(&DARK);
    window.click("Hari");
    assert_eq!(window.state.grouping, Grouping::Day);
    let today = Local::now().date_naive();
    window.click(&window.ui.words.weekday(crate::usage::range::midnight(today)));
    assert_eq!(window.state.day, Some(today));
    window.answer();
    window.settle();
    assert!(window.state.summary.as_ref().unwrap().hourly && window.has("Tutup rincian"));
    window.key(keys::ESCAPE);
    assert_eq!(window.state.day, None);

    // Grafiknya juga bisa dibaca dengan panah lalu dibuka dengan Enter.
    window.answer();
    window.settle();
    let chart = window.ui.nodes.iter().find(|node| node.role == Role::Slider).unwrap().id;
    window.frame(Input { requests: vec![Request::Focus(chart)], ..Default::default() });
    window.key(keys::LEFT);
    window.key(keys::ENTER);
    assert_eq!(window.state.day, today.checked_sub_days(Days::new(1)));
}

#[test]
fn rows_open_and_sort_and_search() {
    let mut window = Window::new(&DARK);
    window.click("Rincian claude-opus-5-6");
    assert!(window.has("Token per permintaan"));
    window.click("Permintaan");
    window.click("Permintaan");
    let name = |window: &Window| {
        let known = window.ui.nodes.iter().find(|node| node.label.starts_with("Rincian ") && node.clickable);
        known.unwrap().label.clone()
    };
    let first = name(&window);
    window.click("Permintaan");
    assert_ne!(name(&window), first);
    window.click("Sesi");
    window.click("Saring daftar");
    window.write("kasir");
    assert_eq!(window.state.query, "kasir");
    assert!(name(&window).contains("aplikasi-kasir"));
    // Huruf yang diketik di isian tidak menjalankan pintasan.
    window.write("r,2");
    assert_eq!((window.state.view, window.state.dialog.clone()), (View::Tokens, None));
}

#[test]
fn accounts_are_managed_only_after_a_confirmation() {
    let mut window = Window::new(&DARK);
    window.write("5");
    window.commands();
    window.click("Cek ca•••an@contoh.id sekarang");
    assert_eq!(window.commands(), [Command::Check(Some("cadangan".into()))]);
    window.click("Pakai ca•••an@contoh.id di Codex");
    assert!(window.commands().is_empty());
    window.click("Batal");
    assert_eq!(window.state.dialog, None);
    window.click("Pakai ca•••an@contoh.id di Codex");
    window.click("Pakai akun ini");
    assert_eq!(window.commands(), [Command::Switch { tool: "codex".into(), account: "cadangan".into() }]);
    // Selama berjalan, dialognya tidak bisa ditutup.
    window.key(keys::ESCAPE);
    assert!(matches!(window.state.dialog, Some(Dialog::Switch(_))));
    window.state.attempt.busy = false;
    window.settle();
    window.key(keys::ESCAPE);
    assert_eq!(window.state.dialog, None);
    window.commands();

    window.click("Putuskan ca•••an@contoh.id");
    window.click("Putuskan");
    assert_eq!(window.commands(), [Command::Disconnect("cadangan".into())]);
    window.click("Cek otomatis untuk ca•••an@contoh.id");
    assert_eq!(window.commands(), [Command::SetAutoCheck("cadangan".into(), false)]);
}

#[test]
fn found_accounts_wait_for_a_choice() {
    let mut window = Window::new(&DARK);
    window.write("5");
    window.click("Tinjau akun");
    assert_eq!(window.state.dialog, Some(Dialog::Review));
    window.commands();
    window.click("b•••@contoh.id");
    assert!(window.find_disabled("Sambungkan 0 akun"));
    window.click("b•••@contoh.id");
    window.click("Sambungkan 1 akun");
    let wanted = Command::Decide { allowed: vec!["baru".into()], declined: Vec::new() };
    assert_eq!(window.commands(), [wanted]);
}

#[test]
fn keys_are_typed_hidden_and_forgotten_when_the_dialog_closes() {
    let mut window = Window::new(&DARK);
    window.write("5");
    window.click("Hubungkan akun");
    window.click("Codex: Langganan, Kunci API");
    window.commands();
    window.click("Nama, boleh kosong");
    window.write("kerja");
    window.click("Kunci");
    window.write("rahasia-123");
    assert!(!window.has("rahasia"), "kunci tidak boleh terbaca di layar");
    window.key(keys::ENTER);
    let sent = window.commands();
    assert!(matches!(&sent[..], [Command::Key { tool, name, key, url: None }]
        if tool == "openai-api" && name == "kerja" && key.0 == "rahasia-123"));
    assert!(!format!("{sent:?}").contains("rahasia"));
    window.state.attempt.busy = false;
    window.settle();
    window.key(keys::ESCAPE);
    assert_eq!((window.state.dialog.clone(), window.state.key.as_str()), (None, ""));
    assert!(window.commands().contains(&Command::LoginCancel));
}

#[test]
fn settings_are_found_changed_and_saved() {
    let mut window = Window::new(&DARK);
    window.write(",");
    assert_eq!(window.state.dialog, Some(Dialog::Settings));
    window.commands();
    window.click("Tampilan");
    window.click("Samarkan email");
    assert!(!window.state.settings().hide_emails);
    assert!(matches!(&window.commands()[..], [Command::SaveSettings(saved)] if !saved.hide_emails));

    window.click("Ukuran tampilan");
    window.key(keys::DOWN);
    window.key(keys::ENTER);
    assert_eq!(window.state.settings().zoom, 1.1);

    window.click("Umum");
    window.click("Bahasa");
    window.key(keys::DOWN);
    window.key(keys::ENTER);
    assert!(window.has("Back") && window.has("Language"));
    window.click("Language");
    window.key(keys::UP);
    window.key(keys::ENTER);

    window.click("Cari pengaturan");
    window.write("anggaran");
    window.click("Pemberitahuan");
    assert_eq!(window.state.tab, Tab::Alerts);
    window.click("Anggaran bulanan (USD)");
    window.frame(Input {
        keys: vec![Key { code: u16::from(b'A'), ctrl: true, shift: false }],
        ..Default::default()
    });
    window.write("1250,5");
    window.commands();
    // Menutup dialog tetap menyimpan angka yang baru diketik.
    window.key(keys::ESCAPE);
    assert_eq!(window.state.settings().monthly_budget, Some(1250.5));
}

#[test]
fn prices_are_filled_one_after_another() {
    let mut window = Window::new(&DARK);
    let event = UsageEvent {
        key: "aneh".into(),
        tool: "opencode",
        model: "model-aneh".into(),
        ts: Local::now().timestamp_millis(),
        input: 2_000_000,
        ..Default::default()
    };
    db::events::upsert(&window.conn, &[event]).unwrap();
    window.load_prices();
    window.write(",");
    window.click("Harga model");
    window.click("Belum ada harga 2");
    window.commands();

    // Klik membuka isiannya, dan kursornya sudah siap di kotak pertama.
    window.click("Ubah harga model-tanpa-harga");
    window.write("2");
    window.key(keys::ENTER);
    window.write("8");
    window.key(keys::ENTER);
    let price = window.state.settings().prices["model-tanpa-harga"];
    assert_eq!((price.input, price.output, price.cache_read), (2.0, 8.0, 2.0));
    assert!(matches!(&window.commands()[..], [Command::SaveSettings(_)]));
    // Menyimpan langsung melanjutkan ke model berikutnya, dan empat angka bisa ditempel sekaligus.
    assert_eq!(window.state.price_edit.as_ref().unwrap().model, "model-aneh");
    window.write("3 / 15 / 0,3 / 3,75");
    assert!(window.has("bernilai US$6,00"));
    window.key(keys::ENTER);
    let price = window.state.settings().prices["model-aneh"];
    assert_eq!((price.output, price.cache_read, price.cache_write_1h), (15.0, 0.3, 3.75));
    assert_eq!(window.state.price_edit, None);
    assert!(window.has("Semua model yang Anda pakai sudah punya harga"));

    // Harga resmi yang ditimpa bisa dikembalikan.
    window.click("Dipakai");
    window.click("Ubah harga claude-opus-5-6");
    assert_eq!(window.state.price_edit.as_ref().unwrap().values, ["4", "20", "0,2", "5"]);
    // Angka lamanya sudah terpilih, jadi ketikan menggantikannya.
    window.write("7");
    assert_eq!(window.state.price_edit.as_ref().unwrap().values[0], "7");
    window.click("Salin dari");
    window.write("gpt-5.5");
    window.key(keys::ENTER);
    window.click("Simpan");
    assert!(window.state.settings().prices.contains_key("claude-opus-5-6"));
    window.click("Ubah harga claude-opus-5-6");
    window.click("Pakai harga resmi");
    assert!(!window.state.settings().prices.contains_key("claude-opus-5-6"));

    window.click("Tambah model");
    window.write("model-lokal");
    window.key(keys::TAB);
    window.write("0");
    window.key(keys::ENTER);
    window.write("0");
    window.key(keys::ENTER);
    assert_eq!(window.state.settings().prices["model-lokal"].output, 0.0);
    window.commands();
    window.click("Sinkronkan harga");
    assert_eq!(window.commands(), [Command::RefreshPrices]);
}

#[test]
fn settings_are_a_page_that_every_tab_and_escape_leave() {
    let mut window = Window::new(&DARK);
    window.write(",");
    window.click("Biaya");
    assert_eq!((window.state.dialog.clone(), window.state.view), (None, View::Cost));
    window.write(",");
    window.click("Kembalikan ke bawaan");
    assert_eq!(window.state.dialog, Some(Dialog::Reset));
    window.key(keys::ESCAPE);
    assert!(window.state.settings().hide_emails);
    window.click("Kembalikan ke bawaan");
    window.click("Kembalikan ke bawaan");
    assert_eq!(
        (window.state.settings().hide_emails, window.state.dialog.clone()),
        (false, Some(Dialog::Settings))
    );
    window.key(keys::ESCAPE);
    assert_eq!(window.state.dialog, None);
    // Tombol jendela tetap bisa diklik walau ada dialog.
    window.write("?");
    window.commands();
    let area = window.ui.nodes.iter().find(|node| node.label == "Tutup jendela").unwrap().area;
    let mouse = Some((area.x + 5.0, area.y + 5.0));
    window.frame(Input { mouse, pressed: true, down: true, ..Default::default() });
    window.frame(Input { mouse, released: true, ..Default::default() });
    assert_eq!(window.commands(), [Command::Close]);
    assert_eq!(window.state.dialog, Some(Dialog::Shortcuts));
}

#[test]
fn updates_and_windows_permissions_have_their_own_pages() {
    let mut window = Window::new(&DARK);
    window.write(",");
    window.click("Pembaruan");
    window.commands();
    window.click("Pasang pembaruan otomatis");
    window.click("Beri tahu saat ada versi baru");
    assert!(window.state.settings().auto_update && !window.state.settings().notify_updates);
    window.click("Cek versi baru otomatis");
    assert!(window.find_disabled("Pasang pembaruan otomatis"));
    window.commands();
    window.click("Pasang versi 9.1.0");
    assert_eq!(window.commands(), [Command::InstallUpdate]);

    window.click("Izin Windows");
    window.commands();
    window.click("Atur Notifikasi di Windows");
    window.click("Berjalan saat komputer menyala");
    let page = crate::permissions::Page::Notifications;
    assert_eq!(window.commands(), [Command::OpenWindowsSettings(page), Command::SetAutostart(true)]);
}

#[test]
fn the_palette_works_with_the_keyboard_alone() {
    let mut window = Window::new(&DARK);
    let open = Key { code: u16::from(b'K'), ctrl: true, shift: false };
    window.frame(Input { keys: vec![open], ..Default::default() });
    window.settle();
    window.write("kasir");
    window.key(keys::ENTER);
    assert_eq!(
        (window.state.dialog.clone(), window.state.project.as_deref()),
        (None, Some("C:/kerja/aplikasi-kasir"))
    );
    window.frame(Input { keys: vec![open], ..Default::default() });
    window.settle();
    assert_eq!(window.state.palette_query, "");
    window.key(keys::DOWN);
    window.key(keys::DOWN);
    window.key(keys::ENTER);
    assert_eq!(window.state.view, View::Cost);
}

/// Jendela yang tidak disentuh tidak boleh terus menggambar, karena itu menghabiskan CPU.
#[test]
fn an_untouched_window_comes_to_rest() {
    let mut window = Window::new(&DARK);
    window.ui.still = false;
    let screens = [
        (View::Overview, None),
        (View::Tokens, None),
        (View::Cost, None),
        (View::Limits, None),
        (View::Connections, None),
        (View::Context, None),
        (View::Tokens, Some(Dialog::Settings)),
        (View::Tokens, Some(Dialog::Palette)),
        (View::Tokens, Some(Dialog::Connect)),
    ];
    for (view, dialog) in screens {
        (window.state.view, window.state.dialog) = (view, dialog.clone());
        // Dua detik cukup untuk semua animasi masuk, dan jatuh di luar denyut titik hijau.
        window.clock = (window.clock / 4.0).ceil() * 4.0 - 0.5;
        for _ in 0..45 {
            window.clock += 0.05;
            window.frame(Input::default());
        }
        assert!(!window.ui.moving && !window.ui.dirty, "{view:?} {dialog:?} terus bergerak");
    }
}

/// Setiap bagian yang bisa diklik harus punya nama, terjangkau Tab, dan tidak keluar dari jendela.
#[test]
fn everything_clickable_is_named_and_reachable() {
    let mut window = Window::new(&LIGHT);
    let dialogs =
        [None, Some(Dialog::Settings), Some(Dialog::Connect), Some(Dialog::Review), Some(Dialog::Shortcuts)];
    let tabs = TABS;
    let mut screens: Vec<(View, Option<Dialog>, Tab)> = Vec::new();
    screens.extend(View::ALL.map(|view| (view, None, Tab::General)));
    screens.extend(tabs.map(|tab| (View::Tokens, dialogs[1].clone(), tab)));
    screens.extend(dialogs[2..].iter().map(|dialog| (View::Connections, dialog.clone(), Tab::General)));
    for (view, dialog, tab) in screens {
        (window.state.view, window.state.dialog, window.state.tab) = (view, dialog.clone(), tab);
        window.settle();
        let place = format!("{view:?} {dialog:?} {tab:?}");
        let mut seen = std::collections::HashSet::new();
        for node in &window.ui.nodes {
            assert!(!node.clickable || !node.label.trim().is_empty(), "{place}: {node:?}");
            assert!(node.area.x >= -1.0 && node.area.right() <= window.ui.size.0 + 1.0, "{place}: {node:?}");
            assert!(seen.insert(node.id) || !node.clickable, "{place}: pengenal ganda {node:?}");
        }
        let top = window.ui.nodes.iter().map(|node| node.layer).max().unwrap();
        let mut left: std::collections::HashSet<u64> = window
            .ui
            .nodes
            .iter()
            .filter(|node| {
                node.layer == top && node.clickable && !node.disabled && node.role != Role::RadioButton
            })
            .map(|node| node.id)
            .collect();
        for _ in 0..left.len() + 12 {
            window.frame(Input {
                keys: vec![Key { code: keys::TAB, ctrl: false, shift: false }],
                ..Default::default()
            });
            left.remove(&window.ui.focus.unwrap());
        }
        let missed: Vec<_> = window.ui.nodes.iter().filter(|node| left.contains(&node.id)).collect();
        assert!(missed.is_empty(), "{place}: {missed:#?}");
    }
}

impl Window {
    fn find_disabled(&self, label: &str) -> bool {
        self.ui.nodes.iter().any(|node| node.label == label && node.disabled)
    }

    fn save(&self, name: &str) {
        let folder = std::path::PathBuf::from(std::env::var("TOKKI_SHOTS").unwrap());
        let (width, height) = self.ui.canvas.size();
        let bytes: Vec<u8> = self.ui.canvas.pixels().iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
        std::fs::write(folder.join(format!("{name}-{width}x{height}.bgra")), bytes).unwrap();
    }
}

/// Biaya satu bingkai: `cargo test --release costs_of_a_frame -- --ignored --nocapture`
#[test]
#[ignore = "pengukuran"]
fn costs_of_a_frame() {
    let mut window = Window::new(&DARK);
    for (view, dialog) in [
        (View::Overview, None),
        (View::Tokens, None),
        (View::Connections, None),
        (View::Tokens, Some(Dialog::Settings)),
    ] {
        (window.state.view, window.state.dialog) = (view, dialog.clone());
        window.settle();
        let start = std::time::Instant::now();
        for _ in 0..50 {
            window.frame(Input::default());
        }
        println!("{view:?} {dialog:?}: {:.1} ms", start.elapsed().as_secs_f64() * 20.0);
    }
}

/// Menyimpan gambar semua layar: `TOKKI_SHOTS=<folder> cargo test draws_every_screen -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn draws_every_screen() {
    for (theme, prefix) in [(&DARK, "gelap"), (&LIGHT, "terang")] {
        let mut window = Window::new(theme);
        window.state.change(|settings| {
            settings.project_budgets.insert("C:/kerja/toko-daring".into(), 90_000.0);
            settings.project_budgets.insert("C:/kerja/situs-profil".into(), 400.0);
        });
        for view in View::ALL {
            window.state.view = view;
            window.settle();
            window.save(&format!("{prefix}-{}", view.name()));
            window.frame(Input { mouse: Some((600.0, 500.0)), wheel: -5000.0, ..Default::default() });
            window.settle();
            window.save(&format!("{prefix}-{}-bawah", view.name()));
        }
        window.state.view = View::Tokens;
        let tabs = TABS;
        for tab in tabs {
            (window.state.dialog, window.state.tab) = (Some(Dialog::Settings), tab);
            window.settle();
            window.save(&format!("{prefix}-atur-{tab:?}"));
        }
        window.state.tab = Tab::Prices;
        window.settle();
        window.click("Ubah harga claude-opus-5-6");
        window.save(&format!("{prefix}-atur-isian"));
        window.state.price_edit = None;
        for (name, dialog) in [
            ("hubungkan", Dialog::Connect),
            ("tinjau", Dialog::Review),
            ("ganti", Dialog::Switch("cadangan".into())),
            ("palet", Dialog::Palette),
            ("pintasan", Dialog::Shortcuts),
            ("peta", Dialog::Bubbles),
            ("putar", Dialog::Bubbles),
            ("sesi", Dialog::Session("sesi-0-0".into(), "claude".into())),
        ] {
            window.state.dialog = Some(dialog);
            window.settle();
            window.answer();
            window.state.bubbles.step = (name == "putar").then_some(3);
            window.settle();
            window.save(&format!("{prefix}-{name}"));
        }
        for brand in super::parts::BRANDS
            .iter()
            .filter(|brand| ["Claude", "Gemini", "Custom API"].contains(&brand.name))
        {
            (window.state.dialog, window.state.brand) = (Some(Dialog::Connect), Some(brand));
            window.settle();
            window.save(&format!("{prefix}-hubungkan-{}", brand.name));
        }
        (window.state.dialog, window.state.brand) = (None, None);
        window.settle();
        window.click("Alat");
        window.save(&format!("{prefix}-pilihan"));
        window.key(keys::ESCAPE);
        window.frame(Input { mouse: Some((800.0, 330.0)), ..Default::default() });
        window.frame(Input { mouse: Some((800.0, 330.0)), ..Default::default() });
        window.save(&format!("{prefix}-sorot"));
        window.state.view = View::Overview;
        window.frame(Input { mouse: Some((600.0, 500.0)), wheel: 5000.0, ..Default::default() });
        window.settle();
        for (name, mouse) in
            [("porsi", (420.0, 490.0)), ("batang", (500.0, 780.0)), ("titik", (770.0, 380.0))]
        {
            for _ in 0..3 {
                window.frame(Input { mouse: Some(mouse), ..Default::default() });
            }
            window.save(&format!("{prefix}-overview-{name}"));
        }
        window.state.view = View::Tokens;
        window.settle();
        window.state.project = Some("tidak-ada".into());
        window.answer();
        window.settle();
        window.save(&format!("{prefix}-kosong"));
    }
}

#[test]
fn an_account_can_be_removed_and_brought_back() {
    let mut window = Window::new(&DARK);
    window.write("5");
    window.commands();
    window.click("Hapus ca•••an@contoh.id");
    assert!(window.commands().is_empty());
    window.click("Hapus");
    assert_eq!(window.commands(), [Command::Remove("cadangan".into())]);
    window.state.removed_accounts = 2;
    window.settle();
    window.click("Kembalikan 2 akun yang dihapus");
    assert_eq!(window.commands(), [Command::RestoreAccounts]);
}

#[test]
fn a_tool_and_a_server_can_be_disconnected_and_added_again() {
    let mut window = Window::new(&DARK);
    window.write("5");
    window.commands();
    window.click("Putuskan Claude Code");
    assert!(window.state.is_off("claude"));
    window.click("Putuskan Ollama");
    assert!(window.state.is_off("port:11434"));
    window.commands();
    window.click("Tambahkan Ollama");
    assert!(!window.state.is_off("port:11434"));
    // Lognya dibaca lagi segera setelah alatnya ditambahkan.
    window.commands();
    window.click("Tambahkan Claude Code");
    assert!(window.commands().contains(&Command::Rescan) && !window.state.is_off("claude"));
}

#[test]
fn a_new_version_installs_from_inside_the_window() {
    let mut window = Window::new(&DARK);
    window.state.updates.available = Some("9.0.0".into());
    window.state.updates.installed = true;
    window.settle();
    window.commands();
    window.click("Versi 9.0.0 tersedia");
    assert_eq!(window.state.dialog, Some(Dialog::Update));
    window.click("Pasang sekarang");
    assert_eq!(window.commands(), [Command::InstallUpdate]);
    // Selama mengunduh, dialognya tidak bisa ditutup.
    window.key(keys::ESCAPE);
    assert_eq!(window.state.dialog, Some(Dialog::Update));
    (window.state.updates.installing, window.state.updates.error) = (false, Some("checksum"));
    window.settle();
    window.click("Batal");
    assert_eq!(window.state.dialog, None);
}

#[test]
fn every_listed_shortcut_does_something() {
    let mut window = Window::new(&DARK);
    window.commands();
    window.write("c");
    assert_eq!(window.commands(), [Command::Check(None)]);
    let days = window.state.days;
    window.write("]");
    assert!(window.state.days > days);
    window.write("[");
    assert_eq!(window.state.days, days);
    window.commands();
    window.write("e");
    assert!(matches!(window.commands()[..], [Command::Export(_)]));
    window.write("n");
    assert_eq!(window.state.dialog, Some(Dialog::Connect));
    window.key(keys::ESCAPE);
    window.write("/");
    assert_eq!(window.state.dialog, Some(Dialog::Palette));
}

#[test]
fn every_ai_offers_a_way_in_and_custom_needs_an_address() {
    let mut window = Window::new(&DARK);
    window.write("n");
    window.click("Claude: Langganan, Kunci API");
    window.commands();
    window.click("Masuk lewat browser");
    assert_eq!(window.commands(), [Command::Login { tool: "claude".into(), account: None }]);
    window.state.attempt = Default::default();
    window.settle();
    window.click("Semua AI");
    window.click("Gemini: Kunci API, Otomatis");
    assert!(window.has("Pemakaian Gemini CLI dihitung sendiri"));
    window.click("Semua AI");
    window.click("Cari AI");
    window.write("custom");
    window.click("Custom API: Kunci API");
    window.commands();
    window.click("Kunci");
    window.write("rahasia");
    window.key(keys::ENTER);
    assert!(window.commands().is_empty(), "tanpa alamat tidak ada yang dikirim");
    window.click("Alamat API");
    window.write("https://contoh.id/v1");
    window.key(keys::ENTER);
    assert!(matches!(&window.commands()[..], [Command::Key { tool, name, url: Some(url), .. }]
        if tool == "custom-api" && name == "Kunci 1" && url == "https://contoh.id/v1"));
}

#[test]
fn a_working_tool_without_an_account_is_named_and_can_be_connected() {
    let mut window = Window::new(&DARK);
    let mut accounts: Vec<_> = window.state.accounts.as_ref().unwrap().to_vec();
    for account in accounts.iter_mut().filter(|one| one.tool == "claude" && one.active) {
        (account.allowed, account.status) = (Some(false), "declined".into());
    }
    let wanted = accounts.iter().find(|one| one.tool == "claude" && one.active).unwrap().id.clone();
    window.state.accounts = Some(accounts.into());
    window.write("4");
    window.commands();
    assert!(window.has("Claude Code sedang bekerja, tetapi akunnya belum disambungkan"));
    window.click("Sambungkan");
    assert_eq!(window.commands(), [Command::Decide { allowed: vec![wanted], declined: Vec::new() }]);
}

#[test]
fn a_local_gateway_needs_no_key_and_typing_can_be_undone() {
    let mut window = Window::new(&DARK);
    window.write("n");
    window.click("OmniRoute: Kunci API");
    window.commands();
    window.click("Alamat API");
    window.write("x");
    assert!(window.state.key_url.ends_with('x'));
    window.frame(Input {
        keys: vec![super::super::ui::Key { code: u16::from(b'Z'), ctrl: true, shift: false }],
        ..Default::default()
    });
    assert_eq!(window.state.key_url, "http://localhost:20128/v1");
    window.key(keys::ENTER);
    assert!(matches!(&window.commands()[..], [Command::Key { tool, name, key, url: Some(url) }]
        if tool == "custom-api" && name == "OmniRoute" && key.0 == "lokal" && url.contains("20128")));
}

#[test]
fn the_dialog_closes_by_itself_once_the_account_is_connected() {
    let mut window = Window::new(&DARK);
    window.write("n");
    window.click("Claude: Langganan, Kunci API");
    window.click("Masuk lewat browser");
    window.commands();
    super::connect::finish(&mut window.state, "claude", Err("loginIncomplete".into()));
    window.settle();
    assert_eq!(window.state.dialog, Some(Dialog::Connect), "kegagalan harus sempat dibaca");
    super::connect::finish(&mut window.state, "claude", Ok(true));
    window.settle();
    assert_eq!(window.state.dialog, None);
    assert!(window.commands().contains(&Command::LoadAccounts));
}

#[test]
fn a_new_version_is_found_and_offered_in_about() {
    let mut window = Window::new(&DARK);
    (window.state.updates.available, window.state.updates.checked_at) = (None, Some(0));
    window.write(",");
    window.commands();
    window.click("Tentang");
    assert_eq!(window.commands(), [Command::CheckUpdate]);
    window.state.updates.job = super::model::Job::Idle;
    (window.state.updates.available, window.state.updates.checked_at) =
        (Some("9.0.0".into()), Some(crate::paths::now_ms()));
    window.settle();
    window.click("Pembaruan");
    window.click("Tentang");
    assert!(window.commands().is_empty(), "baru saja dicek");
    window.click("Pasang versi 9.0.0");
    assert_eq!(window.state.dialog, Some(Dialog::Update));
}

#[test]
fn the_mascot_can_be_shown_from_its_page() {
    let mut window = Window::new(&DARK);
    window.write(",");
    window.click("Maskot");
    window.commands();
    window.click("Tampilkan sekarang");
    assert_eq!(window.commands(), [Command::ShowMascot]);
}

#[test]
fn the_mascot_button_follows_what_is_on_screen() {
    let mut window = Window::new(&DARK);
    window.commands();
    window.click("Tampilkan maskot");
    assert_eq!(window.commands(), [Command::ToggleMascot]);
    window.state.mascot_shown = true;
    window.settle();
    window.click("Sembunyikan maskot");
    window.write("m");
    assert_eq!(window.commands(), [Command::ToggleMascot, Command::ToggleMascot]);
}

#[test]
fn asking_for_an_update_always_checks() {
    let mut window = Window::new(&DARK);
    // Baru saja dicek, dan cek otomatisnya mati: permintaan langsung tetap dijalankan.
    window.state.updates.checked_at = Some(crate::paths::now_ms());
    window.state.change(|settings| settings.check_updates = false);
    window.commands();
    window.write("u");
    assert_eq!(window.state.dialog, Some(Dialog::Settings));
    assert_eq!(window.commands(), [Command::CheckUpdate]);
    window.write("u");
    assert!(window.commands().is_empty(), "masih mengecek");
    window.state.updates.job = super::model::Job::Idle;
    window.settle();
    window.click("Tentang");
    window.commands();
    window.click("Cek pembaruan");
    assert_eq!(window.commands(), [Command::CheckUpdate]);
}

#[test]
fn the_taskbar_text_has_its_own_page_and_switch() {
    let mut window = Window::new(&DARK);
    let before = window.state.settings().taskbar;
    window.write("t");
    assert_eq!(window.state.settings().taskbar, !before);
    window.write(",");
    window.click("Taskbar");
    window.click("Tampilkan pemakaian di taskbar");
    assert_eq!(window.state.settings().taskbar, before);
}

#[test]
fn the_overview_leads_to_a_tool_a_day_and_a_decision() {
    let mut window = Window::new(&DARK);
    window.write("1");
    window.commands();
    // Akun yang menunggu bisa langsung diputuskan dari sini.
    window.click("Setujui: Cek limit akun Codex ini?");
    let wanted = Command::Decide { allowed: vec!["baru".into()], declined: Vec::new() };
    assert_eq!(window.commands(), [wanted]);
    window.click("Tolak: Cek limit akun Codex ini?");
    let wanted = Command::Decide { allowed: Vec::new(), declined: vec!["baru".into()] };
    assert_eq!(window.commands(), [wanted]);
    assert!(window.has("Claude Code: Jatah mingguan hampir habis"));

    // Menyorot satu bagian mengganti angka besarnya, dan mengekliknya membuka rinciannya.
    let area = window.find("Codex, ").area;
    let mouse = Some((area.x + 5.0, area.y + 5.0));
    window.frame(Input { mouse, ..Default::default() });
    assert_eq!(window.state.slice, Some(2));
    window.frame(Input { mouse, ..Default::default() });
    assert!(window.has("token dari Codex · 7 hari"));
    window.settle();
    assert_eq!(window.state.slice, None);
    window.click("Codex, ");
    assert_eq!((window.state.view, window.state.tool.as_deref()), (View::Tokens, Some("codex")));
}

#[test]
fn the_overview_opens_days_but_groups_long_ranges_by_week() {
    let mut window = Window::new(&DARK);
    window.write("1");
    let chart =
        |window: &Window| window.ui.nodes.iter().find(|node| node.role == Role::Slider).unwrap().clone();
    window.click("90 hari");
    window.answer();
    window.settle();
    assert!(window.has("Token per minggu"));
    assert_eq!(chart(&window).range, Some([12.0, 0.0, 12.0]));
    window.click("7 hari");
    window.answer();
    window.settle();
    let id = chart(&window).id;
    window.frame(Input { requests: vec![Request::Focus(id)], ..Default::default() });
    window.key(keys::LEFT);
    window.key(keys::ENTER);
    let yesterday = Local::now().date_naive().checked_sub_days(Days::new(1));
    assert_eq!((window.state.view, window.state.day), (View::Overview, yesterday));
}

#[test]
fn the_theme_changes_from_the_title_bar() {
    let mut window = Window::new(&DARK);
    window.commands();
    window.click("Ganti ke tema terang");
    assert_eq!(window.state.settings().theme, "light");
    assert!(matches!(&window.commands()[..], [Command::SaveSettings(saved)] if saved.theme == "light"));
}

#[test]
fn sessions_and_the_budget_lead_to_their_own_pages() {
    let mut window = Window::new(&DARK);
    window.write("1");
    assert!(window.has("Sesi 24 jam terakhir") && window.has("US$512,40 dari US$900,00"));
    window.click("aplikasi-kasir, Codex");
    assert!(matches!(&window.state.dialog, Some(Dialog::Session(_, tool)) if tool == "codex"));
    window.answer();
    window.settle();
    assert!(window.has("Isi konteks dari waktu ke waktu") && window.has("gpt-6.3-astra: "));
    window.click("Lihat proyek");
    let project = window.state.project.clone();
    assert_eq!((window.state.view, project.as_deref()), (View::Tokens, Some("C:/kerja/aplikasi-kasir")));
    window.state.project = None;
    window.answer();
    window.write("1");
    window.click("Ubah anggaran");
    assert_eq!((window.state.dialog.clone(), window.state.tab), (Some(Dialog::Settings), Tab::Alerts));
}

#[test]
fn the_globe_follows_the_hand_and_springs_back() {
    let mut window = Window::new(&DARK);
    window.write("1");
    // Letak bola mengikuti lebar jendela uji, 1240 piksel.
    let at = |x: f32| Some((x, 500.0));
    window.frame(Input { mouse: at(900.0), pressed: true, down: true, ..Default::default() });
    window.frame(Input { mouse: at(800.0), down: true, ..Default::default() });
    let turn = window.state.globe.turn.expect("bolanya ikut bergeser");
    window.frame(Input { mouse: at(700.0), down: true, ..Default::default() });
    assert!(window.state.globe.turn.unwrap() > turn);
    window.frame(Input { mouse: at(700.0), released: true, ..Default::default() });
    assert!(window.state.globe.turn.is_some() && window.state.globe.grab.is_none());
    assert_eq!(window.state.view, View::Overview, "menggeser bukan mengeklik");
    window.settle();
    assert_eq!(window.state.globe.turn, None);
}

#[test]
fn a_bubble_follows_the_hand_springs_back_and_opens() {
    let mut window = Window::new(&DARK);
    window.write("6");
    window.click("Peta gelembung");
    assert_eq!(window.state.dialog, Some(Dialog::Bubbles));
    let homes = window.state.bubbles.bodies.clone();
    assert!(homes.len() > 3);
    // Mencari satu gelembung di sekitar tengah dialognya.
    let mut at = (0.0, 0.0);
    'search: for y in 0..20 {
        for x in 0..40 {
            at = (400.0 + x as f32 * 12.0, 360.0 + y as f32 * 12.0);
            window.frame(Input { mouse: Some(at), pressed: true, down: true, ..Default::default() });
            if window.state.bubbles.grab.is_some() {
                break 'search;
            }
            window.frame(Input { mouse: Some(at), released: true, ..Default::default() });
        }
    }
    let key = window.state.bubbles.grab.expect("ada gelembung di bawah kursor").key;
    let moved = Some((at.0 + 60.0, at.1 + 10.0));
    window.frame(Input { mouse: moved, down: true, ..Default::default() });
    window.frame(Input { mouse: moved, down: true, ..Default::default() });
    assert!((window.state.bubbles.bodies[&key][0] - homes[&key][0]).abs() > 30.0, "tidak ikut bergeser");
    window.frame(Input { mouse: moved, released: true, ..Default::default() });
    assert_eq!(window.state.dialog, Some(Dialog::Bubbles), "menggeser bukan mengeklik");
    window.settle();
    assert_eq!(window.state.bubbles.bodies, homes);
    window.frame(Input { mouse: Some(at), pressed: true, down: true, ..Default::default() });
    window.frame(Input { mouse: Some(at), released: true, ..Default::default() });
    assert_eq!((window.state.view, window.state.dialog.clone()), (View::Tokens, None));
}

#[test]
fn the_map_plays_from_empty_to_full() {
    let mut window = Window::new(&DARK);
    window.write("6");
    window.click("Peta gelembung");
    window.answer();
    window.settle();
    window.click("Putar dari awal");
    assert!(window.state.bubbles.is_playing || window.state.bubbles.step.is_none());
    window.state.bubbles.is_playing = false;
    window.state.bubbles.step = Some(0);
    window.settle();
    assert!(window.has("token · sampai "));
    window.state.bubbles.is_playing = true;
    for _ in 0..1500 {
        window.frame(Input::default());
    }
    // Di akhir, petanya kembali menampilkan seluruh rentangnya.
    assert_eq!((window.state.bubbles.is_playing, window.state.bubbles.step), (false, None));
}

#[test]
fn a_reminder_is_written_checked_and_removed() {
    let mut window = Window::new(&DARK);
    (window.state.dialog, window.state.tab) = (Some(Dialog::Settings), Tab::Reminders);
    window.settle();
    window.click("Isi pengingat");
    window.write("Minum obat");
    window.click("Jam, misalnya 09:30");
    window.write("9.30");
    window.click("Tambah");
    let all = window.state.settings().reminders.clone();
    assert_eq!((all.len(), all[0].text.as_str(), all[0].time.as_str()), (1, "Minum obat", "09:30"));
    assert!(window.has("Minum obat") && window.state.reminder.text.is_empty());
    window.click("Isi pengingat");
    window.write("Salah jam");
    window.click("Jam, misalnya 09:30");
    window.write("25:99");
    window.click("Tambah");
    assert!(window.has("Tulis jamnya seperti 09:30.") && window.state.settings().reminders.len() == 1);
    window.click("Hapus Minum obat");
    assert!(window.state.settings().reminders.is_empty());
}

#[test]
fn talks_are_searched_only_on_request() {
    let mut window = Window::new(&DARK);
    window.write("6");
    window.commands();
    window.click("Kata yang dicari");
    window.write("mangga");
    assert!(!window.commands().iter().any(|one| matches!(one, Command::SearchTalks(_))));
    window.key(keys::ENTER);
    assert!(window.commands().contains(&Command::SearchTalks("mangga".into())));
    let talk = Talk {
        session: "sesi-0-0".into(),
        tool: "claude".into(),
        project: "C:/kerja/toko-daring".into(),
        at: 0,
        mine: true,
        text: "harga mangga naik".into(),
        count: 3,
    };
    (window.state.is_searching, window.state.talks) = (false, Some(("mangga".into(), vec![talk])));
    window.settle();
    window.click("toko-daring, Claude Code · Anda");
    assert!(matches!(&window.state.dialog, Some(Dialog::Session(session, _)) if session == "sesi-0-0"));
}

#[test]
fn context_and_memory_are_read_only_when_opened() {
    let mut window = Window::new(&DARK);
    window.commands();
    window.write("6");
    assert!(window.commands().contains(&Command::LoadContext));
    assert!(window.has("171K dari 200K token") && window.has("640K token"));
    window.click("Memori 1");
    assert!(window.has("harga-barang.md") && !window.has("AGENTS.md, "));
    window.click("Rincian harga-barang.md");
    let path = "C:/contoh/C:/kerja/toko-daring/harga-barang.md".to_owned();
    assert_eq!(window.commands(), [Command::ReadMemory(path.clone())]);
    let text = Preview { text: "Harga dalam rupiah.".into(), truncated: true };
    window.state.memory_open = Some((path.clone(), Some(Ok(text.into()))));
    window.settle();
    assert!(window.has("Harga dalam rupiah."));
    window.click("Tampilkan di folder");
    assert_eq!(window.commands(), [Command::RevealMemory(path)]);
    // Menutupnya melupakan isinya.
    window.click("Rincian harga-barang.md");
    assert!(window.state.memory_open.is_none());
    window.click("Cari nama, proyek, atau isi");
    window.write("tidak ada");
    assert_eq!(window.commands(), [Command::SearchMemory("tidak ada".into())]);
    assert!(window.has("Tidak ada berkas yang cocok"));
}

#[test]
fn memory_is_found_by_its_content_and_marked_when_untidy() {
    let mut window = Window::new(&DARK);
    window.write("6");
    window.click("Cari nama, proyek, atau isi");
    window.write("rupiah");
    assert!(window.has("Tidak ada berkas yang cocok"));
    let path = "C:/contoh//CLAUDE.md".into();
    window.state.memory_hits =
        ("rupiah".into(), vec![Hit { path, text: "Harga ditulis dalam rupiah.".into() }]);
    window.settle();
    assert!(window.has("Harga ditulis dalam rupiah.") && !window.has("harga-barang.md"));
    window.state.memory_query.clear();
    window.settle();
    window.click("Perlu dirapikan 1");
    assert!(window.has("harga-barang.md, Isinya sama dengan berkas lain") && !window.has("CLAUDE.md, "));
}

#[test]
fn a_full_context_waits_for_the_user() {
    let mut window = Window::new(&DARK);
    window.state.sessions = context(crate::paths::now_ms()).sessions;
    window.write("1");
    // Yang batasnya tidak dikenal atau sudah lama ditinggalkan tidak ikut disebut.
    assert!(window.has("toko-daring: konteks hampir penuh. terpakai 86%"));
    assert!(!window.has("aplikasi-kasir: konteks"));
    window.click("Lihat: toko-daring: konteks hampir penuh");
    assert_eq!(window.state.view, View::Context);
}

#[test]
fn the_weekly_report_turns_its_pages_and_becomes_a_picture() {
    let mut window = Window::new(&DARK);
    window.write("1");
    window.commands();
    assert!(window.has("Laporan mingguan") && window.has("Proyek terbesar"));
    window.click("Minggu sebelumnya");
    assert_eq!(window.commands(), [Command::LoadReport(2)]);
    window.answer();
    window.settle();
    window.click("Simpan gambar");
    assert_eq!(window.commands(), [Command::SaveReport(2)]);
    window.click("Minggu berikutnya");
    assert_eq!(window.state.report_week, 1);
    window.answer();
    let report = window.state.report.clone().unwrap();
    let words = Words::new("id");
    let (pixels, width, height) = super::overview::report::image(&report, &LIGHT, words).unwrap();
    assert_eq!((width, height, pixels.len()), (2400, 744, 2400 * 744 * 4));
    let png = super::mascot_image::png(pixels, width, height).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    if let Ok(folder) = std::env::var("TOKKI_SHOTS") {
        std::fs::write(std::path::Path::new(&folder).join("laporan.png"), png).unwrap();
    }
}

#[test]
fn every_model_is_listed_and_opens_its_details() {
    let mut window = Window::new(&DARK);
    window.write("1");
    assert!(window.has("Model yang dipakai") && window.has("5 model dalam rentang ini"));
    // Garis waktu dan laporan juga menyebut modelnya.
    assert!(window.has("Claude Code · ") && window.has("claude-opus-5-6 ") && window.has("Model terbesar"));
    assert!(window.has("model-tanpa-harga, Codex, ") && window.has("Belum ada harga"));
    window.click("gpt-6.3-astra, Codex, ");
    assert_eq!((window.state.view, window.state.tool.as_deref()), (View::Tokens, Some("codex")));
    assert_eq!(window.state.model.as_deref(), Some("gpt-6.3-astra"));
}

#[test]
fn one_model_filters_every_page_until_another_tool_is_chosen() {
    let mut window = Window::new(&DARK);
    window.click("Model");
    window.write("claude-haiku");
    window.key(keys::ENTER);
    assert_eq!(window.state.model.as_deref(), Some("claude-haiku-5-5"));
    window.answer();
    window.settle();
    let summary = window.state.summary.clone().unwrap();
    assert_eq!((summary.models.len(), summary.tools.len()), (1, 1));
    assert!(summary.model_options.len() > 1);
    window.click("Claude Code, ");
    assert_eq!(window.state.model, None);
}

#[test]
fn another_model_is_compared_by_price_alone() {
    let mut window = Window::new(&DARK);
    window.write("3");
    window.answer();
    window.settle();
    assert!(window.has("Bandingkan model") && window.has("claude-haiku-5-5: ") && window.has("Hemat US$"));
    window.commands();
    window.click("Ganti");
    window.write("claude-opus");
    window.key(keys::ENTER);
    let wanted = Filter { model: Some("claude-opus-5-6".into()), ..window.state.filter() };
    assert_eq!(window.commands(), [Command::Compare(wanted)]);
    window.answer();
    window.click("50%");
    assert_eq!(window.state.compare_share, 50);
    window.click("Cari model lain");
    window.write("gpt-5.5");
    assert!(window.has("gpt-5.5: ") && !window.has("claude-haiku-5-5: US$"));
}

#[test]
fn a_project_gets_its_own_budget() {
    let mut window = Window::new(&DARK);
    window.write("3");
    window.click("Tambah proyek");
    window.write("situs");
    window.key(keys::ENTER);
    let path = "C:/kerja/situs-profil";
    let first = window.state.settings().project_budgets[path];
    assert!(first >= window.state.project_costs.iter().find(|one| one.0 == path).unwrap().1);
    window.click("Anggaran situs-profil (USD)");
    window.frame(Input {
        keys: vec![Key { code: u16::from(b'A'), ctrl: true, shift: false }],
        ..Default::default()
    });
    window.write("1");
    window.key(keys::ENTER);
    assert_eq!(window.state.settings().project_budgets[path], 1.0);
    window.write("1");
    window.state.view = View::Overview;
    window.settle();
    assert!(window.has("situs-profil: anggaran akan terlewati"));
    window.state.view = View::Cost;
    window.settle();
    window.click("Hapus anggaran situs-profil");
    assert!(window.state.settings().project_budgets.is_empty());
}
