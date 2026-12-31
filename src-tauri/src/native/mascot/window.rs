//! Jendela maskot: transparan, selalu di atas, dan hanya tubuhnya yang menangkap kursor.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use accesskit::Role;
use tauri::{AppHandle, Listener, Manager};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITOR_DEFAULTTOPRIMARY,
    MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::Controls::{
    TOOLTIPS_CLASSW, TTDT_INITIAL, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_SETDELAYTIME, TTS_ALWAYSTIP,
    TTS_NOPREFIX, TTTOOLINFOW, WM_MOUSELEAVE,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

use super::super::app::access::Bridge;
use super::super::app::limit_math::highest;
use super::super::app::mascot_image;
use super::super::app::window::animates;
use super::super::canvas::{Canvas, Rect};
use super::super::theme::{DARK, LIGHT, Theme};
use super::super::ui::{Input, Node, Request, Ui, id};
use super::super::words::Words;
use super::body::{Body, Errand, GRAVITY, Leap, SOLE};
use super::bubble::{self, Beside};
use super::face::Face;
use super::gpu::{Gpu, Image, shrink};
use super::laze::{self, Laze, Spot};
use super::model::{Model, UNIT, load};
use super::motion::{Motion, blink, blink_pace};
use super::nature::{self, Nature};
use super::orders::{Order, converse};
use super::rig::{PROFILE, walk_speed};
use super::signs::{self, Signs};
use super::speech;
use super::talk::{Occasion, Talk, idle_seconds};
use super::temper::{Temper, Wander, feeling, followed};
use super::{Emotion, Frame, Kind, Mood};
use crate::accounts::view::{self, AccountView};
use crate::companion;
use crate::db::{self, settings, settings::Settings};
use crate::level::{self, Level};
use crate::mascot::{self, Anchor, BUBBLE, MARGIN, RATIO};
use crate::paths::now_ms;
use crate::reminder::{self, Nudge};
use crate::state::{ACCOUNTS_CHANGED, AppState, USAGE_CHANGED};
use crate::taskbar;
use crate::usage::pricing::Prices;
use crate::usage::range::Filter;
use crate::usage::{live, summary};

const CLASS: PCWSTR = w!("TokkiMascot");
/// Data baru sudah siap di `FRESH`.
const WM_FRESH: u32 = WM_APP + 1;
const WM_REQUEST: u32 = WM_APP + 2;
/// Jawaban AI sudah siap di `REPLY`.
const WM_REPLY: u32 = WM_APP + 3;
/// Ada pengingat di `CALL`, atau komentar di `REMARK`.
const WM_CALL: u32 = WM_APP + 4;
const WM_REMARK: u32 = WM_APP + 5;
/// Pengingat yang tidak dijawab ditutup setelah penggunanya ada selama ini.
const UNANSWERED: f32 = 45.0;
/// Geseran sependek ini masih dianggap klik.
const DRAG: f32 = 4.0;
/// Baris limit di gelembungnya. Cukup untuk beberapa alat yang bekerja bersamaan.
pub const ROWS: usize = 4;
const POKE_SECONDS: f32 = 0.6;
/// Piksel logis per detik saat berjalan, untuk stiker yang tidak berkaki.
const HOPPING: f32 = 62.0;
/// Lama bangkit dari duduk sampai berdiri tegak, dan lama berdiri setelah sampai atau diletakkan.
const RISE: f32 = 0.55;
const STANDING: f32 = 5.0;
/// Jalan yang lebih pendek dari ini tampak seperti tersentak.
const SHORTEST_WALK: f32 = 40.0;
/// Seberapa cepat kepala dan langkahnya menyusul tujuannya.
const FOLLOW: f32 = 5.0;
/// Perasaan juga bergantung pada waktu, misalnya mengantuk setelah lama sepi.
const RELOAD: Duration = Duration::from_secs(60);
/// Jam gerak diulang sebelum pecahan detiknya terlalu kasar untuk gerak yang halus.
const EPOCH: f32 = 3600.0;
/// Jarak antarbingkai: penuh saat bergerak, separuh saat hanya bernapas, dan jarang bila digambar prosesor.
const PACE: f32 = 1.0 / 60.0;
const RESTING: f32 = 1.0 / 30.0;
const SLOW: f32 = 1.0 / 15.0;
/// Alat yang mencatat pemakaian selama ini terakhir dianggap sedang bekerja.
const WORKING_MS: i64 = 2 * 60_000;
/// Kerja yang lebih lama dari ini dirayakan saat selesai.
const LONG_WORK: f32 = 5.0 * 60.0;
/// Arah pandang ke layar laptopnya.
const READING: f32 = 0.55;

/// Alamat jendela yang sedang tampil.
static WINDOW: Mutex<Option<isize>> = Mutex::new(None);
static FRESH: Mutex<Option<Data>> = Mutex::new(None);
static REPLY: Mutex<Option<(String, Option<Order>)>> = Mutex::new(None);
static CALL: Mutex<Option<Nudge>> = Mutex::new(None);
static REMARK: Mutex<Option<String>> = Mutex::new(None);
static REQUESTS: Mutex<Vec<Request>> = Mutex::new(Vec::new());
static LOADING: AtomicBool = AtomicBool::new(false);
static AGAIN: AtomicBool = AtomicBool::new(false);

thread_local! {
    static SCENE: RefCell<Option<Scene>> = const { RefCell::new(None) };
}

/// Semua yang dibaca dari database, disiapkan di thread lain.
#[derive(Clone)]
pub struct Data {
    pub settings: Settings,
    pub accounts: Vec<AccountView>,
    /// Alat yang bekerja tetapi akunnya belum disambungkan, jadi limitnya tidak diketahui.
    pub unknown: Vec<String>,
    pub tokens: i64,
    pub cost: f64,
    /// Permintaan terakhir dari alat mana pun.
    pub last_used: i64,
    pub felt: Emotion,
    pub mood: Mood,
    pub level: Level,
    /// Berubah saat pengguna mengganti gambarnya.
    image: u64,
}

impl Data {
    fn worn(&self) -> Vec<&str> {
        level::worn_now(&self.settings, self.level)
    }

    fn load(app: &AppHandle) -> rusqlite::Result<Self> {
        let conn = db::open(&app.state::<AppState>().database)?;
        let settings = settings::load(&conn)?;
        let now = now_ms();
        let live = live::tools(&conn, now)?;
        let last_used = live.first().map_or(0, |one| one.last_used);
        let live: Vec<String> = live.into_iter().map(|one| one.tool).collect();
        let accounts = followed(view::list(&conn)?, &settings.mascot_account, &live);
        let unknown = live.into_iter().filter(|tool| !accounts.iter().any(|one| one.tool == tool)).collect();
        let prices = Prices::load(&conn, &settings.prices)?;
        let day = summary::build(&conn, &Filter { days: 1, ..Default::default() }, &prices)?;
        let is_idle = day.buckets.iter().rev().take(2).all(|bucket| bucket.tools.is_empty());
        let (felt, mood) = feeling(&accounts, &settings, is_idle, now);
        let mut image = DefaultHasher::new();
        std::fs::metadata(mascot::image_path()).and_then(|about| about.modified()).ok().hash(&mut image);
        Ok(Self {
            accounts,
            unknown,
            tokens: day.totals.tokens,
            cost: day.totals.cost,
            last_used,
            felt,
            mood,
            level: level::read(&conn)?,
            image: image.finish(),
            settings,
        })
    }

    pub fn is_working(&self) -> bool {
        now_ms() - self.last_used < WORKING_MS
    }

    pub fn is_still(&self) -> bool {
        self.settings.reduce_motion || !animates()
    }

    pub fn shown_limits(&self) -> usize {
        let now = now_ms();
        let known = self.accounts.iter().filter(|account| highest(account, now).is_some()).count();
        (known + self.unknown.len()).min(ROWS)
    }

    fn levels(&self) -> [f32; 2] {
        let now = now_ms();
        let used = |at: usize| {
            let limit = self.accounts.get(at).and_then(|account| highest(account, now));
            limit.map_or(0.0, |limit| (limit.used / 100.0).clamp(0.0, 1.0) as f32)
        };
        [used(0), used(1)]
    }

    #[cfg(test)]
    pub fn sample(settings: Settings, accounts: Vec<AccountView>) -> Self {
        let (tokens, cost) = (38_400_000, 21.7);
        let unknown = Vec::new();
        let (felt, mood) = (Emotion::Calm, Mood::Calm);
        Self {
            settings,
            accounts,
            unknown,
            tokens,
            cost,
            last_used: 0,
            felt,
            mood,
            level: Level::default(),
            image: 0,
        }
    }
}

pub fn theme_of(settings: &Settings) -> &'static Theme {
    let is_dark = match settings.theme.as_str() {
        "dark" => true,
        "light" => false,
        _ => !taskbar::uses_light_theme(w!("AppsUseLightTheme")),
    };
    if is_dark { &DARK } else { &LIGHT }
}

fn post(window: isize, message: u32) {
    unsafe { PostMessageW(Some(HWND(window as _)), message, WPARAM(0), LPARAM(0)) }.ok();
}

/// Kabar dari jendela kecil lain untuk maskotnya.
pub fn notice(message: u32) {
    if let Some(window) = *WINDOW.lock().unwrap() {
        post(window, message);
    }
}

/// Meminta maskot menyampaikan pengingat. Salah bila maskotnya tidak tampil atau layarnya sedang penuh.
pub fn call(app: &AppHandle, nudge: &Nudge) -> bool {
    if !mascot::is_open(app) || WINDOW.lock().unwrap().is_none() || is_full_screen() {
        return false;
    }
    *CALL.lock().unwrap() = Some(nudge.clone());
    notice(WM_CALL);
    true
}

/// Komentar singkat di tempatnya, misalnya tentang hujan.
pub fn mention(text: String) {
    *REMARK.lock().unwrap() = Some(text);
    notice(WM_REMARK);
}

/// Menampilkan maskot, atau memperbarui yang sudah tampil.
pub fn show(app: &AppHandle) {
    let mut slot = WINDOW.lock().unwrap();
    if slot.is_some() {
        drop(slot);
        return reload(app);
    }
    let (sent, created) = channel();
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(error) = run(&app, &sent) {
            eprintln!("maskot gagal dibuka: {error}");
        }
        bubble::close();
        speech::close();
        SCENE.with(|scene| scene.borrow_mut().take());
    });
    *slot = created.recv().ok();
}

pub fn hide() {
    // Alamatnya dilepas di sini, jadi permintaan tampil berikutnya langsung membuat jendela baru.
    if let Some(window) = WINDOW.lock().unwrap().take() {
        post(window, WM_CLOSE);
    }
}

/// Membaca ulang database di thread lain. Permintaan yang datang bertubi-tubi digabung.
fn reload(app: &AppHandle) {
    if LOADING.swap(true, Ordering::SeqCst) {
        AGAIN.store(true, Ordering::SeqCst);
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            AGAIN.store(false, Ordering::SeqCst);
            match Data::load(&app) {
                Ok(data) => {
                    *FRESH.lock().unwrap() = Some(data);
                    if let Some(window) = *WINDOW.lock().unwrap() {
                        post(window, WM_FRESH);
                    }
                }
                Err(error) => eprintln!("maskot gagal membaca data: {error}"),
            }
            if !AGAIN.load(Ordering::SeqCst) {
                break;
            }
        }
        LOADING.store(false, Ordering::SeqCst);
        // Permintaan bisa datang tepat di antara dua baris di atas.
        if AGAIN.swap(false, Ordering::SeqCst) {
            reload(&app);
        }
    });
}

/// Area kerja dan skala sebuah monitor.
fn about(monitor: HMONITOR) -> Option<(RECT, f32)> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi, mut same) = (96, 96);
    unsafe {
        GetMonitorInfoW(monitor, &mut info).ok().ok()?;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same).ok()?;
    }
    Some((info.rcWork, dpi as f32 / 96.0))
}

/// Titik berdiri yang tersimpan, atau pojok kanan bawah bila belum ada atau monitornya sudah dilepas.
fn stand(saved: Option<Anchor>) -> Option<(Anchor, RECT, f32)> {
    if let Some(anchor) = saved {
        // Titiknya ada di tepi bawah dan bisa sedikit melewati layar, jadi yang dicari adalah titik di atasnya.
        let point = POINT { x: anchor.x, y: anchor.y - 64 };
        let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONULL) };
        if !monitor.is_invalid()
            && let Some((work, scale)) = about(monitor)
        {
            return Some((anchor, work, scale));
        }
    }
    let (work, scale) = about(unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) })?;
    let half = (BUBBLE.0 as f32 / 2.0 * scale) as i32;
    Some((Anchor { x: work.right - half - MARGIN, y: work.bottom - MARGIN / 2 }, work, scale))
}

/// Bagian yang harus dibuat ulang saat bentuk, warna, gambar, atau ukurannya berubah.
/// Bentuk, bulu, aksesori, gambar pengguna, dan ukurannya.
type LookKey = (String, String, String, u64, (usize, usize));

struct Look {
    key: LookKey,
    kind: Kind,
    model: Model,
    motion: Motion,
    face: Face,
    gpu: Gpu,
}

impl Look {
    fn key(data: &Data, size: (usize, usize)) -> LookKey {
        let settings = &data.settings;
        (settings.mascot_kind.clone(), settings.mascot_coat.clone(), data.worn().join(" "), data.image, size)
    }

    fn new(data: &Data, size: (usize, usize)) -> std::result::Result<Self, Box<dyn std::error::Error>> {
        let mut kind = Kind::named(&data.settings.mascot_kind);
        let tall = size.1 as f32;
        let mut sticker = None;
        if kind == Kind::Sticker {
            sticker = mascot_image::load(&mascot::image_path()).map(|picture| {
                let mut pixels = picture.pixels;
                pixels.as_chunks_mut::<4>().0.iter_mut().for_each(|pixel| pixel.swap(0, 2));
                let image = Image { pixels, width: picture.width, height: picture.height };
                shrink(image, (tall * UNIT * 2.0 * 1.4) as usize)
            });
            if sticker.is_none() {
                kind = Kind::Boss;
            }
        }
        let coat = &data.settings.mascot_coat;
        let model = load(kind, coat).ok_or("model maskot tidak terbaca")?;
        // Sedikit lebih besar dari yang tampil di layar, supaya garis wajahnya tetap tajam.
        let side = ((tall * UNIT * 1.7) as usize).clamp(128, 512);
        let signs = signs::draw(((tall * UNIT * 0.45) as usize).clamp(32, 128))?;
        let gpu = Gpu::new(&model, size, side, &signs, sticker.as_ref())?;
        let (mut motion, face) = (Motion::new(kind, &model), Face::new(kind, coat, side));
        motion.wear(&model, &data.worn());
        Ok(Self { key: Self::key(data, size), kind, model, motion, face, gpu })
    }

    fn draw(&mut self, frame: &Frame, facing: f32, sprites: &[signs::Sprite], out: &mut [u32]) -> Result<()> {
        let open = blink(frame.time * blink_pace(self.kind));
        if self.kind != Kind::Sticker
            && self.face.update(frame.emotion, frame.mood, frame.look, open, frame.time)
        {
            self.gpu.set_face(&self.face.pen.pixels);
        }
        let places = self.motion.pose(frame, facing).to_vec();
        self.gpu.draw(&self.model, &places, frame, self.motion.flutter, sprites, out)
    }
}

struct Scene {
    app: AppHandle,
    window: HWND,
    data: Data,
    look: Look,
    canvas: Canvas,
    /// Hanya dipakai untuk pembaca layar.
    ui: Ui,
    access: Bridge,
    signs: Signs,
    temper: Temper,
    wander: Wander,
    talk: Talk,
    /// Kapan jam dan diamnya tetikus terakhir dilihat.
    listened: f32,
    anchor: Option<Anchor>,
    work: RECT,
    scale: f32,
    size: (i32, i32),
    /// Sudut kiri atas jendela dalam piksel, dengan pecahannya supaya jalannya rata.
    at: (f32, f32),
    started: Instant,
    last: Instant,
    /// Jam gerak, diulang setiap `EPOCH`.
    time: f32,
    gaze: (f32, f32),
    /// Arah dan tujuan jalan dalam piksel.
    walking: Option<(f32, f32)>,
    stride: f32,
    /// 0 duduk, 1 berdiri, dan sampai kapan tetap berdiri.
    stand: f32,
    standing_until: f32,
    /// Letak di dalam satu langkah, 0 sampai 1.
    pace: f32,
    facing: f32,
    poked: f32,
    body: Body,
    /// 0 santai, 1 mengetik.
    typing: f32,
    working_since: Option<f32>,
    hovered: bool,
    /// Letak kursor saat ditekan, dan jaraknya dari sudut jendela setelah mulai digeser.
    pressed: Option<POINT>,
    grabbed: Option<(i32, i32)>,
    cursor: POINT,
    /// Yang terakhir digambar bila animasi dimatikan.
    shown: Option<(Emotion, Mood, [f32; 2])>,
    loaded: Instant,
    laze: Option<Laze>,
    /// Pengingat yang sedang disampaikan, dan sudah berapa lama penggunanya melihatnya.
    calling: Option<(Nudge, f32)>,
    /// Masih ingin bermalasan. Selama pulang, `laze` masih ada tetapi ini sudah tidak.
    is_lazing: bool,
    glanced: f32,
}

fn size_of_window(settings: &Settings, scale: f32) -> (i32, i32) {
    let width = mascot::width(settings) as f32;
    ((width * scale).round() as i32, (width * RATIO as f32 * scale).round() as i32)
}

impl Scene {
    fn new(app: &AppHandle, window: HWND) -> std::result::Result<Self, Box<dyn std::error::Error>> {
        let data = Data::load(app)?;
        let anchor = mascot::saved_anchor(app);
        let (_, work, scale) = stand(anchor).ok_or("tidak ada monitor")?;
        let size = size_of_window(&data.settings, scale);
        let look = Look::new(&data, (size.0 as usize, size.1 as usize))?;
        let ui =
            Ui::new(Canvas::new(1, 1, 1.0)?, theme_of(&data.settings), Words::new(&data.settings.language));
        let target = window.0 as isize;
        let ask = move |request| {
            REQUESTS.lock().unwrap().push(request);
            post(target, WM_REQUEST);
        };
        let now = Instant::now();
        let habit = &nature::of(look.kind).habit;
        let mut scene = Self {
            app: app.clone(),
            window,
            look,
            canvas: Canvas::new(size.0, size.1, scale)?,
            ui,
            access: Bridge::new(window, Box::new(ask)),
            signs: Signs::default(),
            temper: Temper::new(habit),
            wander: Wander::new(habit),
            talk: Talk::new(habit),
            listened: 0.0,
            anchor,
            work,
            scale,
            size,
            at: (0.0, 0.0),
            started: now,
            last: now,
            time: 0.0,
            gaze: (0.0, 0.0),
            walking: None,
            stride: 0.0,
            stand: 0.0,
            standing_until: 0.0,
            pace: 0.0,
            facing: 0.0,
            poked: f32::NEG_INFINITY,
            body: Body::default(),
            typing: 0.0,
            working_since: None,
            hovered: false,
            pressed: None,
            grabbed: None,
            cursor: POINT::default(),
            shown: None,
            loaded: now,
            laze: None,
            calling: None,
            is_lazing: false,
            glanced: 0.0,
            data,
        };
        scene.arrange()?;
        Ok(scene)
    }

    fn clock(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    /// Menyesuaikan ukuran, letak, dan bentuknya dengan pengaturan dan monitornya.
    fn arrange(&mut self) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let (anchor, work, scale) = stand(self.anchor).ok_or("tidak ada monitor")?;
        (self.work, self.scale) = (work, scale);
        self.size = match self.laze {
            Some(_) => laze::size(&work),
            None => size_of_window(&self.data.settings, scale),
        };
        if self.canvas.size() != self.size {
            self.canvas = Canvas::new(self.size.0, self.size.1, scale)?;
        }
        let size = (self.size.0 as usize, self.size.1 as usize);
        if self.look.key != Look::key(&self.data, size) {
            self.look = Look::new(&self.data, size)?;
            let habit = &self.nature().habit;
            (self.temper, self.wander) = (Temper::new(habit), Wander::new(habit));
            self.talk = Talk::new(habit);
        }
        self.at = self.inside((anchor.x - self.size.0 / 2) as f32, (anchor.y - self.size.1) as f32);
        self.walking = None;
        self.shown = None;
        Ok(())
    }

    fn inside(&self, x: f32, y: f32) -> (f32, f32) {
        let limit = |value: f32, start: i32, end: i32| value.clamp(start as f32, end.max(start) as f32);
        (
            limit(x, self.work.left, self.work.right - self.size.0),
            limit(y, self.work.top, self.floor() as i32),
        )
    }

    /// Maskot tunduk pada gravitasi dan bisa berdiri di jendela lain.
    fn has_desk(&self) -> bool {
        self.data.settings.mascot_desk && !self.data.is_still()
    }

    /// Sisi atas jendela maskot saat ia berdiri di tepi bawah layar.
    fn floor(&self) -> f32 {
        let sole = if self.has_desk() { SOLE * self.size.1 as f32 } else { 0.0 };
        (self.work.bottom - self.size.1) as f32 + sole.round()
    }

    fn place(&self) -> (i32, i32) {
        (self.at.0.round() as i32, self.at.1.round() as i32)
    }

    fn beside(&self) -> Beside {
        let (left, top) = self.place();
        // Selama di tengah layar, jendelanya jauh lebih besar daripada maskotnya.
        if let Some(laze) = &self.laze {
            let (tall, middle, sole) =
                (laze.tall(&self.work) as i32, self.middle() as i32, self.sole() as i32);
            let mascot =
                RECT { left: middle - tall / 2, top: sole - tall, right: middle + tall / 2, bottom: sole };
            return Beside { mascot, work: self.work, scale: self.scale };
        }
        let mascot = RECT { left, top, right: left + self.size.0, bottom: top + self.size.1 };
        Beside { mascot, work: self.work, scale: self.scale }
    }

    /// Menyimpan titik berdiri setelah digeser atau berjalan.
    pub fn remember(&mut self) {
        let anchor = self.feet();
        self.anchor = Some(anchor);
        let app = self.app.clone();
        std::thread::spawn(move || mascot::save_anchor(&app, anchor));
    }

    fn feet(&self) -> Anchor {
        let (x, y) = self.place();
        Anchor { x: x + self.size.0 / 2, y: y + self.size.1 }
    }

    /// Satu bingkai. Mengembalikan jeda sampai bingkai berikutnya, atau `None` bila maskotnya diam.
    fn step(&mut self) -> Result<Option<f32>> {
        let passed = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        let (clock, is_open) = (self.clock(), bubble::is_open());
        if self.loaded.elapsed() >= RELOAD {
            self.loaded = Instant::now();
            reload(&self.app);
        }
        let is_still = self.data.is_still();
        let emotion = self.temper.emotion(self.data.felt, self.hovered, is_open, clock);
        let (mood, levels) = (self.data.mood, self.data.levels());
        if is_still {
            let state = (emotion, mood, levels);
            if self.shown != Some(state) {
                self.shown = Some(state);
                // Waktu yang tetap: matanya terbuka dan gelasnya tidak sedang diminum.
                let (look, walk, poke) = ((0.0, 0.0), 0.0, 0.0);
                let (stand, step) = (0.0, 0.0);
                let (air, land, swing, work) = (0.0, 0.0, 0.0, 0.0);
                let frame = Frame {
                    time: 3.0,
                    look,
                    mood,
                    emotion,
                    walk,
                    stand,
                    step,
                    levels,
                    poke,
                    air,
                    land,
                    swing,
                    work,
                    laze: 0.0,
                    grow: 1.0,
                };
                self.look.motion = Motion::new(self.look.kind, &self.look.model);
                self.look.draw(&frame, 0.0, &[], self.canvas.pixels_mut())?;
            }
            self.canvas.present(self.window, Some(self.place()), 1.0)?;
            return Ok(None);
        }
        self.shown = None;
        let spot = self.lounge(is_open, clock, passed);
        let emotion = match &self.laze {
            None => emotion,
            _ if self.calling.is_some() => self.calling.as_ref().map_or(emotion, |(nudge, _)| mien(nudge)),
            Some(_) if !self.is_lazing => Emotion::Surprised,
            Some(laze) if laze.is_asleep(clock) => Emotion::Sleep,
            Some(_) => Emotion::Bored,
        };
        self.time += passed;
        if self.time >= EPOCH {
            self.time -= EPOCH;
            self.poked -= EPOCH;
            self.body.landed -= EPOCH;
            self.look.motion.rebase(self.time);
            self.signs = Signs::default();
        }
        self.body.sway(self.at.0, self.scale, self.grabbed.is_some(), passed);
        if spot.is_some() {
            self.body.rest();
        } else {
            if self.has_desk() {
                self.fall(clock, passed);
            } else {
                self.body.rest();
            }
            self.wander(emotion, is_open, clock, passed);
        }
        self.busy(emotion, clock, passed);
        self.chat(is_open, clock);
        let is_rising = self.rise(emotion, clock, passed);

        let follow = 1.0 - (-passed * FOLLOW).exp();
        unsafe { GetCursorPos(&mut self.cursor) }.ok();
        let reach = 500.0 * self.scale;
        let toward = |cursor: i32, middle: f32| ((cursor as f32 - middle) / reach).clamp(-1.0, 1.0);
        let goal = (
            toward(self.cursor.x, self.at.0 + self.size.0 as f32 / 2.0),
            toward(self.cursor.y, self.at.1 + self.size.1 as f32 * 0.7),
        );
        // Selama mengetik, matanya di layar laptop kecuali saat disentuh.
        let typing = if self.hovered { 0.0 } else { self.typing * (1.0 - self.stand) };
        let goal = (goal.0 * (1.0 - typing), goal.1 + (READING - goal.1) * typing);
        let is_turning = (goal.0 - self.gaze.0).abs() + (goal.1 - self.gaze.1).abs() > 0.02;
        self.gaze.0 += (goal.0 - self.gaze.0) * follow;
        self.gaze.1 += (goal.1 - self.gaze.1) * follow;
        let leaping = self.body.leap.as_ref().map_or(0.0, |leap| (leap.x - self.middle()).signum());
        let direction = self.walking.map_or(leaping, |(direction, _)| direction);
        // Menoleh ke arah jalan, tetapi wajahnya tetap terlihat.
        let profile = if self.has_legs() { PROFILE } else { 0.95 };
        self.facing += (direction * profile - self.facing) * follow;

        let poke = (1.0 - (self.time - self.poked) / POKE_SECONDS).clamp(0.0, 1.0);
        let twirls = poke > 0.0 && self.data.level.has("spin");
        let twirl = if twirls { (1.0 - poke.powi(3)) * std::f32::consts::TAU } else { 0.0 };
        let walk = if self.stride.abs() < 0.01 { 0.0 } else { self.stride };
        let (stand, step) = (self.stand, self.pace);
        let frame = Frame {
            time: self.time,
            look: self.gaze,
            mood,
            emotion,
            walk,
            stand,
            step,
            levels,
            poke,
            air: spot.as_ref().map_or(self.body.air, |spot| spot.air),
            land: self.body.landing(self.time),
            swing: self.body.swing,
            work: self.typing,
            laze: spot.as_ref().map_or(0.0, |spot| spot.laze),
            grow: spot.as_ref().map_or(1.0, |spot| spot.grow),
        };
        let mut sprites = self.signs.update(emotion, self.time);
        laze::shift(&mut sprites, self.look.kind, frame.laze);
        self.look.draw(&frame, self.facing + twirl, &sprites, self.canvas.pixels_mut())?;
        self.canvas.present(self.window, Some(self.place()), 1.0)?;
        if self.calling.is_none() && self.laze.as_ref().is_some_and(Laze::is_settled) {
            return Ok(Some(laze::PACE));
        }
        let is_calm = matches!(emotion, Emotion::Calm | Emotion::Sleep | Emotion::Bored | Emotion::Sad);
        Ok(Some(if self.look.gpu.is_slow {
            SLOW
        } else if is_calm
            && !self.body.is_moving(self.time)
            && !is_turning
            && !is_rising
            && !self.hovered
            && walk == 0.0
            && poke == 0.0
        {
            RESTING
        } else {
            PACE
        }))
    }

    /// Bermalasan di tengah layar selama laptopnya menganggur. Kosong bila sedang di tempat biasanya.
    fn lounge(&mut self, is_open: bool, clock: f32, passed: f32) -> Option<Spot> {
        // Diperiksa beberapa kali sedetik, dan setiap bingkai begitu ia sudah di tengah.
        if self.laze.is_some() || clock - self.glanced > 0.5 {
            self.glanced = clock;
            let is_idle = self.data.settings.mascot_lazes && idle_seconds() >= laze::AFTER;
            let is_here = self.is_lazing;
            self.is_lazing = is_idle
                && !self.data.is_working()
                && (is_here
                    || !is_open
                        && self.grabbed.is_none()
                        && self.walking.is_none()
                        && !self.body.is_busy()
                        && !is_full_screen()
                        && !laze::is_screen_in_use());
        }
        if let Some((_, seen)) = &mut self.calling {
            // Menunggu sampai penggunanya benar-benar ada di depan layar.
            *seen += if idle_seconds() < 30.0 { passed } else { 0.0 };
            if *seen > UNANSWERED {
                self.calling = None;
                speech::close();
            }
        }
        let stays = self.is_lazing || self.calling.is_some();
        if stays && self.laze.is_none() && self.grabbed.is_none() {
            // Titik berdirinya yang sekarang, bukan yang terakhir disimpan.
            self.anchor = Some(self.feet());
            self.laze = Some(Laze::new((self.middle(), self.sole()), self.size.1 as f32, clock));
            if let Err(error) = self.arrange() {
                eprintln!("maskot gagal membesar: {error}");
                (self.laze, self.is_lazing) = (None, false);
                return None;
            }
        }
        let lies = self.calling.is_none();
        let laze = self.laze.as_mut()?;
        let spot = laze.step(stays, lies, passed, &self.work, self.scale);
        let has_come = laze.is_settled();
        match &spot {
            Some(spot) => {
                self.at = spot.at;
                if has_come && !speech::is_open() {
                    self.remind();
                }
            }
            None => {
                self.laze = None;
                if let Err(error) = self.arrange() {
                    eprintln!("maskot gagal mengecil: {error}");
                }
            }
        }
        spot
    }

    fn wander(&mut self, emotion: Emotion, is_open: bool, clock: f32, passed: f32) {
        let is_free = !self.body.is_busy()
            && !is_open
            && !self.hovered
            && self.pressed.is_none()
            && self.grabbed.is_none();
        let may_walk = self.data.settings.mascot_walk
            && is_free
            && self.temper.reaction(clock).is_none()
            && emotion != Emotion::Sleep;
        let whole = (self.work.left as f32, (self.work.right - self.size.0).max(self.work.left) as f32);
        // Di atas jendela, ia berbalik sebelum tepinya, kecuali sedang iseng.
        let half = self.size.0 as f32 / 2.0;
        let edge = self.body.footing(self.middle()).filter(|_| !self.body.strolls);
        let ends = edge.map_or(whole, |edge| {
            let left = (edge.left - half + half * 0.4).max(whole.0);
            (left, (edge.right - half - half * 0.4).min(whole.1).max(left))
        });
        if self.walking.is_none() {
            if let Some(distance) = self.wander.step(may_walk, clock) {
                if self.has_desk() && self.wander.chance.next() < self.nature().habit.climb {
                    let pick = self.wander.chance.next();
                    if let Some(leap) = self.body.climb(self.middle(), self.sole(), half, self.scale, pick) {
                        self.body.leap = Some(leap);
                        self.wander.rest(true, clock);
                        return;
                    }
                }
                self.body.strolls = self.wander.chance.next() < self.nature().habit.stroll;
                let to = (self.at.0 + distance * self.scale).clamp(ends.0, ends.1);
                if (to - self.at.0).abs() < SHORTEST_WALK * self.scale {
                    self.wander.rest(false, clock);
                } else {
                    self.walking = Some((distance.signum(), to));
                }
            }
        } else if !may_walk {
            // Berhenti saat disentuh atau dibuka.
            self.arrive(clock);
        }
        // Yang berkaki berdiri dulu sebelum melangkah.
        let is_ready = !self.has_legs() || self.stand >= 1.0;
        let goal = self.walking.filter(|_| is_ready).map_or(0.0, |(direction, _)| direction);
        self.stride += (goal - self.stride) * (1.0 - (-passed * 8.0).exp());
        if let Some((direction, to)) = self.walking {
            let x = self.at.0 + self.stride * self.speed() * passed;
            self.at.0 = x.clamp(whole.0, whole.1);
            if (to - self.at.0) * direction <= 0.0 {
                self.arrive(clock);
            }
        }
    }

    /// Titik tengah maskot di layar.
    fn middle(&self) -> f32 {
        self.at.0 + self.size.0 as f32 / 2.0
    }

    /// Letak telapaknya di layar.
    fn sole(&self) -> f32 {
        self.at.1 + self.size.1 as f32 * (1.0 - SOLE)
    }

    /// Berdiri, ikut terbawa jendela, melompat, atau jatuh.
    fn fall(&mut self, clock: f32, passed: f32) {
        if self.grabbed.is_some() {
            return;
        }
        let high = self.size.1 as f32;
        self.body.look(&self.work, high * (1.0 - SOLE), self.size.0 as f32 * 0.8, clock);
        if let Some((x, y)) = self.body.ride() {
            self.at = (self.at.0 + x, self.at.1 + y);
            self.anchor = Some(self.feet());
            if let Some((_, to)) = &mut self.walking {
                *to += x;
            }
            self.follow_monitor();
        }
        // Yang berkaki berdiri dulu sebelum melompat.
        let is_ready = !self.has_legs() || self.stand >= 1.0;
        let (x, sole) = (self.middle(), self.sole());
        if is_ready && self.body.flight.is_none() && self.body.launch(x, sole, self.scale) {
            self.walking = None;
        }
        let ground = self.floor() + high * (1.0 - SOLE);
        if self.body.flight.is_none() {
            if self.body.is_supported(x, sole, ground, clock) {
                return;
            }
            // Berjalan melewati tepi tetap membawa lajunya.
            let slide = if self.walking.take().is_some() { self.stride * self.speed() } else { 0.0 };
            self.body.drop_from(sole, slide);
            self.temper.react(Emotion::Surprised, clock + 3.0);
        }
        let Some((across, down)) = self.body.flight else { return };
        let down = down + GRAVITY * self.scale * passed;
        self.body.flight = Some((across, down));
        let ends = (self.work.left as f32, (self.work.right - self.size.0).max(self.work.left) as f32);
        self.at.0 = (self.at.0 + across * passed).clamp(ends.0, ends.1);
        let goal = sole + down * passed;
        self.at.1 += goal - sole;
        if down < 0.0 {
            return;
        }
        if let Some((top, far)) = self.body.touch(self.middle(), sole, goal, ground) {
            self.at.1 = top - high * (1.0 - SOLE);
            self.landed(far / self.scale, clock);
        }
    }

    fn landed(&mut self, far: f32, clock: f32) {
        self.body.landed = self.time;
        self.standing_until = clock + STANDING;
        self.wander.rest(true, clock);
        let is_dizzy = far > self.nature().habit.dizzy;
        if is_dizzy {
            self.speak(Occasion::Fell, clock);
        }
        let (emotion, seconds) = if is_dizzy { (Emotion::Dizzy, 2.5) } else { (Emotion::Happy, 0.8) };
        self.temper.react(emotion, clock + seconds);
        self.remember();
        if let Some(errand) = self.body.arrive(clock) {
            self.poked = self.time;
            errand.run(&self.app, self.work);
        }
    }

    /// Menyapa lebih dulu, kecuali saat layarnya penuh oleh film, permainan, atau presentasi.
    fn chat(&mut self, is_open: bool, clock: f32) {
        speech::follow(self.beside());
        if clock - self.listened < 0.5 {
            return;
        }
        self.listened = clock;
        let hour = chrono::Timelike::hour(&chrono::Local::now());
        let found = self.talk.occasion(clock, idle_seconds(), hour, self.hovered);
        if let Some(occasion) = found.filter(|_| !is_open && self.grabbed.is_none()) {
            self.speak(occasion, clock);
        }
    }

    fn speak(&mut self, occasion: Occasion, clock: f32) {
        let settings = &self.data.settings;
        if !settings.mascot_talks || speech::is_open() || is_full_screen() {
            return;
        }
        companion::restock(self.app.state::<AppState>().database.clone());
        if let Some(line) = companion::next_line(&settings.language, &settings.mascot_kind, occasion.name()) {
            self.talk.spoke(clock);
            self.say(&line, false);
        }
    }

    /// Kartu pengingat di atas maskotnya.
    fn remind(&self) {
        let Some((nudge, _)) = &self.calling else { return };
        let settings = &self.data.settings;
        let words = Words::new(&settings.language);
        let labels = [words.t("nudge.ok"), words.t("nudge.later")];
        let news = (nudge.title.as_str(), nudge.text.as_str());
        if let Err(error) = speech::remind(news, labels, theme_of(settings), words, self.beside()) {
            eprintln!("pengingat gagal ditampilkan: {error}");
        }
    }

    fn say(&self, text: &str, waits: bool) {
        let settings = &self.data.settings;
        let words = Words::new(&settings.language);
        if let Err(error) = speech::say(text, theme_of(settings), words, self.beside(), waits) {
            eprintln!("ucapan maskot gagal: {error}");
        }
    }

    /// Terbawa jendelanya ke monitor lain.
    fn follow_monitor(&mut self) {
        let middle = self.middle() as i32;
        if (self.work.left..self.work.right).contains(&middle) {
            return;
        }
        let at = self.at;
        if self.arrange().is_ok() {
            self.at.0 = at.0;
        }
    }

    /// Menyuruh maskot. Ia melompat ke tempatnya dulu, lalu mengerjakannya saat mendarat.
    fn order(&mut self, order: Order) {
        let clock = self.clock();
        if let Order::Ask(message) = order {
            self.say("…", true);
            let app = self.app.clone();
            std::thread::spawn(move || {
                *REPLY.lock().unwrap() = Some(converse(&app, &message));
                notice(WM_REPLY);
            });
            return;
        }
        let half = self.size.0 / 2;
        let spot = match &order {
            Order::Open(item) => item.spot,
            _ => (self.work.left + half * 2, self.work.top + (self.work.bottom - self.work.top) / 2),
        };
        let errand = Errand(order);
        let is_here = (self.work.left..self.work.right).contains(&spot.0)
            && (self.work.top..self.work.bottom).contains(&spot.1);
        if !self.has_desk() || !is_here || matches!(errand.0, Order::ShowDesktop) {
            self.temper.react(Emotion::Happy, clock + 1.5);
            self.poked = self.time;
            return errand.run(&self.app, self.work);
        }
        let x = spot.0.clamp(self.work.left + half, (self.work.right - half).max(self.work.left + half));
        let least = self.work.top as f32 + self.size.1 as f32 * (1.0 - SOLE);
        let top = (spot.1 as f32).clamp(least, self.floor() + self.size.1 as f32 * (1.0 - SOLE));
        self.walking = None;
        self.standing_until = clock + STANDING;
        self.temper.react(Emotion::Happy, clock + 2.0);
        self.body.leap = Some(Leap { x: x as f32, top, errand: Some(errand) });
    }

    /// Mengetik selama alatnya bekerja, lalu bangkit dan bersorak saat pekerjaan yang lama selesai.
    fn busy(&mut self, emotion: Emotion, clock: f32, passed: f32) {
        let is_working = self.data.is_working();
        if is_working {
            self.working_since.get_or_insert(clock);
        } else if let Some(since) = self.working_since.take()
            && clock - since >= LONG_WORK
        {
            self.standing_until = clock + STANDING;
            self.temper.react(Emotion::Happy, clock + 3.0);
            self.speak(Occasion::Done, clock);
        }
        let types = is_working && matches!(emotion, Emotion::Calm | Emotion::Worried);
        let most = passed / 0.5;
        self.typing += (if types { 1.0 } else { 0.0 } - self.typing).clamp(-most, most);
    }

    fn nature(&self) -> &'static Nature {
        nature::of(self.look.kind)
    }

    fn has_legs(&self) -> bool {
        self.look.kind != Kind::Sticker
    }

    /// Laju jalan dalam piksel layar per detik. Yang berkaki mengikuti panjang langkahnya.
    fn speed(&self) -> f32 {
        let stage = self.size.1 as f32 * UNIT * self.look.model.fit();
        walk_speed(self.look.kind).map_or(HOPPING * self.scale, |speed| speed * stage)
    }

    /// Bangkit untuk berjalan dan saat diangkat, lalu duduk lagi. Benar selama tubuhnya masih bergerak.
    fn rise(&mut self, emotion: Emotion, clock: f32, passed: f32) -> bool {
        if self.grabbed.is_some() {
            self.standing_until = clock + STANDING / 2.0;
        }
        let is_up = self.laze.is_some()
            || self.walking.is_some()
            || self.body.is_busy()
            || clock < self.standing_until;
        let goal = if is_up
            && self.has_legs()
            && (emotion != Emotion::Sleep || self.body.is_busy() || self.laze.is_some())
        {
            1.0
        } else {
            0.0
        };
        let most = passed / RISE;
        self.stand += (goal - self.stand).clamp(-most, most);
        self.pace = (self.pace + passed * self.stride.abs() * self.nature().cadence).fract();
        self.stand != goal
    }

    fn arrive(&mut self, clock: f32) {
        self.walking = None;
        self.standing_until = clock + STANDING;
        self.wander.rest(true, clock);
        self.remember();
    }

    fn moved(&mut self) {
        let before = self.cursor;
        unsafe { GetCursorPos(&mut self.cursor) }.ok();
        let far =
            |from: POINT, to: POINT| ((to.x - from.x) as f32).hypot((to.y - from.y) as f32) / self.scale;
        let distance = far(before, self.cursor);
        let clock = self.clock();
        if let Some(from) = self.pressed
            && far(from, self.cursor) >= DRAG
        {
            self.pressed = None;
            let (x, y) = self.place();
            self.grabbed = Some((from.x - x, from.y - y));
            self.body.rest();
            self.walking = None;
            self.temper.lift();
            self.speak(Occasion::Lifted, clock);
        }
        if let Some((x, y)) = self.grabbed {
            self.at = ((self.cursor.x - x) as f32, (self.cursor.y - y) as f32);
            self.temper.carry(distance);
        } else if self.pressed.is_none() && self.hovered {
            self.temper.pet(distance, clock);
        }
        self.hovered = true;
    }

    /// Dilepas setelah digeser: berdiri di monitor tempat ia diletakkan.
    fn dropped(&mut self) {
        self.grabbed = None;
        self.temper.drop(self.clock());
        let (x, y) = self.place();
        let feet = POINT { x: x + self.size.0 / 2, y: y + self.size.1 };
        // Dibawa ke luar layar tetap kembali ke tepi yang terdekat.
        if let Some((work, _)) = about(unsafe { MonitorFromPoint(feet, MONITOR_DEFAULTTONEAREST) }) {
            self.anchor = Some(Anchor {
                x: feet.x.clamp(work.left, work.right),
                y: feet
                    .y
                    .clamp(work.top + self.size.1.min(work.bottom - work.top), work.bottom + self.size.1),
            });
        }
        if let Err(error) = self.arrange() {
            eprintln!("maskot gagal ditata: {error}");
        }
        self.remember();
    }

    /// Pembaca layar melihat maskot sebagai satu tombol.
    fn describe(&mut self) -> (bool, Option<accesskit_windows::QueuedEvents>) {
        let is_open = bubble::is_open();
        let words = Words::new(&self.data.settings.language);
        self.ui.words = words;
        let input = Input { requests: std::mem::take(&mut REQUESTS.lock().unwrap()), ..Default::default() };
        let (width, height) = (self.size.0 as f32, self.size.1 as f32);
        let mut clicked = false;
        self.ui.frame(input, 0.0, |ui| {
            let node = Node::new(Role::Button, words.t("mascot.label")).hint(words.t("mascot.hint"));
            let area = Rect::new(0.0, 0.0, width, height);
            clicked |= ui.press(id("maskot"), area, 0.0, node.expanded(is_open)).clicked;
        });
        (clicked, self.access.update(&self.ui))
    }
}

fn with_scene<T>(work: impl FnOnce(&mut Scene) -> T) -> Option<T> {
    SCENE.with(|slot| slot.try_borrow_mut().ok()?.as_mut().map(work))
}

/// Membuka atau menutup gelembungnya. Dikerjakan di luar pinjaman, karena Windows bisa memanggil balik.
fn toggle() {
    let ready = with_scene(|scene| {
        let clock = scene.clock();
        scene.temper.poke(clock);
        scene.poked = scene.time;
        (scene.app.clone(), scene.window, scene.data.clone(), scene.beside())
    });
    let Some((app, window, data, beside)) = ready else { return };
    if bubble::is_open() {
        bubble::close();
    } else if let Err(error) = bubble::open(&app, window, data, beside) {
        eprintln!("info maskot gagal dibuka: {error}");
    }
    describe();
}

/// Jawaban AI diucapkan, lalu perintah yang diminta pengguna dikerjakan.
fn reply() {
    let Some((text, order)) = REPLY.lock().unwrap().take() else { return };
    with_scene(|scene| {
        let clock = scene.clock();
        scene.talk.spoke(clock);
        scene.say(&text, false);
        if let Some(order) = order {
            scene.order(order);
        }
    });
}

/// Ucapannya diklik: gelembung terbuka langsung di isian untuk membalas.
fn answer() {
    speech::close();
    if !bubble::is_open() {
        toggle();
    }
    bubble::answer();
}

/// Pengingat baru. Yang lebih baru menggantikan yang belum dijawab.
fn called() {
    let Some(nudge) = CALL.lock().unwrap().take() else { return };
    bubble::close();
    speech::close();
    with_scene(|scene| {
        scene.calling = Some((nudge, 0.0));
        // Tanpa animasi, kartunya langsung tampil di tempatnya.
        if scene.data.is_still() {
            scene.remind();
        }
    });
}

/// Tombol di kartu pengingat: selesai, atau ingatkan lagi nanti.
fn chosen() {
    speech::close();
    let nudge = with_scene(|scene| scene.calling.take()).flatten();
    if let Some((nudge, _)) = nudge.filter(|_| speech::CHOSEN.load(Ordering::Relaxed) == 1) {
        reminder::snooze(nudge);
    }
}

fn remarked() {
    let Some(text) = REMARK.lock().unwrap().take() else { return };
    with_scene(|scene| {
        let is_free = scene.calling.is_none() && scene.laze.is_none() && !speech::is_open();
        if is_free && scene.data.settings.mascot_talks && !bubble::is_open() {
            scene.say(&text, false);
        }
    });
}

/// Raut maskot saat menyampaikan pengingatnya.
fn mien(nudge: &Nudge) -> Emotion {
    match nudge.kind {
        "battery" | "memory" => Emotion::Worried,
        "busy" | "uptime" => Emotion::Curious,
        "late" => Emotion::Bored,
        _ => Emotion::Happy,
    }
}

/// Film, permainan, atau presentasi sedang memenuhi layar, menurut Windows.
fn is_full_screen() -> bool {
    // Desktop uji tidak punya taskbar, dan Windows menganggapnya selalu penuh.
    if std::env::var_os(crate::TEST_WINDOW).is_some() {
        return false;
    }
    let state = unsafe { SHQueryUserNotificationState() };
    state
        .is_ok_and(|state| [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&state))
}

/// Perintah dari gelembungnya.
pub fn order(order: Order) {
    with_scene(|scene| scene.order(order));
}

fn describe() {
    let Some((clicked, events)) = with_scene(Scene::describe) else { return };
    if let Some(events) = events {
        events.raise();
    }
    if clicked {
        toggle();
    }
}

/// Petunjuk kecil saat kursor diam di atas maskot. Jendelanya ikut terhapus bersama maskotnya.
fn add_hint(window: HWND) {
    let Some(text) = with_scene(|scene| scene.ui.words.t("mascot.hint")) else { return };
    let mut text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let style = WS_POPUP | WINDOW_STYLE(TTS_ALWAYSTIP | TTS_NOPREFIX);
        let Ok(tip) = CreateWindowExW(
            WS_EX_TOPMOST,
            TOOLTIPS_CLASSW,
            None,
            style,
            0,
            0,
            0,
            0,
            Some(window),
            None,
            None,
            None,
        ) else {
            return;
        };
        let about = TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            uFlags: TTF_IDISHWND | TTF_SUBCLASS,
            hwnd: window,
            uId: window.0 as usize,
            lpszText: PWSTR(text.as_mut_ptr()),
            ..Default::default()
        };
        // Teksnya disalin oleh Windows selama pesan ini.
        SendMessageW(tip, TTM_ADDTOOLW, None, Some(LPARAM(std::ptr::from_ref(&about) as isize)));
        SendMessageW(tip, TTM_SETDELAYTIME, Some(WPARAM(TTDT_INITIAL as usize)), Some(LPARAM(900)));
    }
}

fn run(app: &AppHandle, created: &Sender<isize>) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let window = unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(handle),
            hCursor: LoadCursorW(None, IDC_HAND)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        // Pendaftaran kedua gagal tanpa akibat, karena kelasnya sudah ada.
        RegisterClassW(&class);
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
        CreateWindowExW(style, CLASS, w!("Tokki"), WS_POPUP, 0, 0, 1, 1, None, None, None, None)?
    };
    let target = window.0 as isize;
    let scene = match Scene::new(app, window) {
        Ok(scene) => scene,
        Err(error) => {
            unsafe { DestroyWindow(window) }.ok();
            return Err(error);
        }
    };
    let title = HSTRING::from(scene.ui.words.t("mascot.label"));
    SCENE.with(|slot| *slot.borrow_mut() = Some(scene));
    created.send(target).ok();
    let listeners = [USAGE_CHANGED, ACCOUNTS_CHANGED].map(|event| {
        let handle = app.clone();
        app.listen(event, move |_| reload(&handle))
    });
    // Digambar sebelum ditampilkan, supaya jendela kosong tidak sempat terlihat.
    let drawn = with_scene(Scene::step);
    unsafe {
        SetWindowTextW(window, &title).ok();
        ShowWindow(window, SW_SHOWNOACTIVATE).ok().ok();
    }
    add_hint(window);
    describe();
    let result = match drawn {
        Some(Err(error)) => Err(error.into()),
        _ => play(),
    };
    listeners.into_iter().for_each(|listener| app.unlisten(listener));
    let mut slot = WINDOW.lock().unwrap();
    if *slot == Some(target) {
        *slot = None;
    }
    drop(slot);
    bubble::close();
    unsafe { DestroyWindow(window) }.ok();
    result
}

/// Bergantian mengerjakan pesan Windows dan menggambar, sampai jendelanya diminta tutup.
fn play() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut failures = 0;
    let mut message = MSG::default();
    loop {
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            if message.message == WM_QUIT {
                return Ok(());
            }
            unsafe {
                TranslateMessage(&message).ok().ok();
                DispatchMessageW(&message);
            }
        }
        let start = Instant::now();
        let wait = match with_scene(Scene::step) {
            Some(Ok(wait)) => {
                failures = 0;
                wait
            }
            // Kartu grafisnya diganti atau dimulai ulang, misalnya setelah pembaruan driver.
            Some(Err(error)) => {
                failures += 1;
                if failures > 5 {
                    return Err(error.into());
                }
                std::thread::sleep(Duration::from_millis(500));
                with_scene(|scene| -> std::result::Result<(), Box<dyn std::error::Error>> {
                    scene.look = Look::new(&scene.data, (scene.size.0 as usize, scene.size.1 as usize))?;
                    Ok(())
                })
                .transpose()?;
                Some(PACE)
            }
            None => Some(PACE),
        };
        match wait {
            None => unsafe {
                MsgWaitForMultipleObjects(None, false, 500, QS_ALLINPUT);
            },
            Some(pace) => {
                // Mengikuti laju layar supaya jarak antarbingkai selalu rata.
                while start.elapsed().as_secs_f32() < pace * 0.75 {
                    let before = Instant::now();
                    let is_paced = unsafe { DwmFlush() }.is_ok();
                    // Tanpa layar yang menyala, fungsi ini langsung kembali.
                    if !is_paced || before.elapsed() < Duration::from_millis(1) {
                        std::thread::sleep(Duration::from_millis(8));
                    }
                }
            }
        }
    }
}

fn refresh() {
    let Some(data) = FRESH.lock().unwrap().take() else { return };
    let ready = with_scene(|scene| {
        let is_same_place = scene.data.settings.mascot_size == data.settings.mascot_size;
        let size = (scene.size.0 as usize, scene.size.1 as usize);
        let is_same_look = scene.look.key == Look::key(&data, size);
        scene.data = data;
        scene.loaded = Instant::now();
        if !(is_same_place && is_same_look)
            && let Err(error) = scene.arrange()
        {
            eprintln!("maskot gagal diganti: {error}");
        }
        (scene.data.clone(), scene.beside())
    });
    if let Some((data, beside)) = ready
        && bubble::is_open()
    {
        bubble::refresh(data, beside);
    }
    describe();
}

extern "system" fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pass = || unsafe { DefWindowProcW(window, message, wparam, lparam) };
    match message {
        WM_FRESH => refresh(),
        WM_REQUEST => describe(),
        WM_REPLY => reply(),
        WM_CALL => called(),
        WM_REMARK => remarked(),
        speech::WM_CHOICE => chosen(),
        speech::WM_ANSWER => answer(),
        // Klik tidak merebut fokus dari aplikasi yang sedang dipakai.
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: window,
                dwHoverTime: 0,
            };
            unsafe { TrackMouseEvent(&mut track) }.ok();
            let is_lifted = with_scene(|scene| {
                let was_held = scene.grabbed.is_some();
                scene.moved();
                scene.grabbed.is_some() && !was_held
            });
            if is_lifted == Some(true) {
                bubble::close();
            }
        }
        WM_MOUSELEAVE => {
            with_scene(|scene| scene.hovered = false);
        }
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(window) };
            with_scene(|scene| {
                unsafe { GetCursorPos(&mut scene.cursor) }.ok();
                // Yang sedang bermalasan pulang dulu, supaya tidak tergeser dalam ukuran besar.
                scene.pressed = scene.laze.is_none().then_some(scene.cursor);
            });
        }
        WM_LBUTTONUP => {
            let is_click = with_scene(|scene| scene.pressed.take().is_some());
            unsafe { ReleaseCapture() }.ok();
            if is_click == Some(true) {
                toggle();
            }
            if taskbar::is_touch() {
                with_scene(|scene| scene.hovered = false);
            }
        }
        // Juga terjadi bila geserannya diputus Windows, misalnya oleh layar kunci.
        WM_CAPTURECHANGED => {
            with_scene(|scene| {
                scene.pressed = None;
                if scene.grabbed.is_some() {
                    scene.dropped();
                }
            });
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
            with_scene(|scene| {
                if scene.grabbed.is_none()
                    && let Err(error) = scene.arrange()
                {
                    eprintln!("maskot gagal ditata: {error}");
                }
            });
        }
        WM_GETOBJECT => {
            let answer = with_scene(|scene| scene.access.answer(&scene.ui, wparam.0, lparam.0)).flatten();
            return answer.map_or_else(pass, LRESULT);
        }
        WM_CLOSE => unsafe { PostQuitMessage(0) },
        _ => return pass(),
    }
    LRESULT(0)
}
