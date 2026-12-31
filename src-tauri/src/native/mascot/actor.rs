//! Satu maskot yang digambar di luar jendelanya sendiri, misalnya di panggung layar penuh.

use super::face::Face;
use super::gpu::Gpu;
use super::model::{Model, load};
use super::motion::{Motion, blink, blink_pace};
use super::signs::{self, Signs};
use super::{Emotion, Frame, Kind, Mood};

pub struct Actor {
    pub kind: Kind,
    model: Model,
    motion: Motion,
    face: Face,
    gpu: Gpu,
    signs: Signs,
    pub pixels: Vec<u32>,
}

/// Perangkat grafisnya dibuat di satu thread lalu diserahkan seutuhnya, jadi tidak pernah dipakai bersamaan.
unsafe impl Send for Actor {}

impl Actor {
    pub fn new(kind: Kind, coat: &str, size: (usize, usize)) -> Result<Self, Box<dyn std::error::Error>> {
        let model = load(kind, coat).ok_or("model maskot tidak terbaca")?;
        let side = (size.1 * 3 / 5).clamp(128, 512);
        let mut gpu = Gpu::new(&model, size, side, &signs::draw((size.1 / 6).clamp(32, 128))?, None)?;
        gpu.is_late = true;
        Ok(Self {
            kind,
            motion: Motion::new(kind, &model),
            face: Face::new(kind, coat, side),
            model,
            gpu,
            signs: Signs::default(),
            pixels: vec![0; size.0 * size.1],
        })
    }

    pub fn wear(&mut self, name: &str) {
        self.motion.wear(&self.model, &[name]);
    }

    pub fn is_slow(&self) -> bool {
        self.gpu.is_slow
    }

    /// Menggambar ke `pixels`.
    pub fn draw(&mut self, frame: &Frame, facing: f32) -> windows::core::Result<()> {
        let open =
            if frame.emotion == Emotion::Sleep { 0.0 } else { blink(frame.time * blink_pace(self.kind)) };
        if self.face.update(frame.emotion, frame.mood, frame.look, open, frame.time) {
            self.gpu.set_face(&self.face.pen.pixels);
        }
        let places = self.motion.pose(frame, facing).to_vec();
        let sprites = self.signs.update(frame.emotion, frame.time);
        self.gpu.draw(&self.model, &places, frame, self.motion.flutter, &sprites, &mut self.pixels)
    }
}

/// Ukuran gambar di Pengaturan, dua kali tampilannya.
pub const PORTRAIT: (usize, usize) = (380, 436);

/// Satu gambar diam dengan aksesorinya, sebagai bita BGRA.
pub fn portrait(kind: Kind, coat: &str, worn: &str) -> Option<Vec<u8>> {
    let mut actor = Actor::new(kind, coat, PORTRAIT).ok()?;
    actor.gpu.is_late = false;
    actor.wear(worn);
    let frame = Frame {
        time: 1.0,
        look: (0.0, 0.0),
        mood: Mood::Calm,
        emotion: Emotion::Calm,
        walk: 0.0,
        stand: 0.0,
        step: 0.0,
        levels: [0.3, 0.55],
        poke: 0.0,
        air: 0.0,
        land: 0.0,
        swing: 0.0,
        work: 0.0,
        laze: 0.0,
        grow: 1.0,
    };
    actor.draw(&frame, 0.0).ok()?;
    Some(actor.pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect())
}
