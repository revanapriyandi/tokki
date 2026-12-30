//! Menggambar maskot tanpa jendela. `TOKKI_PICTURES=<folder>` menyimpan hasilnya sebagai BGRA mentah.

use super::face::Face;
use super::gpu::{Gpu, Image};
use super::model::load;
use super::motion::Motion;
use super::signs::{self, Signs};
use super::{Emotion, Frame, Kind, Mood};

const SIZE: (usize, usize) = (240, 276);
const EMOTIONS: [Emotion; 12] = [
    Emotion::Calm,
    Emotion::Happy,
    Emotion::Love,
    Emotion::Curious,
    Emotion::Surprised,
    Emotion::Worried,
    Emotion::Panic,
    Emotion::Angry,
    Emotion::Sad,
    Emotion::Dizzy,
    Emotion::Bored,
    Emotion::Sleep,
];
const KINDS: [(&str, Kind); 5] = [
    ("boss", Kind::Boss),
    ("cool", Kind::Cool),
    ("cute", Kind::Cute),
    ("meme", Kind::Meme),
    ("rabbit", Kind::Rabbit),
];

fn frame(emotion: Emotion, mood: Mood) -> Frame {
    Frame { time: 3.0, look: (0.0, 0.0), mood, emotion, walk: 0.0, levels: [0.3, 0.8], poke: 0.0 }
}

struct Studio {
    kind: Kind,
    model: super::model::Model,
    face: Face,
    gpu: Gpu,
}

impl Studio {
    fn new(kind: Kind, coat: &str, sticker: Option<&Image>) -> Self {
        let model = load(kind, coat).unwrap();
        let gpu = Gpu::new(&model, SIZE, 256, &signs::draw(48).unwrap(), sticker).unwrap();
        Self { kind, face: Face::new(kind, coat, 256), model, gpu }
    }

    fn shoot(&mut self, frame: &Frame, facing: f32, sprites: &[signs::Sprite]) -> Vec<u32> {
        let mut motion = Motion::new(self.kind, &self.model);
        self.face.update(frame.emotion, frame.mood, frame.look, 1.0, frame.time);
        self.gpu.set_face(&self.face.pen.pixels);
        let places = motion.pose(frame, facing).to_vec();
        let mut out = vec![0; SIZE.0 * SIZE.1];
        self.gpu.draw(&self.model, &places, frame, 0.0, sprites, &mut out).unwrap();
        out
    }
}

fn keep(name: &str, pixels: &[u32]) {
    if let Some(folder) = std::env::var_os("TOKKI_PICTURES") {
        let bytes: Vec<u8> = pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
        std::fs::write(std::path::Path::new(&folder).join(format!("{name}.bgra")), bytes).unwrap();
    }
}

fn covered(pixels: &[u32]) -> f32 {
    pixels.iter().filter(|pixel| **pixel >> 24 > 200).count() as f32 / pixels.len() as f32
}

#[test]
fn every_mascot_shows_every_feeling() {
    for (name, kind) in KINDS {
        let mut studio = Studio::new(kind, "black", None);
        let mut seen = std::collections::HashSet::new();
        for emotion in EMOTIONS {
            let mood = match emotion {
                Emotion::Worried | Emotion::Angry => Mood::Warn,
                Emotion::Panic | Emotion::Sad => Mood::Critical,
                _ => Mood::Calm,
            };
            let mut signs = Signs::default();
            signs.update(emotion, 2.2);
            let sprites = signs.update(emotion, 3.0);
            let picture = studio.shoot(&frame(emotion, mood), 0.0, &sprites);
            assert!(covered(&picture) > 0.12, "{name} {emotion:?} hampir kosong");
            assert!(seen.insert(picture.clone()), "{name} {emotion:?} sama dengan perasaan lain");
            keep(&format!("{name}-{emotion:?}"), &picture);
        }
    }
}

#[test]
fn coats_walking_and_gaze_change_the_picture() {
    let calm = frame(Emotion::Calm, Mood::Calm);
    for (name, kind) in KINDS {
        for coat in ["white", "gray", "orange"] {
            keep(&format!("{name}-{coat}"), &Studio::new(kind, coat, None).shoot(&calm, 0.0, &[]));
        }
        let mut studio = Studio::new(kind, "black", None);
        let still = studio.shoot(&calm, 0.0, &[]);
        let walking = studio.shoot(&Frame { walk: 1.0, ..calm }, 0.95, &[]);
        let looking = studio.shoot(&Frame { look: (0.9, -0.4), ..calm }, 0.0, &[]);
        assert!(still != walking && still != looking);
        keep(&format!("{name}-jalan"), &walking);
        keep(&format!("{name}-toleh"), &looking);
    }
}

#[test]
fn a_users_picture_becomes_a_thick_sticker() {
    // Lingkaran merah di atas latar tembus pandang.
    let side = 128;
    let pixels = (0..side * side)
        .flat_map(|at| {
            let middle = |value: usize| value as f32 - 63.5;
            let inside = middle(at % side).hypot(middle(at / side)) < 60.0;
            if inside { [220, 40, 40, 255] } else { [0; 4] }
        })
        .collect();
    let image = Image { pixels, width: side, height: side };
    let mut studio = Studio::new(Kind::Sticker, "black", Some(&image));
    let picture = studio.shoot(&Frame { look: (0.7, 0.0), ..frame(Emotion::Calm, Mood::Calm) }, 0.0, &[]);
    keep("stiker", &picture);
    let is_red = |pixel: &u32| (pixel >> 16 & 255) > 150 && (pixel >> 8 & 255) < 90 && pixel >> 24 > 250;
    assert!(picture.iter().filter(|pixel| is_red(pixel)).count() > 8000);
}

#[test]
fn moving_between_feelings_never_jumps() {
    for (_, kind) in KINDS {
        let model = load(kind, "black").unwrap();
        let mut motion = Motion::new(kind, &model);
        let mut before: Option<Vec<[f32; 3]>> = None;
        for step in 0..600 {
            let time = step as f32 / 60.0;
            let emotion = EMOTIONS[step / 50];
            // Panik dan marah memang gemetar cepat, jadi yang diukur hanya letak ruas ekor dan kepala.
            let places = motion.pose(&Frame { time, ..frame(emotion, Mood::Calm) }, 0.0);
            let now: Vec<[f32; 3]> = places.iter().map(|place| place.at).collect();
            if let Some(before) = &before {
                let far =
                    now.iter().zip(before).flat_map(|(a, b)| (0..3).map(move |at| (a[at] - b[at]).abs()));
                let most = far.fold(0.0, f32::max);
                assert!(most < 0.05, "{kind:?} melompat {most} saat {emotion:?}");
            }
            before = Some(now);
        }
    }
}

#[test]
fn the_bubble_lists_two_accounts() {
    use crate::accounts::Origin;
    use crate::accounts::view::AccountView;
    use crate::db::{accounts::Limit, settings::Settings};
    let account = |tool: &'static str, used: f64| AccountView {
        id: tool.into(),
        tool,
        email: String::new(),
        plan: None,
        source: "",
        origin: Origin::Detected,
        allowed: Some(true),
        active: true,
        auto_check: true,
        checkable: true,
        switchable: false,
        status: "ok".into(),
        checked_at: None,
        next_at: None,
        expires_at: None,
        limits: vec![Limit {
            window: "seven_day".into(),
            minutes: 10_080,
            used,
            resets_at: None,
            observed_at: 0,
            origin: "api".into(),
        }],
        history: Default::default(),
    };
    for theme in ["dark", "light"] {
        let settings = Settings { theme: theme.into(), language: "id".into(), ..Default::default() };
        let accounts = vec![account("claude", 42.0), account("codex", 91.0), account("copilot", 1.0)];
        let data = super::window::Data::sample(settings.clone(), accounts);
        let (pixels, size, nodes) = super::bubble::picture(&data, 1.5);
        let labels: Vec<_> = nodes.iter().map(|node| node.label.as_str()).collect();
        assert!(labels.iter().any(|label| label.starts_with("Codex")), "{labels:?}");
        assert!(!labels.iter().any(|label| label.starts_with("GitHub")), "{labels:?}");
        assert!(labels.contains(&"Buka Tokki") && labels.contains(&"Sembunyikan"));
        keep(&format!("gelembung-{theme}-{}x{}", size.0, size.1), &pixels);
        let empty = super::window::Data::sample(settings, Vec::new());
        let (pixels, size, _) = super::bubble::picture(&empty, 1.5);
        keep(&format!("gelembung-kosong-{theme}-{}x{}", size.0, size.1), &pixels);
    }
}
