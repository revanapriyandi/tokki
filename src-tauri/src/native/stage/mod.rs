//! Pertunjukan layar penuh: dipakai installer Windows, dan sekali saat versi baru pertama kali dibuka.

mod cast;
mod folder;
mod gpu;
pub mod setup;
mod show;
pub mod story;

use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, VIRTUAL_KEY, VK_CONTROL, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::app::access::Bridge;
use super::app::window::animates;
use super::canvas::Canvas;
use super::theme::DARK;
use super::ui::{Input, Key, Request, Ui, keys};
use super::words::Words;
use crate::usage::recap::Recap;
use cast::{Cast, Task};
use gpu::{Backdrop, RINGS, Sheet, Stage};
use show::{About, Choice, Form, PANEL, Phase};
use story::PAGES;

const CLASS: PCWSTR = w!("TokkiStage");
const REVEAL: f32 = 1.0;
const LEAVE: f32 = 0.75;
/// Pembukaan yang menyertai versi baru berakhir sendiri.
const OPENING: f32 = 3.4;
const FAREWELL: f32 = 3.6;
/// Pemasangannya hanya sekejap, jadi kemajuannya dibuat bisa diikuti mata.
const SLOWEST: f32 = 2.6;
/// Pemasangan yang tidak selesai selama ini dianggap gagal.
const LONGEST: f32 = 180.0;
const COLORS: [u32; 5] = [0xe76624, 0xf2f2f2, 0x6aa5ff, 0x10a37f, 0xffb02e];

static REQUESTS: Mutex<Vec<Request>> = Mutex::new(Vec::new());

thread_local! {
    static INPUT: RefCell<(Input, bool)> = RefCell::new((Input::default(), false));
    static READER: RefCell<Option<(Bridge, *const Ui)>> = const { RefCell::new(None) };
}

/// Bagian pertama yang ditampilkan, dan isinya.
pub struct Scene {
    first: Phase,
    about: About,
    form: Form,
    recap: Option<Recap>,
}

/// Pihak yang menjalankan pertunjukannya.
pub trait Host {
    /// Mulai bekerja. `false` bila foldernya tidak bisa dipakai.
    fn start(&mut self, form: &Form) -> bool;
    /// `Some(true)` selesai, `Some(false)` gagal, `None` masih bekerja.
    fn progress(&mut self) -> Option<bool>;
    /// Menyimpan gambar kilas baliknya.
    fn save(&mut self) -> bool {
        false
    }
}

struct Chip {
    at: (f32, f32),
    speed: (f32, f32),
    spin: f32,
    color: u32,
    born: f32,
}

/// Acak yang selalu sama, untuk konfeti.
fn chance(seed: usize) -> f32 {
    let mixed = (seed as u32).wrapping_add(7).wrapping_mul(0x9E37_79B9);
    ((mixed ^ mixed >> 15).wrapping_mul(0x85EB_CA6B) >> 8) as f32 / (1 << 24) as f32
}

fn monitor() -> Option<(RECT, f32)> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi, mut same) = (96, 96);
    unsafe {
        let mut mouse = POINT::default();
        GetCursorPos(&mut mouse).ok();
        let monitor = MonitorFromPoint(mouse, MONITOR_DEFAULTTOPRIMARY);
        GetMonitorInfoW(monitor, &mut info).ok().ok()?;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same).ok()?;
    }
    Some((info.rcMonitor, dpi as f32 / 96.0))
}

struct Performance {
    window: HWND,
    stage: Stage,
    cast: Cast,
    panel: Sheet,
    ui: Ui,
    about: About,
    form: Form,
    recap: Option<Recap>,
    /// Hasil penyimpanan gambar kilas balik.
    saved: Option<bool>,
    phase: Phase,
    phase_since: f32,
    /// Halaman kilas balik terakhir yang sudah dibawakan maskot.
    told: Option<usize>,
    picking: Option<Receiver<Option<String>>>,
    shaken: f32,
    /// Ukuran layar dan sudut panelnya dalam piksel.
    screen: (f32, f32),
    corner: (f32, f32),
    scale: f32,
    rings: Vec<[f32; 4]>,
    chips: Vec<Chip>,
    time: f32,
    level: f32,
    leaving: Option<(f32, Choice)>,
    work: f32,
    hand: bool,
    still: bool,
    turn: usize,
}

impl Performance {
    fn new(window: HWND, area: RECT, scale: f32, words: Words, scene: Scene) -> windows::core::Result<Self> {
        let size = ((area.right - area.left) as u32, (area.bottom - area.top) as u32);
        let screen = (size.0 as f32, size.1 as f32);
        // Layar kecil atau berskala besar tetap harus memuat seluruh panelnya.
        let scale = scale.min(screen.1 * 0.62 / PANEL.1).min(screen.0 * 0.9 / PANEL.0).max(0.5);
        let stage = Stage::new(window, size)?;
        let pixels = ((PANEL.0 * scale).round() as usize, (PANEL.1 * scale).round() as usize);
        let canvas = Canvas::new(pixels.0 as i32, pixels.1 as i32, scale)?.with_app_font();
        let mut ui = Ui::new(canvas, &DARK, words);
        let corner = ((screen.0 - pixels.0 as f32) / 2.0, screen.1 * 0.06);
        ui.origin = (corner.0 / scale, corner.1 / scale);
        ui.still = !animates();
        Ok(Self {
            window,
            cast: Cast::new(screen, scale, words),
            panel: stage.sheet(pixels)?,
            stage,
            still: ui.still,
            ui,
            about: scene.about,
            form: scene.form,
            recap: scene.recap,
            saved: None,
            phase: scene.first,
            phase_since: 0.0,
            told: None,
            picking: None,
            shaken: f32::NEG_INFINITY,
            screen,
            corner,
            scale,
            rings: Vec::new(),
            chips: Vec::new(),
            time: 0.0,
            level: 0.0,
            leaving: None,
            work: 0.0,
            hand: false,
            turn: 0,
        })
    }

    fn enter(&mut self, phase: Phase) {
        (self.phase, self.phase_since) = (phase, self.time);
        // Tombol yang tadi difokus sudah tidak ada, jadi Enter tidak boleh menekannya lagi nanti.
        self.ui.focus = None;
    }

    /// Dialog dan pesan Windows harus bisa tampil di depan panggungnya.
    fn float(&self, on: bool) {
        let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        let place = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe { SetWindowPos(self.window, Some(place), 0, 0, 0, 0, keep) }.ok();
    }

    fn follow(&mut self, choice: Choice, host: &mut dyn Host) {
        match choice {
            Choice::Options => {
                self.form.space = folder::space(&self.form.folder);
                self.enter(Phase::Folder);
            }
            Choice::Back => self.enter(Phase::Ask),
            Choice::Next | Choice::Previous => {
                let Phase::Story(page) = self.phase else { return };
                let to = if choice == Choice::Next { page + 1 } else { page.saturating_sub(1) };
                self.enter(Phase::Story(to));
                self.ring((self.screen.0 / 2.0, self.screen.1 * 0.35), 0.8);
                if to + 1 == PAGES {
                    self.celebrate();
                }
            }
            Choice::Save => self.saved = Some(host.save()),
            Choice::Browse => {
                self.float(false);
                self.picking = Some(folder::pick(&self.form.folder));
            }
            Choice::Install | Choice::Remove if !host.start(&self.form) => {
                self.form.is_bad = true;
                if self.phase != Phase::Folder {
                    self.follow(Choice::Options, host);
                    self.form.is_bad = true;
                }
            }
            Choice::Install | Choice::Remove => {
                self.float(false);
                self.enter(if choice == Choice::Install { Phase::Work(0.0) } else { Phase::Undo(0.0) });
                self.ring((self.screen.0 / 2.0, self.screen.1 * 0.5), 1.0);
            }
            Choice::Cancel | Choice::Launch | Choice::Close => self.leaving = Some((self.time, choice)),
        }
    }

    fn ring(&mut self, at: (f32, f32), strength: f32) {
        if self.rings.len() >= RINGS {
            self.rings.remove(0);
        }
        self.rings.push([at.0, at.1, self.time, strength]);
    }

    fn celebrate(&mut self) {
        self.ring((self.screen.0 / 2.0, self.screen.1 / 2.0), 1.5);
        for index in 0..150 {
            let side = if index % 2 == 0 { 0.0 } else { 1.0 };
            let up = (1.05 + chance(index * 3) * 0.75) * self.screen.1;
            let across = (0.12 + chance(index * 3 + 1) * 0.75) * self.screen.0 * (1.0 - 2.0 * side);
            self.chips.push(Chip {
                at: (side * self.screen.0, self.screen.1 * 0.92),
                speed: (across, -up),
                spin: (chance(index * 3 + 2) - 0.5) * 16.0,
                color: COLORS[index % COLORS.len()],
                born: self.time + chance(index + 900) * 0.35,
            });
        }
    }

    /// Satu bingkai. Mengembalikan pilihan terakhir setelah tirainya tertutup.
    fn step(
        &mut self,
        input: Input,
        passed: f32,
        host: &mut dyn Host,
    ) -> windows::core::Result<Option<Choice>> {
        self.time += passed;
        let time = self.time;
        let mouse = input.mouse.unwrap_or((self.screen.0 / 2.0, self.screen.1 * 0.4));
        let clicked = input.pressed;
        let inner =
            |at: (f32, f32)| ((at.0 - self.corner.0) / self.scale, (at.1 - self.corner.1) / self.scale);
        let skips = self.phase == Phase::Open && (clicked || !input.keys.is_empty());
        let input = Input { mouse: input.mouse.map(inner), ..input };

        if let Phase::Work(_) | Phase::Undo(_) = self.phase {
            // Tanpa kabar selesai, batangnya melambat sebelum penuh.
            let since = time - self.phase_since;
            let answer = host.progress().or((since > LONGEST).then_some(false));
            let guess = 0.92 * (1.0 - (-since * 1.5).exp());
            let is_undo = matches!(self.phase, Phase::Undo(_));
            match answer {
                Some(false) => self.enter(if is_undo { Phase::Kept } else { Phase::Failed }),
                Some(true) if since >= SLOWEST && is_undo => self.enter(Phase::Parted),
                Some(true) if since >= SLOWEST => {
                    self.celebrate();
                    self.enter(Phase::Ready);
                }
                _ => {
                    let share = if answer.is_some() { (since / SLOWEST).max(guess).min(1.0) } else { guess };
                    self.phase = if is_undo { Phase::Undo(share) } else { Phase::Work(share) };
                }
            }
        }
        if let Some(answer) = self.picking.as_ref().and_then(|picking| picking.try_recv().ok()) {
            self.picking = None;
            self.float(true);
            if let Some(folder) = answer {
                (self.form.space, self.form.is_bad) = (folder::space(&folder), false);
                self.form.folder = folder;
            }
        }
        // Telinganya terisi selama memasang, dan terkuras selama mencopot.
        let goal = match self.phase {
            Phase::Work(share) => share,
            Phase::Undo(share) => 1.0 - share,
            Phase::Parted => 0.0,
            Phase::Ready | Phase::Part | Phase::Kept => 1.0,
            _ => 0.55 * show::smooth((time - 0.8) / 0.7),
        };
        self.level += (goal - self.level) * (1.0 - (-passed * 9.0).exp());

        let mut chosen = None;
        let (about, phase, level) = (&self.about, self.phase, self.level);
        let (recap, saved) = (self.recap.as_ref(), self.saved);
        let late = if self.still { 10.0 } else { 0.0 };
        let times = (time + late, time - self.phase_since + late);
        // Setelah pembukaannya selesai, panelnya cukup digambar setiap dua bingkai kecuali ada masukan.
        self.turn = self.turn.wrapping_add(1);
        let is_busy = input.pressed || input.released || !input.keys.is_empty() || !input.requests.is_empty();
        if time < 2.6 || times.1 < 1.2 || is_busy || !input.text.is_empty() || self.turn.is_multiple_of(2) {
            let form = &mut self.form;
            self.ui.frame(input, f64::from(time), |ui| {
                chosen = chosen.or(match (phase, recap) {
                    (Phase::Story(page), Some(recap)) => story::draw(ui, recap, page, times.1, saved),
                    _ => show::draw(ui, about, form, phase, times, level),
                });
            });
            self.stage.fill(&self.panel, self.ui.canvas.pixels());
        }
        self.hand = self.ui.hand;
        let is_over = self.phase == Phase::Open && (skips || time > OPENING)
            || self.phase == Phase::Parted && time - self.phase_since > FAREWELL;
        if is_over {
            chosen = Some(Choice::Close);
        }
        if let Some(choice) = chosen.filter(|_| self.leaving.is_none() && self.picking.is_none()) {
            self.follow(choice, host);
        }

        let task = match self.phase {
            Phase::Work(_) => Task::Type,
            Phase::Ready => Task::Cheer,
            Phase::Part | Phase::Undo(_) => Task::Plead,
            Phase::Parted => Task::Leave,
            Phase::Story(page) if page + 1 == PAGES => Task::Cheer,
            _ => Task::Rest,
        };
        // Maskotnya baru masuk setelah logonya lengkap.
        if time > 1.0 || self.still {
            for at in self.cast.step(&self.stage, time, passed, mouse, task, self.still) {
                self.ring(at, 0.9);
                self.shaken = time;
            }
            if let Phase::Story(page) = self.phase {
                // Bergantian membawakan halamannya. Yang di tengah tertutup panelnya.
                let teller = [1, 0, 3, 4, 1, 3, 0][page.min(PAGES - 1)];
                self.cast.is_narrow = true;
                if time - self.phase_since > 0.8 && self.told != Some(page) && self.cast.is_ready(teller) {
                    self.told = Some(page);
                    let line = self.ui.words.t(&format!("recap.say.{page}"));
                    self.cast.tell(&self.stage, teller, line, time);
                }
            } else if self.phase != Phase::Open {
                self.cast.is_narrow = matches!(self.phase, Phase::Folder | Phase::Part);
                self.cast.talk(&self.stage, time, task);
            }
        }
        if let Some(index) = self.cast.under(mouse).filter(|_| !self.hand) {
            self.hand = true;
            if clicked {
                self.cast.poke(&self.stage, index, time);
            }
        }
        if clicked && !self.still {
            self.ring(mouse, 0.55);
        }

        let goal = if matches!(self.phase, Phase::Work(_) | Phase::Undo(_)) { 1.0 } else { 0.0 };
        self.work += (goal - self.work) * (1.0 - (-passed * 4.0).exp());
        let close = self.leaving.map_or(0.0, |(from, _)| (time - from) / LEAVE);
        let mut rings = [[0.0, 0.0, f32::MAX, 0.0]; RINGS];
        rings.iter_mut().zip(&self.rings).for_each(|(slot, ring)| *slot = *ring);
        self.stage.begin(&Backdrop {
            size: [self.screen.0, self.screen.1],
            mouse: [mouse.0, mouse.1],
            time: if self.still { 3.0 } else { time },
            reveal: if self.still { 1.0 } else { (time / REVEAL).min(1.0) },
            close: close.min(1.0),
            scale: self.scale,
            work: if self.still { 0.0 } else { self.work },
            pad: [0.0; 3],
            rings: if self.still { [[0.0, 0.0, f32::MAX, 0.0]; RINGS] } else { rings },
        });
        let alpha = (1.0 - close * 2.2).clamp(0.0, 1.0);
        // Setiap pendaratan menggetarkan panelnya sebentar.
        let age = time - self.shaken;
        let shake = if self.still { 0.0 } else { (age * 55.0).sin() * (-age * 9.0).exp() * 5.0 * self.scale };
        self.stage.show(&self.panel, (self.corner.0, self.corner.1 + shake), alpha);
        self.cast.draw(&self.stage, time, alpha);
        self.confetti(alpha);
        self.stage.end()?;
        Ok(self.leaving.filter(|_| close >= 1.0 || self.still).map(|(_, choice)| choice))
    }

    fn confetti(&mut self, alpha: f32) {
        if self.still {
            return;
        }
        let (time, high, scale) = (self.time, self.screen.1, self.scale);
        self.chips.retain(|chip| time - chip.born < 5.0);
        for chip in self.chips.iter().filter(|chip| time > chip.born) {
            let age = time - chip.born;
            // Hambatan udara: cepat melambat ke samping, lalu melayang turun.
            let slowed = (1.0 - (-age * 1.9).exp()) / 1.9;
            let at = (
                chip.at.0 + chip.speed.0 * slowed,
                chip.at.1 + chip.speed.1 * slowed + high * 0.21 * age * age,
            );
            let flat = (age * chip.spin * 0.6).cos().abs().max(0.15);
            let faded = alpha * (1.0 - (age - 3.6) / 1.4).clamp(0.0, 1.0);
            self.stage.chip(at, (6.5 * scale, 3.6 * scale * flat), age * chip.spin, chip.color, faded);
        }
    }
}

/// Menjalankan pertunjukannya sampai pengguna memilih atau pembukaannya selesai. Harus di thread tersendiri.
fn perform(words: Words, scene: Scene, host: &mut dyn Host) -> Result<Choice, Box<dyn std::error::Error>> {
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let (area, scale) = monitor().ok_or("tidak ada monitor")?;
    let window = unsafe {
        let class = WNDCLASSW { lpfnWndProc: Some(handle), lpszClassName: CLASS, ..Default::default() };
        // Pendaftaran kedua gagal tanpa akibat, karena kelasnya sudah ada.
        RegisterClassW(&class);
        let style = WS_EX_NOREDIRECTIONBITMAP
            | WS_EX_TOPMOST
            | if scene.first != Phase::Open { WS_EX_APPWINDOW } else { WS_EX_TOOLWINDOW };
        let (wide, high) = (area.right - area.left, area.bottom - area.top);
        CreateWindowExW(
            style,
            CLASS,
            w!("Tokki"),
            WS_POPUP,
            area.left,
            area.top,
            wide,
            high,
            None,
            None,
            None,
            None,
        )?
    };
    let result = play(window, area, scale, words, scene, host);
    READER.with(|slot| slot.borrow_mut().take());
    unsafe { DestroyWindow(window) }.ok();
    result
}

fn play(
    window: HWND,
    area: RECT,
    scale: f32,
    words: Words,
    scene: Scene,
    host: &mut dyn Host,
) -> Result<Choice, Box<dyn std::error::Error>> {
    let mut show = Box::new(Performance::new(window, area, scale, words, scene)?);
    let target = window.0 as isize;
    let ask = move |request| {
        REQUESTS.lock().unwrap().push(request);
        unsafe { PostMessageW(Some(HWND(target as _)), WM_NULL, WPARAM(0), LPARAM(0)) }.ok();
    };
    READER.with(|slot| *slot.borrow_mut() = Some((Bridge::new(window, Box::new(ask)), &raw const show.ui)));
    unsafe {
        ShowWindow(window, SW_SHOW).ok().ok();
        SetForegroundWindow(window).ok().ok();
        SetFocus(Some(window)).ok();
    }
    let mut last = Instant::now();
    let mut pace = 1.0 / 60.0;
    let mut message = MSG::default();
    loop {
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            if message.message == WM_QUIT {
                return Ok(Choice::Cancel);
            }
            unsafe {
                TranslateMessage(&message).ok().ok();
                DispatchMessageW(&message);
            }
        }
        // Jeda yang tidak rata membuat gerakannya tersentak, jadi langkahnya mengikuti rata-ratanya.
        pace += (last.elapsed().as_secs_f32().min(0.05) - pace) * 0.15;
        let passed = pace;
        last = Instant::now();
        let mut input = INPUT.with(|slot| {
            let mut slot = slot.borrow_mut();
            let next = Input { mouse: slot.0.mouse, down: slot.0.down, ..Default::default() };
            std::mem::replace(&mut slot.0, next)
        });
        input.requests = std::mem::take(&mut REQUESTS.lock().unwrap());
        if INPUT.with(|slot| std::mem::take(&mut slot.borrow_mut().1)) {
            input.keys.push(Key { code: keys::ESCAPE, ctrl: false, shift: false });
        }
        if let Some(choice) = show.step(input, passed, host)? {
            return Ok(choice);
        }
        let events =
            READER.with(|slot| slot.borrow_mut().as_mut().and_then(|(bridge, _)| bridge.update(&show.ui)));
        if let Some(events) = events {
            events.raise();
        }
        let shape = match (show.hand, show.ui.typing_cursor) {
            (_, true) => IDC_IBEAM,
            (true, _) => IDC_HAND,
            _ => IDC_ARROW,
        };
        unsafe { SetCursor(LoadCursorW(None, shape).ok()) };
    }
}

extern "system" fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let pass = || unsafe { DefWindowProcW(window, message, wparam, lparam) };
    let point = || (f32::from(lparam.0 as u16 as i16), f32::from((lparam.0 >> 16) as u16 as i16));
    let change = |edit: &dyn Fn(&mut Input)| INPUT.with(|slot| edit(&mut slot.borrow_mut().0));
    match message {
        WM_MOUSEMOVE => change(&|input| input.mouse = Some(point())),
        WM_LBUTTONDOWN => {
            change(&|input| (input.mouse, input.pressed, input.down) = (Some(point()), true, true));
        }
        WM_LBUTTONUP => {
            change(&|input| (input.mouse, input.released, input.down) = (Some(point()), true, false));
        }
        WM_KEYDOWN => {
            let held = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
            let (shift, ctrl) = (held(VK_SHIFT), held(VK_CONTROL));
            change(&|input| input.keys.push(Key { code: wparam.0 as u16, ctrl, shift }));
        }
        WM_CHAR => change(&|input| {
            let letter = char::from_u32(wparam.0 as u32).filter(|letter| !letter.is_control());
            input.text.extend(letter);
        }),
        // Bentuk kursornya diatur setiap bingkai.
        WM_SETCURSOR => return LRESULT(1),
        // Alt+F4 sama dengan Esc.
        WM_CLOSE => INPUT.with(|slot| slot.borrow_mut().1 = true),
        WM_GETOBJECT => {
            let answer = READER.with(|slot| {
                let mut slot = slot.try_borrow_mut().ok()?;
                let (bridge, ui) = slot.as_mut()?;
                // Hidup selama jendelanya ada, dan hanya dibaca di antara dua bingkai.
                bridge.answer(unsafe { &**ui }, wparam.0, lparam.0)
            });
            return answer.map_or_else(pass, LRESULT);
        }
        _ => return pass(),
    }
    LRESULT(0)
}

struct Nobody;

impl Host for Nobody {
    fn start(&mut self, _: &Form) -> bool {
        true
    }
    fn progress(&mut self) -> Option<bool> {
        None
    }
}

/// Pembukaan singkat di depan aplikasinya. Klik atau tombol apa pun melewatinya.
pub fn opening(language: &str) {
    let words = Words::new(language);
    let scene = Scene { first: Phase::Open, about: About::default(), form: Form::default(), recap: None };
    std::thread::spawn(move || {
        if let Err(error) = perform(words, scene, &mut Nobody) {
            eprintln!("pembukaan dilewati: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Quick(usize, usize);

    impl Host for Quick {
        fn start(&mut self, form: &Form) -> bool {
            self.0 += 1;
            form.folder.starts_with("C:")
        }
        fn progress(&mut self) -> Option<bool> {
            self.1 += 1;
            (self.1 > 30).then_some(true)
        }
    }

    /// Memainkan satu pertunjukan. `keys` berisi nomor bingkai dan tombol yang ditekan di sana.
    fn rehearse(name: &str, first: Phase, presses: &[(usize, u16)]) -> (Option<Choice>, usize) {
        let area = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let window = unsafe {
            let class = WNDCLASSW { lpfnWndProc: Some(handle), lpszClassName: CLASS, ..Default::default() };
            RegisterClassW(&class);
            let style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW;
            CreateWindowExW(style, CLASS, w!(""), WS_POPUP, 0, 0, 1920, 1080, None, None, None, None).unwrap()
        };
        let about = About { version: "9.9.9".into(), existing: None, needs: 23_000_000 };
        let form = Form { folder: "C:\\Contoh\\Tokki".into(), shortcut: true, ..Default::default() };
        let mut show = Performance::new(
            window,
            area,
            1.25,
            Words::new("id"),
            Scene { first, about, form, recap: Some(story::sample()) },
        )
        .unwrap();
        (show.still, show.ui.still) = (false, false);
        let mut host = Quick(0, 0);
        let folder = std::env::var_os("TOKKI_SHOTS").map(std::path::PathBuf::from);
        let (mut slowest, mut all, mut count) = (0.0_f32, 0.0_f32, 0.0_f32);
        let mut ended = None;
        for index in 0..1100 {
            let pressed = presses.iter().filter(|(at, _)| *at == index);
            let input = Input {
                mouse: Some((900.0 + index as f32, 640.0)),
                keys: pressed.map(|(_, code)| Key { code: *code, ctrl: false, shift: false }).collect(),
                ..Default::default()
            };
            // Model maskotnya disiapkan di thread lain.
            if index == 62 {
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
            let start = Instant::now();
            ended = show.step(input, 1.0 / 60.0, &mut host).unwrap();
            if index > 120 {
                let took = start.elapsed().as_secs_f32();
                (slowest, all, count) = (slowest.max(took), all + took, count + 1.0);
            }
            if let Some(folder) = folder.as_ref().filter(|_| index % 20 == 0) {
                let bytes: Vec<u8> =
                    show.stage.read().unwrap().iter().flat_map(|one| one.to_le_bytes()).collect();
                std::fs::write(folder.join(format!("{name}-{index:03}.bgra")), bytes).unwrap();
            }
            if ended.is_some() {
                break;
            }
        }
        drop(show);
        unsafe { DestroyWindow(window) }.unwrap();
        println!("{name}: rata-rata {:.1} ms, terlama {:.1} ms", all / count * 1000.0, slowest * 1000.0);
        (ended, host.0)
    }

    /// Memainkan pemasangan dan pencopotan di jendela tersembunyi, dan menyimpan gambarnya:
    /// `TOKKI_SHOTS=<folder> cargo test plays_the_whole_setup -- --ignored --nocapture`
    #[test]
    #[ignore = "membutuhkan kartu grafis"]
    fn plays_the_whole_setup() {
        // Tab dua kali sampai ke Folder dan opsi, kembali dengan Esc, lalu memasang dan membuka aplikasinya.
        let presses = [
            (240, keys::TAB),
            (242, keys::TAB),
            (244, keys::ENTER),
            (330, keys::ESCAPE),
            (390, keys::ENTER),
            (800, keys::ENTER),
        ];
        assert_eq!(rehearse("pasang", Phase::Ask, &presses), (Some(Choice::Launch), 1));
        // Tidak jadi mencopot adalah pilihan yang aman, jadi Esc tidak pernah mencopot.
        assert_eq!(rehearse("batal", Phase::Part, &[(200, keys::ESCAPE)]), (Some(Choice::Cancel), 0));
        // Setiap halaman kilas balik dibuka dengan panah kanan, lalu ditutup dengan Esc.
        let mut pages: Vec<_> = (0..PAGES - 1).map(|page| (200 + page * 120, keys::RIGHT)).collect();
        pages.push((200 + (PAGES - 1) * 120, keys::ESCAPE));
        assert_eq!(rehearse("kilas", Phase::Story(0), &pages), (Some(Choice::Close), 0));
        let presses = [(240, keys::TAB), (242, keys::TAB), (244, keys::TAB), (246, keys::ENTER)];
        assert_eq!(rehearse("copot", Phase::Part, &presses), (Some(Choice::Close), 1));
    }
}
