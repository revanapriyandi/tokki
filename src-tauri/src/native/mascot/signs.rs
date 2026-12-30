//! Tanda kecil yang melayang dari kepala, sama dengan `particles.ts`. Terbaca juga oleh pengguna yang tidak
//! membedakan warna mata.

use windows::core::Result;

use super::super::canvas::{Align, Canvas, Font, Ink, Rect};
use super::Emotion;
use super::gpu::Image;
use super::model::rgb;

const LIFE: f32 = 1.7;
const POOL: usize = 6;

/// Tanda, warna, dan jarak antarkemunculannya dalam detik.
const SIGNS: [(Emotion, &str, u32, f32); 10] = [
    (Emotion::Love, "♥", 0xff5f7e, 0.35),
    (Emotion::Happy, "♪", 0xffb02e, 0.55),
    (Emotion::Sleep, "z", 0x9db8ff, 1.5),
    (Emotion::Surprised, "!", 0xffb02e, 0.5),
    (Emotion::Panic, "!", 0xff5a5a, 0.7),
    (Emotion::Angry, "╬", 0xff4a3d, 0.8),
    (Emotion::Sad, "…", 0x7ea6d8, 1.6),
    (Emotion::Dizzy, "★", 0xffc933, 0.3),
    (Emotion::Bored, "…", 0xa3a8b4, 2.2),
    (Emotion::Curious, "?", 0x7cc4ff, 2.4),
];
pub const CELLS: usize = SIGNS.len();

#[derive(Debug, Clone, Copy)]
pub struct Sprite {
    /// Urutan tandanya di dalam gambar.
    pub cell: usize,
    pub at: [f32; 3],
    pub size: f32,
    pub alpha: f32,
}

struct Sign {
    cell: usize,
    born: f32,
    drift: f32,
}

#[derive(Default)]
pub struct Signs {
    flying: Vec<Sign>,
    count: usize,
    last: Option<f32>,
}

impl Signs {
    pub fn update(&mut self, emotion: Emotion, time: f32) -> Vec<Sprite> {
        self.flying.retain(|sign| time - sign.born < LIFE);
        if let Some(cell) = SIGNS.iter().position(|(of, ..)| *of == emotion)
            && self.last.is_none_or(|last| time - last >= SIGNS[cell].3)
        {
            self.last = Some(time);
            self.count += 1;
            if self.flying.len() == POOL {
                self.flying.remove(0);
            }
            self.flying.push(Sign { cell, born: time, drift: (self.count % 3) as f32 - 1.0 });
        }
        let sprite = |sign: &Sign| {
            let age = (time - sign.born) / LIFE;
            Sprite {
                cell: sign.cell,
                at: [0.52 + sign.drift * 0.1 + (age * 5.0).sin() * 0.04, 1.62 + age * 0.4, 0.7],
                size: 0.3 + age * 0.12,
                // Muncul berangsur, supaya tidak ada yang tiba-tiba ada.
                alpha: ((1.0 - age) * 2.2).min(age * 12.0).clamp(0.0, 1.0),
            }
        };
        self.flying.iter().map(sprite).collect()
    }
}

/// Semua tanda berjajar dalam satu gambar, setinggi `side` piksel.
pub fn draw(side: usize) -> Result<Image> {
    let width = side * CELLS;
    let mut canvas = Canvas::new(width as i32, side as i32, side as f32 / 96.0)?;
    for (index, (_, text, ..)) in SIGNS.iter().enumerate() {
        let area = Rect::new(index as f32 * 96.0, 2.0, 96.0, 96.0);
        canvas.label(text, area, Font { size: 76.0, weight: 800 }, Ink(0xffffff, 1.0), Align::Center);
    }
    let cover: Vec<f32> = canvas.pixels().iter().map(|pixel| (pixel >> 24) as f32 / 255.0).collect();
    let reach = 6.0 * side as f32 / 96.0;
    let steps = reach.ceil() as i32;
    let mut pixels = Vec::with_capacity(width * side * 4);
    for (at, inside) in cover.iter().enumerate() {
        let (x, y) = ((at % width) as i32, (at / width) as i32);
        let cell = x / side as i32;
        // Garis tepi putih menjaga tanda tetap terbaca di atas aplikasi apa pun.
        let mut edge = *inside;
        for (dx, dy) in (-steps..=steps).flat_map(|dy| (-steps..=steps).map(move |dx| (dx, dy))) {
            let near = (reach + 0.5 - f64::from(dx * dx + dy * dy).sqrt() as f32).clamp(0.0, 1.0);
            let (nx, ny) = (x + dx, y + dy);
            if near > 0.0 && ny >= 0 && ny < side as i32 && nx >= 0 && nx / side as i32 == cell {
                edge = edge.max(near * cover.get(ny as usize * width + nx as usize).copied().unwrap_or(0.0));
            }
        }
        let color = rgb(SIGNS[cell as usize].2);
        pixels.extend(color.map(|part| ((part * inside + edge - inside) * 255.0).round() as u8));
        pixels.push((edge * 255.0).round() as u8);
    }
    Ok(Image { pixels, width, height: side })
}
