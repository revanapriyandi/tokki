//! Keadaan jendela utama dan pekerjaan yang diminta pengguna.

use std::collections::HashSet;
use std::rc::Rc;

use chrono::NaiveDate;

use super::parts::Brand;
use crate::accounts::view::AccountView;
use crate::commands::Connections;
use crate::db::settings::Settings;
use crate::paths::now_ms;
use crate::permissions::{Page, Permissions};
use crate::sources::Progress;
use crate::state::Destination;
use crate::sync;
use crate::usage::live::LiveTool;
use crate::usage::predict::Forecasts;
use crate::usage::price_list::ModelPrice;
use crate::usage::range::Filter;
use crate::usage::summary::Summary;

const RECENT_CHECK_MS: i64 = 10 * 60 * 1000;
pub const RANGES: [u64; 5] = [1, 7, 30, 90, 365];
/// Sepadan dengan `LIVE_MS` di `live.rs`.
const LIVE_MS: i64 = 10 * 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    Tokens,
    Cost,
    Limits,
    Connections,
}

impl View {
    pub const ALL: [Self; 4] = [Self::Tokens, Self::Cost, Self::Limits, Self::Connections];

    pub fn name(self) -> &'static str {
        ["tokens", "cost", "limits", "connections"][self as usize]
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.name() == name)
    }

    pub fn shows_usage(self) -> bool {
        matches!(self, Self::Tokens | Self::Cost)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dialog {
    Palette,
    Settings,
    Shortcuts,
    Connect,
    Review,
    /// Mengonfirmasi akun yang akan dipakai alatnya.
    Switch(String),
    Disconnect(String),
    /// Mengonfirmasi akun yang hilang dari daftar.
    Remove(String),
    /// Mengonfirmasi versi baru yang dipasang sekarang.
    Update,
    /// Mengonfirmasi pengaturan kembali ke bawaan.
    Reset,
    /// Login ulang satu akun sedang ditunggu di browser.
    SignIn(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    General,
    Display,
    Taskbar,
    Alerts,
    Updates,
    Permissions,
    Prices,
    Sync,
    Accounts,
    Mascot,
    Shortcuts,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grouping {
    Model,
    Project,
    Session,
    Day,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Column {
    Label,
    Requests,
    Tokens,
    Cost,
}

/// Pekerjaan di luar antarmuka. Dijalankan di thread lain, dan hasilnya kembali sebagai `Change`.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    LoadSummary(Filter),
    LoadAccounts,
    LoadConnections,
    LoadExtras,
    LoadSync,
    LoadPrices,
    LoadSettings,
    LoadPermissions,
    SaveSettings(Box<Settings>),
    /// Tampilan dan rentang terakhir, diingat untuk pembukaan berikutnya.
    Remember(View, u64),
    Rescan,
    SyncNow,
    ReadEverythingAgain,
    RefreshPrices,
    OpenDataFolder,
    ExportSettings,
    ImportSettings,
    OpenSource,
    ReportIssue,
    Export(Filter),
    Check(Option<String>),
    SetAutoCheck(String, bool),
    Decide {
        allowed: Vec<String>,
        declined: Vec<String>,
    },
    Login {
        tool: String,
        account: Option<String>,
    },
    LoginCode(String),
    LoginCancel,
    File(String),
    Key {
        tool: String,
        name: String,
        key: Secret,
        /// Hanya untuk Custom API.
        url: Option<String>,
    },
    GithubStart,
    GithubOpen,
    GithubCancel,
    Switch {
        tool: String,
        account: String,
    },
    Disconnect(String),
    Remove(String),
    RestoreAccounts,
    Copy(String),
    SetAutostart(bool),
    CheckUpdate,
    InstallUpdate,
    OpenRelease,
    OpenWindowsSettings(Page),
    TestNotification,
    ShowMascot,
    ToggleMascot,
    PickMascot {
        clean: bool,
    },
    MakeMascot {
        path: std::path::PathBuf,
        clean: bool,
    },
    Minimize,
    Maximize,
    Close,
}

/// Kunci API yang tidak pernah ikut tercetak di log.
#[derive(Clone, PartialEq)]
pub struct Secret(pub String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("Secret")
    }
}

/// Hasil pekerjaan, dijalankan di thread jendela.
pub type Change = Box<dyn FnOnce(&mut State) + Send>;

/// Satu cara menghubungkan akun yang sedang berjalan atau baru selesai.
#[derive(Debug, Clone, Default)]
pub struct Attempt {
    pub busy: bool,
    pub message: String,
    pub failed: bool,
    /// Alat yang loginnya sedang ditunggu di browser.
    pub waiting: Option<String>,
    /// Halaman login, untuk disalin.
    pub page: String,
    pub copied: bool,
    pub code_failed: bool,
    /// Kode untuk dimasukkan di GitHub.
    pub github: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Job {
    #[default]
    Idle,
    Busy,
    Failed,
}

#[derive(Default)]
pub struct Updates {
    pub available: Option<String>,
    pub checked_at: Option<i64>,
    pub installed: bool,
    pub job: Job,
    pub installing: bool,
    pub error: Option<&'static str>,
}

/// Isian harga satu model yang sedang diubah.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PriceDraft {
    pub model: String,
    pub values: [String; 4],
    /// Modelnya diketik sendiri, belum ada di daftar.
    pub is_new: bool,
}

pub struct State {
    pub commands: Vec<Command>,
    /// `None` sebelum pengaturan pertama kali terbaca.
    pub settings: Option<Rc<Settings>>,
    pub settings_error: Option<String>,
    /// Simpanan yang belum selesai. Selama itu, perubahan dari luar tidak menimpa pilihan pengguna.
    pub saving: usize,

    pub view: View,
    pub days: u64,
    pub day: Option<NaiveDate>,
    pub tool: Option<String>,
    pub project: Option<String>,

    pub summary: Option<Rc<Summary>>,
    pub summary_error: Option<String>,
    /// Permintaan terakhir belum terjawab, jadi angka yang tampil masih milik saringan lama.
    pub loading: bool,
    pub turn: u64,
    pub accounts: Option<Rc<Vec<AccountView>>>,
    pub accounts_error: Option<String>,
    /// Akun yang dihapus dari daftar dan masih bisa dikembalikan.
    pub removed_accounts: usize,
    pub connections: Option<Rc<Connections>>,
    pub forecasts: Option<Rc<Forecasts>>,
    pub month_cost: Option<f64>,
    pub live: Vec<LiveTool>,
    pub progress: Option<Progress>,
    pub sync: Option<Rc<sync::Status>>,
    pub prices_at: Option<i64>,
    pub price_list: Option<Rc<Vec<ModelPrice>>>,
    /// Jumlah harga yang berubah pada sinkron terakhir.
    pub prices_changed: Option<usize>,
    pub autostart: bool,
    pub mascot_shown: bool,
    pub permissions: Option<Permissions>,
    pub updates: Updates,

    pub dialog: Option<Dialog>,
    pub maximized: bool,
    /// Jendela sedang dipakai. Bilah judulnya diredupkan saat tidak.
    pub is_active: bool,

    pub as_table: bool,
    pub hour: Option<usize>,
    pub grouping: Grouping,
    pub sort: Option<(Column, bool)>,
    pub opened: HashSet<String>,
    pub show_all: HashSet<&'static str>,
    pub query: String,
    pub exporting: bool,
    pub export_message: String,

    pub account_query: String,
    pub account_tool: Option<String>,
    pub account_group: usize,
    /// Akun yang ceknya diminta dari sini, beserta waktunya.
    pub checking: Vec<(String, i64)>,
    pub attempt: Attempt,
    /// AI yang dipilih di dialog Hubungkan akun. Kosong selama daftarnya masih tampil.
    pub brand: Option<&'static Brand>,
    pub brand_query: String,
    pub key_name: String,
    pub key_url: String,
    pub key: String,
    pub login_code: String,
    pub skipped: HashSet<String>,
    pub reviewed: bool,
    pub review_error: String,

    pub tab: Tab,
    pub settings_query: String,
    pub budget: Option<String>,
    pub price_edit: Option<PriceDraft>,
    pub price_filter: usize,
    pub price_query: String,
    /// Hasil ekspor atau impor pengaturan, dan apakah gagal.
    pub backup_note: Option<(String, bool)>,
    pub price_job: Job,
    pub sync_job: Job,
    pub palette_query: String,
    pub palette_cursor: usize,
    pub mascot_path: Option<std::path::PathBuf>,
    pub mascot_clean: bool,
    pub mascot_error: Option<&'static str>,
    pub mascot_picture: Option<Rc<super::mascot_image::Decoded>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            commands: Vec::new(),
            settings: None,
            settings_error: None,
            saving: 0,
            view: View::Tokens,
            days: 7,
            day: None,
            tool: None,
            project: None,
            summary: None,
            summary_error: None,
            loading: false,
            turn: 0,
            accounts: None,
            accounts_error: None,
            removed_accounts: 0,
            connections: None,
            forecasts: None,
            month_cost: None,
            live: Vec::new(),
            progress: None,
            sync: None,
            prices_at: None,
            price_list: None,
            prices_changed: None,
            autostart: false,
            mascot_shown: false,
            permissions: None,
            updates: Updates::default(),
            dialog: None,
            maximized: false,
            is_active: true,
            as_table: false,
            hour: None,
            grouping: Grouping::Model,
            sort: None,
            opened: HashSet::new(),
            show_all: HashSet::new(),
            query: String::new(),
            exporting: false,
            export_message: String::new(),
            account_query: String::new(),
            account_tool: None,
            account_group: 0,
            checking: Vec::new(),
            attempt: Attempt::default(),
            brand: None,
            brand_query: String::new(),
            key_name: String::new(),
            key_url: String::new(),
            key: String::new(),
            login_code: String::new(),
            skipped: HashSet::new(),
            reviewed: false,
            review_error: String::new(),
            tab: Tab::General,
            settings_query: String::new(),
            budget: None,
            price_edit: None,
            price_filter: 0,
            price_query: String::new(),
            backup_note: None,
            price_job: Job::Idle,
            sync_job: Job::Idle,
            palette_query: String::new(),
            palette_cursor: 0,
            mascot_path: None,
            mascot_clean: true,
            mascot_error: None,
            mascot_picture: None,
        }
    }
}

impl State {
    pub fn send(&mut self, command: Command) {
        self.commands.push(command);
    }

    pub fn settings(&self) -> Rc<Settings> {
        self.settings.clone().unwrap_or_default()
    }

    pub fn filter(&self) -> Filter {
        Filter { days: self.days, day: self.day, tool: self.tool.clone(), project: self.project.clone() }
    }

    /// Pengaturan adalah halaman penuh, bukan dialog di atas halaman lain.
    pub fn in_settings(&self) -> bool {
        matches!(self.dialog, Some(Dialog::Settings | Dialog::Reset))
    }

    /// Setiap tampilan mengingat letak gulirnya sendiri.
    pub fn scroll_key(&self) -> &'static str {
        if self.view.shows_usage() { "usage" } else { self.view.name() }
    }

    /// Memuat ulang setelah saringannya berganti.
    pub fn reload(&mut self) {
        self.loading = true;
        self.turn += 1;
        let filter = self.filter();
        self.send(Command::LoadSummary(filter));
        let (view, days) = (self.view, self.days);
        self.send(Command::Remember(view, days));
    }

    pub fn show_view(&mut self, view: View) {
        if self.in_settings() {
            self.open(None);
        }
        self.view = view;
        let days = self.days;
        self.send(Command::Remember(view, days));
    }

    pub fn show_days(&mut self, days: u64) {
        (self.days, self.day) = (days, None);
        self.reload();
    }

    /// Rentang yang lebih pendek atau lebih panjang dari sekarang.
    pub fn step_range(&mut self, longer: bool) {
        let at = RANGES.iter().position(|days| *days == self.days).unwrap_or(0);
        let next = if longer { at + 1 } else { at.wrapping_sub(1) };
        if let Some(days) = RANGES.get(next) {
            self.show_days(*days);
        }
    }

    pub fn show_day(&mut self, day: Option<NaiveDate>) {
        self.day = day;
        self.reload();
    }

    pub fn show_tool(&mut self, tool: Option<String>) {
        self.tool = tool;
        self.reload();
    }

    pub fn show_project(&mut self, project: Option<String>) {
        self.project = project;
        self.reload();
    }

    /// Dari pratinjau atau maskot.
    pub fn go(&mut self, to: Destination) {
        if to.view == "settings" {
            return self.open(Some(Dialog::Settings));
        }
        if to.view == "updates" {
            return self.seek_update();
        }
        if to.view == "update" {
            return self.open(Some(Dialog::Update));
        }
        self.view = View::named(&to.view).unwrap_or(self.view);
        self.open(None);
        (self.tool, self.project) = (to.tool, None);
        self.day = to.day.and_then(|day| day.parse().ok());
        self.reload();
    }

    pub fn refresh(&mut self) {
        self.send(Command::Rescan);
        self.send(Command::LoadConnections);
    }

    pub fn open(&mut self, dialog: Option<Dialog>) {
        if self.dialog == dialog {
            return;
        }
        match self.dialog.take() {
            // Menutup dialog berarti batal, jadi login di browser tidak ditunggu lagi.
            Some(Dialog::Connect | Dialog::SignIn(_)) => {
                self.send(Command::LoginCancel);
                self.send(Command::GithubCancel);
                (self.key, self.key_name, self.login_code) = Default::default();
                self.key_url.clear();
            }
            Some(Dialog::Settings) => {
                self.keep_budget();
                (self.price_edit, self.prices_changed, self.backup_note) = (None, None, None);
            }
            Some(Dialog::Review) => self.reviewed = true,
            _ => {}
        }
        match &dialog {
            Some(Dialog::Palette) => (self.palette_query, self.palette_cursor) = Default::default(),
            Some(Dialog::Settings) => self.enter_tab(self.tab),
            Some(Dialog::Connect | Dialog::Switch(_) | Dialog::SignIn(_)) => {
                self.attempt = Attempt::default();
                self.brand = None;
                self.brand_query.clear();
            }
            Some(Dialog::Review) => {
                self.skipped.clear();
                self.review_error.clear();
            }
            _ => {}
        }
        self.dialog = dialog;
    }

    /// Data sebuah kategori Pengaturan baru dimuat saat kategorinya dibuka.
    pub fn enter_tab(&mut self, tab: Tab) {
        self.keep_budget();
        if tab != Tab::Prices {
            self.price_edit = None;
        }
        self.tab = tab;
        match tab {
            Tab::Sync => self.send(Command::LoadSync),
            Tab::Prices => self.send(Command::LoadPrices),
            Tab::Permissions => self.send(Command::LoadPermissions),
            Tab::Updates | Tab::About => self.look_for_update(),
            _ => {}
        }
    }

    /// Yang membuka halaman ini ingin tahu versi terbarunya sekarang, bukan menunggu jadwal berikutnya.
    fn look_for_update(&mut self) {
        let is_fresh = self.updates.checked_at.is_some_and(|time| now_ms() - time < RECENT_CHECK_MS);
        if self.settings().check_updates && !is_fresh {
            self.check_update();
        }
    }

    pub fn check_update(&mut self) {
        if self.updates.job != Job::Busy {
            (self.updates.job, self.updates.error) = (Job::Busy, None);
            self.send(Command::CheckUpdate);
        }
    }

    /// Diminta langsung oleh pengguna, jadi selalu dicek, juga bila cek otomatisnya mati.
    pub fn seek_update(&mut self) {
        self.tab = Tab::Updates;
        self.open(Some(Dialog::Settings));
        self.check_update();
    }

    /// Menyimpan anggaran yang sedang diketik.
    pub fn keep_budget(&mut self) {
        let Some(text) = self.budget.take() else { return };
        let value = parse_number(&text).filter(|value| *value > 0.0);
        if value != self.settings().monthly_budget {
            self.change(|settings| settings.monthly_budget = value);
        }
    }

    /// Perubahan langsung tampil, lalu disimpan.
    pub fn change(&mut self, edit: impl FnOnce(&mut Settings)) {
        let mut settings = (*self.settings()).clone();
        edit(&mut settings);
        let settings = settings.sanitized();
        self.settings = Some(Rc::new(settings.clone()));
        self.saving += 1;
        self.send(Command::SaveSettings(Box::new(settings)));
    }

    pub fn is_off(&self, key: &str) -> bool {
        self.settings().disabled_sources.iter().any(|one| one == key)
    }

    /// Memutuskan atau menambahkan lagi sebuah alat, sumber log, atau server lokal.
    pub fn set_source(&mut self, key: &str, on: bool) {
        self.change(|settings| {
            settings.disabled_sources.retain(|one| one != key);
            if !on {
                settings.disabled_sources.push(key.to_owned());
            }
        });
    }

    pub fn install_update(&mut self) {
        if self.updates.installed {
            (self.updates.installing, self.updates.error) = (true, None);
            self.send(Command::InstallUpdate);
        } else {
            self.send(Command::OpenRelease);
        }
    }

    pub fn toggle_row(&mut self, key: &str) {
        if !self.opened.remove(key) {
            self.opened.insert(key.to_owned());
        }
    }

    pub fn toggle_all(&mut self, list: &'static str) {
        if !self.show_all.remove(list) {
            self.show_all.insert(list);
        }
    }

    pub fn live_now(&self, now: i64) -> Vec<LiveTool> {
        self.live.iter().filter(|one| now - one.last_used < LIVE_MS).cloned().collect()
    }

    pub fn account(&self, id: &str) -> Option<AccountView> {
        self.accounts.as_ref()?.iter().find(|account| account.id == id).cloned()
    }

    pub fn pending(&self) -> Vec<AccountView> {
        let accounts = self.accounts.iter().flat_map(|accounts| accounts.iter());
        accounts.filter(|account| account.status == "pending").cloned().collect()
    }

    /// Terbuka sendiri hanya sebelum ada keputusan apa pun. Setelah itu cukup pengingat di Koneksi.
    pub fn offer_review(&mut self) {
        let undecided = self.accounts.as_ref().is_some_and(|all| all.iter().all(|one| one.allowed.is_none()));
        if !self.reviewed && undecided && self.dialog.is_none() && !self.pending().is_empty() {
            self.open(Some(Dialog::Review));
        }
    }
}

/// Menerima koma maupun titik sebagai tanda desimal.
pub fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    text.parse::<f64>().ok().filter(|value| value.is_finite() && *value >= 0.0)
}
