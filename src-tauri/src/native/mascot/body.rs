//! Gerak jatuh maskot: pijakannya, lompatannya ke jendela lain, dan ayunannya saat diangkat.

use tauri::AppHandle;
use windows::Win32::Foundation::RECT;

use super::ledges::{self, Ledge};
use super::orders::Order;

/// Percepatan jatuh dalam piksel logis per detik kuadrat.
pub const GRAVITY: f32 = 2600.0;
/// Bagian bawah jendela maskot di bawah telapaknya, yang hanya berisi bayangan.
pub const SOLE: f32 = 0.1;
const LAND_SECONDS: f32 = 0.45;
/// Seberapa sering jendela lain dilihat: jarang saat berpijak, sering saat jatuh.
const LOOK: f32 = 0.3;
const LOOK_FALLING: f32 = 0.05;
/// Lompatan melewati tujuannya setinggi ini sebelum mendarat.
const CLEARANCE: f32 = 50.0;
/// Jendela yang lebih jauh dari ini ke samping tidak dilompati.
const FARTHEST: f32 = 620.0;
/// Jendela yang berpindah lebih jauh dari ini dalam satu bingkai dianggap ditata ulang, bukan digeser.
const JERK: f32 = 400.0;
/// Lama menempel di tempat tugasnya setelah mendarat.
const ERRAND_SECONDS: f32 = 1.1;

/// Tugas yang dikerjakan begitu maskot mendarat.
pub struct Errand(pub Order);

impl Errand {
    /// Dikerjakan di thread lain, karena desktop bisa lama menjawab.
    pub fn run(self, app: &AppHandle, work: RECT) {
        let app = app.clone();
        std::thread::spawn(move || self.0.carry_out(&app, work));
    }
}

/// Lompatan yang menunggu maskotnya berdiri.
pub struct Leap {
    pub x: f32,
    pub top: f32,
    pub errand: Option<Errand>,
}

/// Jendela yang sedang dipijak dan letak terakhirnya.
#[derive(Clone, Copy)]
struct Perch {
    window: isize,
    at: (i32, i32),
}

pub struct Body {
    /// Laju mendatar dan turun dalam piksel per detik, selama tidak berpijak.
    pub flight: Option<(f32, f32)>,
    pub leap: Option<Leap>,
    /// Boleh berjalan melewati tepi jendelanya.
    pub strolls: bool,
    pub landed: f32,
    pub air: f32,
    pub swing: f32,
    swing_speed: f32,
    before: Option<f32>,
    perch: Option<Perch>,
    ledges: Vec<Ledge>,
    looked: f32,
    /// Titik tertinggi sejak meninggalkan pijakannya.
    highest: f32,
    errand: Option<(f32, Errand)>,
    held_until: f32,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            flight: None,
            leap: None,
            strolls: false,
            landed: f32::NEG_INFINITY,
            air: 0.0,
            swing: 0.0,
            swing_speed: 0.0,
            before: None,
            perch: None,
            ledges: Vec::new(),
            looked: f32::NEG_INFINITY,
            highest: 0.0,
            errand: None,
            held_until: f32::NEG_INFINITY,
        }
    }
}

impl Body {
    /// Melupakan pijakan dan lompatannya, misalnya karena diangkat.
    pub fn rest(&mut self) {
        (self.flight, self.leap, self.perch, self.errand) = (None, None, None, None);
        self.held_until = f32::NEG_INFINITY;
    }

    pub fn is_busy(&self) -> bool {
        self.flight.is_some() || self.leap.is_some()
    }

    pub fn landing(&self, time: f32) -> f32 {
        (1.0 - (time - self.landed) / LAND_SECONDS).clamp(0.0, 1.0)
    }

    pub fn is_moving(&self, time: f32) -> bool {
        self.is_busy() || self.air > 0.0 || self.landing(time) > 0.0 || self.swing.abs() > 0.004
    }

    /// Ayunan seperti bandul saat dibawa, lalu tenang lagi.
    pub fn sway(&mut self, x: f32, scale: f32, is_held: bool, passed: f32) {
        let speed = self.before.map_or(0.0, |before| (x - before) / passed.max(1e-3) / scale);
        self.before = Some(x);
        let goal = if is_held { (-speed / 1600.0).clamp(-0.4, 0.4) } else { 0.0 };
        self.swing_speed += ((goal - self.swing) * 90.0 - self.swing_speed * 9.0) * passed;
        self.swing = (self.swing + self.swing_speed * passed).clamp(-0.5, 0.5);
        let most = passed / 0.18;
        let up = if is_held || self.flight.is_some() { 1.0 } else { 0.0 };
        self.air += (up - self.air).clamp(-most, most);
    }

    pub fn look(&mut self, work: &RECT, high: f32, least: f32, clock: f32) {
        let every = if self.flight.is_some() { LOOK_FALLING } else { LOOK };
        if clock - self.looked >= every {
            self.looked = clock;
            self.ledges = ledges::ledges(&ledges::panes(), work, high, least);
        }
    }

    /// Pergeseran jendela yang dipijak sejak bingkai sebelumnya. Bila hilang, pijakannya dilepas.
    pub fn ride(&mut self) -> Option<(f32, f32)> {
        let perch = self.perch.as_mut()?;
        let area = ledges::area_of(perch.window);
        let moved = area.map(|area| (area.left - perch.at.0, area.top - perch.at.1));
        let Some((x, y)) = moved.filter(|(x, y)| (x.abs().max(y.abs()) as f32) < JERK) else {
            let window = perch.window;
            self.ledges.retain(|ledge| ledge.window != window);
            self.perch = None;
            return None;
        };
        if (x, y) == (0, 0) {
            return None;
        }
        perch.at = (perch.at.0 + x, perch.at.1 + y);
        let (x, y, window) = (x as f32, y as f32, perch.window);
        for ledge in self.ledges.iter_mut().filter(|ledge| ledge.window == window) {
            (ledge.left, ledge.right, ledge.top) = (ledge.left + x, ledge.right + x, ledge.top + y);
        }
        Some((x, y))
    }

    fn sit_on(&mut self, window: isize) {
        self.perch = ledges::area_of(window).map(|area| Perch { window, at: (area.left, area.top) });
    }

    /// Tepi jendela yang sedang dipijak di bawah `x`.
    pub fn footing(&self, x: f32) -> Option<Ledge> {
        let perch = self.perch?;
        self.ledges.iter().find(|ledge| ledge.window == perch.window && ledge.holds(x)).copied()
    }

    pub fn is_supported(&mut self, x: f32, sole: f32, ground: f32, clock: f32) -> bool {
        if sole >= ground - 1.0 {
            self.perch = None;
            return true;
        }
        if clock < self.held_until || self.footing(x).is_some() {
            return true;
        }
        // Baru muncul, dan letak tersimpannya kebetulan masih di atas sebuah jendela.
        let near = self.ledges.iter().find(|ledge| ledge.holds(x) && (ledge.top - sole).abs() <= 3.0);
        let Some(window) = near.map(|ledge| ledge.window) else { return false };
        self.sit_on(window);
        true
    }

    pub fn drop_from(&mut self, sole: f32, across: f32) {
        self.flight = Some((across, 0.0));
        self.highest = sole;
        self.perch = None;
    }

    /// Melompat ke tujuannya. Benar bila lompatannya baru dimulai.
    pub fn launch(&mut self, x: f32, sole: f32, scale: f32) -> bool {
        let Some(leap) = self.leap.take() else { return false };
        let speed = throw((x, sole), (leap.x, leap.top), scale);
        self.drop_from(sole, 0.0);
        self.flight = Some(speed);
        self.highest = sole.min(leap.top) - CLEARANCE * scale;
        self.errand = leap.errand.map(|errand| (leap.top, errand));
        true
    }

    /// Tinggi pijakan yang tersentuh saat turun dari `from` ke `to`, dan sejauh apa jatuhnya.
    pub fn touch(&mut self, x: f32, from: f32, to: f32, ground: f32) -> Option<(f32, f32)> {
        // Yang sedang disuruh tidak berhenti di jendela lain di tengah jalan.
        let (top, window) = if let Some((top, _)) = &self.errand {
            (to >= *top).then_some((*top, None))?
        } else if let Some(ledge) = ledges::crossed(&self.ledges, x, from, to) {
            (ledge.top, Some(ledge.window))
        } else {
            (to >= ground).then_some((ground, None))?
        };
        self.flight = None;
        if let Some(window) = window {
            self.sit_on(window);
        }
        Some((top.min(ground), top - self.highest))
    }

    /// Tugas di tempat ia baru mendarat. Ia menempel di sana sebentar sebelum jatuh.
    pub fn arrive(&mut self, clock: f32) -> Option<Errand> {
        let (_, errand) = self.errand.take()?;
        self.held_until = clock + ERRAND_SECONDS;
        Some(errand)
    }

    /// Jendela yang bisa dicapai dari sini. Yang sedang dipakai pengguna didahulukan.
    pub fn climb(&self, x: f32, sole: f32, half: f32, scale: f32, pick: f32) -> Option<Leap> {
        let here = self.footing(x);
        let reachable: Vec<(isize, f32, f32)> = self
            .ledges
            .iter()
            .filter(|ledge| here.is_none_or(|here| here != **ledge))
            .filter_map(|ledge| {
                let pad = half.min((ledge.right - ledge.left) / 2.0);
                let to = x.clamp(ledge.left + pad, ledge.right - pad);
                // Turun hanya bila tujuannya tidak tertutup tepi yang sedang dipijak.
                let is_blocked = ledge.top > sole && here.is_some_and(|here| here.holds(to));
                ((to - x).abs() <= FARTHEST * scale && !is_blocked).then_some((ledge.window, to, ledge.top))
            })
            .collect();
        let front = ledges::foreground();
        let chosen = reachable
            .iter()
            .find(|one| one.0 == front)
            .or_else(|| reachable.get((pick * reachable.len() as f32) as usize))?;
        Some(Leap { x: chosen.1, top: chosen.2, errand: None })
    }
}

/// Laju awal supaya lompatan dari `from` turun tepat di `to`.
fn throw(from: (f32, f32), to: (f32, f32), scale: f32) -> (f32, f32) {
    let gravity = GRAVITY * scale;
    let rise = (from.1 - to.1).max(0.0) + CLEARANCE * scale;
    let drop = to.1 - (from.1 - rise);
    let seconds = (2.0 * rise / gravity).sqrt() + (2.0 * drop / gravity).sqrt();
    ((to.0 - from.0) / seconds, -(2.0 * gravity * rise).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledge(window: isize, left: f32, right: f32, top: f32) -> Ledge {
        Ledge { window, left, right, top }
    }

    /// Mengikuti lompatan bingkai demi bingkai, seperti di jendelanya.
    fn fly(body: &mut Body, mut at: (f32, f32), ground: f32) -> ((f32, f32), f32) {
        let passed = 1.0 / 60.0;
        for step in 1..600 {
            let (across, down) = body.flight.unwrap();
            let down = down + GRAVITY * passed;
            body.flight = Some((across, down));
            let goal = (at.0 + across * passed, at.1 + down * passed);
            if down > 0.0
                && let Some((top, _)) = body.touch(goal.0, at.1, goal.1, ground)
            {
                return ((goal.0, top), step as f32 * passed);
            }
            at = goal;
        }
        panic!("tidak pernah mendarat");
    }

    #[test]
    fn a_leap_lands_on_the_chosen_window() {
        for (top, x) in [(300.0, 900.0), (820.0, 200.0), (1000.0, 700.0)] {
            let mut body = Body { ledges: vec![ledge(7, x - 80.0, x + 80.0, top)], ..Body::default() };
            body.leap = Some(Leap { x, top, errand: None });
            assert!(body.launch(500.0, 900.0, 1.0));
            let (at, seconds) = fly(&mut body, (500.0, 900.0), 1200.0);
            assert_eq!(at.1, top);
            assert!((at.0 - x).abs() < 25.0 && seconds < 2.0, "{at:?} setelah {seconds} detik");
            assert!(body.flight.is_none());
        }
    }

    #[test]
    fn it_falls_to_the_ground_when_nothing_holds_it() {
        let mut body = Body::default();
        assert!(!body.is_supported(500.0, 300.0, 1000.0, 0.0));
        body.drop_from(300.0, 0.0);
        let (at, _) = fly(&mut body, (500.0, 300.0), 1000.0);
        assert_eq!(at, (500.0, 1000.0));
        assert!(body.is_supported(500.0, 1000.0, 1000.0, 0.0));
    }

    #[test]
    fn it_only_climbs_what_it_can_reach() {
        let near = ledge(1, 300.0, 900.0, 400.0);
        let body = Body { ledges: vec![near, ledge(2, 3000.0, 3400.0, 400.0)], ..Body::default() };
        let leap = body.climb(250.0, 1000.0, 80.0, 1.0, 0.99).unwrap();
        assert_eq!((leap.x, leap.top), (380.0, 400.0));
        assert!(body.climb(1800.0, 1000.0, 80.0, 1.0, 0.0).is_none());
    }

    #[test]
    fn the_swing_settles_after_it_is_released() {
        let mut body = Body::default();
        for step in 0..30 {
            body.sway(step as f32 * 20.0, 1.0, true, 1.0 / 60.0);
        }
        assert!(body.swing < -0.2 && body.air == 1.0);
        for _ in 0..240 {
            body.sway(600.0, 1.0, false, 1.0 / 60.0);
        }
        assert!(body.swing.abs() < 0.01 && body.air == 0.0);
    }
}
