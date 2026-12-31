//! Bermalasan: saat laptopnya menganggur, maskot melompat ke tengah layar sambil membesar, lalu berbaring.
//! Begitu penggunanya kembali, ia buru-buru pulang ke tempatnya.

use windows::Win32::Foundation::RECT;
use windows::Win32::System::Power::{CallNtPowerInformation, SystemExecutionState};

use super::Kind;
use super::body::SOLE;
use super::model::UNIT;
use super::nature;
use super::signs::Sprite;

/// Papan ketik dan tetikus diam selama ini, dan tidak ada alat AI yang bekerja.
pub const AFTER: f32 = 3.0 * 60.0;
/// Setelah berbaring selama ini, ia tertidur.
const DOZE: f32 = 75.0;
const GO: f32 = 1.5;
const HURRY: f32 = 0.55;
/// Tinggi jendelanya dibanding layar kerja, dan lebarnya dibanding tingginya.
const TALL: f32 = 0.6;
const WIDE: f32 = 1.1;
/// Tinggi lompatannya dalam piksel logis.
const HOP: f32 = 110.0;
/// Gambar tiap detik saat berbaring. Gerakannya pelan, jadi kartu grafisnya tidak perlu bekerja keras.
pub const PACE: f32 = 1.0 / 15.0;
/// Yang datang membawa pengingat tidak sebesar yang bermalasan, supaya kartunya muat di atasnya.
const CALLING: f32 = 0.72;
const DISPLAY_REQUIRED: u32 = 2;

/// Aplikasi lain meminta layarnya tetap menyala, misalnya karena sedang memutar video.
pub fn is_screen_in_use() -> bool {
    let mut state = 0u32;
    let size = size_of::<u32>() as u32;
    let out = (&raw mut state).cast();
    let done = unsafe { CallNtPowerInformation(SystemExecutionState, None, 0, Some(out), size) };
    done.is_ok() && state & DISPLAY_REQUIRED != 0
}

/// Ukuran jendelanya selama bermalasan.
pub fn size(work: &RECT) -> (i32, i32) {
    let high = (work.bottom - work.top) as f32 * TALL;
    ((high * WIDE).round() as i32, high.round() as i32)
}

pub struct Laze {
    /// Titik telapaknya sebelum berangkat, dan tinggi jendelanya saat itu.
    home: (f32, f32),
    small: f32,
    share: f32,
    since: f32,
    /// Seberapa rebah badannya. Yang datang membawa pengingat tetap berdiri.
    down: f32,
}

/// Letak dan pose pada satu bingkai.
pub struct Spot {
    pub at: (f32, f32),
    pub grow: f32,
    pub laze: f32,
    pub air: f32,
}

impl Laze {
    pub fn new(home: (f32, f32), small: f32, clock: f32) -> Self {
        Self { home, small, share: 0.0, since: clock, down: 0.0 }
    }

    /// Tinggi maskotnya di layar dalam piksel, termasuk telinganya.
    pub fn tall(&self, work: &RECT) -> f32 {
        let high = size(work).1 as f32 * CALLING * UNIT;
        high * if self.down > 0.5 { 1.4 } else { 2.15 }
    }

    pub fn is_asleep(&self, clock: f32) -> bool {
        clock - self.since > DOZE
    }

    pub fn is_settled(&self) -> bool {
        self.share >= 1.0
    }

    /// Kosong bila sudah kembali ke tempatnya.
    pub fn step(&mut self, stays: bool, lies: bool, passed: f32, work: &RECT, scale: f32) -> Option<Spot> {
        self.share += if stays { passed / GO } else { -passed / HURRY };
        if self.share <= 0.0 && !stays {
            return None;
        }
        self.share = self.share.min(1.0);
        let goal = if lies && stays { ((self.share - 0.55) / 0.45).max(0.0) } else { 0.0 };
        let most = passed / 0.5;
        self.down += (goal - self.down).clamp(-most, most);
        let size = size(work);
        let (wide, high) = (size.0 as f32, size.1 as f32);
        let share = self.share * self.share * (3.0 - 2.0 * self.share);
        // Badan yang berbaring setinggi kira-kira satu satuan adegan di atas telapaknya.
        let middle = (
            (work.left + work.right) as f32 / 2.0,
            (work.top + work.bottom) as f32 / 2.0 + high * UNIT * 0.5,
        );
        let mix = |from: f32, to: f32| from + (to - from) * share;
        let hop = (share * std::f32::consts::PI).sin();
        let feet = (mix(self.home.0, middle.0), mix(self.home.1, middle.1) - hop * HOP * scale);
        Some(Spot {
            at: (feet.0 - wide / 2.0, feet.1 - high * (1.0 - SOLE)),
            grow: mix(self.small / high, if lies { 1.0 } else { CALLING }),
            laze: self.down,
            air: hop * 0.8,
        })
    }
}

/// Tandanya melayang dari kepala yang sudah rebah, bukan dari tempat biasanya.
pub fn shift(sprites: &mut [Sprite], kind: Kind, laze: f32) {
    let side = if nature::of(kind).hold.is_some() { 1.0 } else { -1.0 };
    for sprite in sprites {
        sprite.at[0] += (side * 0.95 - 0.5) * laze;
        sprite.at[1] += 0.12 * laze;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_ends_in_the_middle_and_hurries_home() {
        let work = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let mut laze = Laze::new((1700.0, 1000.0), 202.0, 0.0);
        let first = laze.step(true, true, 0.001, &work, 1.0).unwrap();
        // Berangkat dari tempat dan ukuran semula, supaya pergantian jendelanya tidak terlihat.
        let size = size(&work);
        let feet = |spot: &Spot| (spot.at.0 + size.0 as f32 / 2.0, spot.at.1 + size.1 as f32 * (1.0 - SOLE));
        assert!((feet(&first).0 - 1700.0).abs() < 1.0 && (feet(&first).1 - 1000.0).abs() < 1.0);
        assert!((first.grow * size.1 as f32 - 202.0).abs() < 1.0 && first.laze == 0.0);
        let mut last = first;
        for _ in 0..150 {
            last = laze.step(true, true, 1.0 / 60.0, &work, 1.0).unwrap();
        }
        assert!(laze.is_settled() && (last.grow, last.laze) == (1.0, 1.0));
        assert!((feet(&last).0 - 960.0).abs() < 1.0 && last.air < 0.01);
        assert!(!laze.is_asleep(DOZE) && laze.is_asleep(DOZE + 1.0));
        let steps = (0..120).take_while(|_| laze.step(false, true, 1.0 / 60.0, &work, 1.0).is_some()).count();
        assert!(steps < 40, "terlalu lama menghalangi: {steps}");
    }
}
