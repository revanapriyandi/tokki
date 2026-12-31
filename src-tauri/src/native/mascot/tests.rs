//! Menggambar maskot tanpa jendela. `TOKKI_PICTURES=<folder>` menyimpan hasilnya sebagai BGRA mentah.

use super::face::Face;
use super::gpu::{Gpu, Image};
use super::model::load;
use super::motion::Motion;
use super::signs::{self, Signs};
use super::{Emotion, Frame, Kind, Mood};

const SIZE: (usize, usize) = (240, 304);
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
    Frame {
        time: 3.0,
        look: (0.0, 0.0),
        mood,
        emotion,
        walk: 0.0,
        stand: 0.0,
        step: 0.0,
        levels: [0.3, 0.8],
        poke: 0.0,
        air: 0.0,
        land: 0.0,
        swing: 0.0,
        work: 0.0,
        laze: 0.0,
        grow: 1.0,
    }
}

struct Studio {
    size: (usize, usize),
    kind: Kind,
    model: super::model::Model,
    face: Face,
    gpu: Gpu,
}

impl Studio {
    fn new(kind: Kind, coat: &str, sticker: Option<&Image>) -> Self {
        Self::sized(kind, coat, sticker, SIZE)
    }

    fn sized(kind: Kind, coat: &str, sticker: Option<&Image>, size: (usize, usize)) -> Self {
        let model = load(kind, coat).unwrap();
        let gpu = Gpu::new(&model, size, 512, &signs::draw(48).unwrap(), sticker).unwrap();
        Self { size, kind, face: Face::new(kind, coat, 512), model, gpu }
    }

    fn shoot(&mut self, frame: &Frame, facing: f32, sprites: &[signs::Sprite]) -> Vec<u32> {
        let mut motion = Motion::new(self.kind, &self.model);
        self.face.update(frame.emotion, frame.mood, frame.look, 1.0, frame.time);
        self.gpu.set_face(&self.face.pen.pixels);
        let places = motion.pose(frame, facing).to_vec();
        let mut out = vec![0; self.size.0 * self.size.1];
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
        let standing = studio.shoot(&Frame { stand: 1.0, ..calm }, 0.0, &[]);
        let stride = |step| Frame { walk: 1.0, stand: 1.0, step, ..calm };
        let walking = studio.shoot(&stride(0.0), 1.25, &[]);
        let passing = studio.shoot(&stride(0.25), 1.25, &[]);
        assert!(standing != still && walking != passing);
        keep(&format!("{name}-berdiri"), &standing);
        keep(&format!("{name}-lewat"), &passing);
        // Telinganya tidak terpotong tepi atas jendela saat berdiri tegak.
        assert!(standing[..SIZE.0 * 2].iter().all(|pixel| *pixel == 0), "{name} terpotong");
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

/// Berdiri, berjalan beberapa langkah, lalu duduk lagi, tanpa satu tulang pun yang melompat.
#[test]
fn standing_up_and_walking_never_jumps() {
    for (_, kind) in KINDS {
        let model = load(kind, "black").unwrap();
        let mut motion = Motion::new(kind, &model);
        let mut before: Option<Vec<[f32; 3]>> = None;
        for index in 0..600 {
            let time = index as f32 / 60.0;
            let stand = (time / 0.55).min((9.0 - time) / 0.55).clamp(0.0, 1.0);
            let walk = ((time - 0.6) * 4.0).min((8.0 - time) * 4.0).clamp(0.0, 1.0);
            let frame =
                Frame { time, stand, walk, step: (time * 1.15).fract(), ..frame(Emotion::Calm, Mood::Calm) };
            let places = motion.pose(&frame, walk * 1.25).to_vec();
            let now: Vec<_> =
                model.world(&places).iter().map(|place| [place[12], place[13], place[14]]).collect();
            if let Some(before) = &before {
                let far =
                    now.iter().zip(before).flat_map(|(a, b)| (0..3).map(move |at| (a[at] - b[at]).abs()));
                let most = far.fold(0.0, f32::max);
                assert!(most < 0.09, "{kind:?} melompat {most} pada detik {time}");
            }
            before = Some(now);
        }
    }
}

/// Film duduk, berjalan, melambai, dan duduk lagi, 30 gambar per detik:
/// `TOKKI_PICTURES=<folder> cargo test films_a_walk -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn films_a_walk() {
    for (name, kind) in KINDS {
        let mut studio = Studio::new(kind, "black", None);
        let mut motion = Motion::new(kind, &studio.model);
        let mut step = 0.0;
        for index in 0..210 {
            // Lambaian yang tenang dimulai pada detik ke-14.
            let clock = index as f32 / 30.0;
            let time = 9.6 + clock;
            let ramp = |from: f32, to: f32, pace: f32| {
                ((clock - from) * pace).min((to - clock) * pace).clamp(0.0, 1.0)
            };
            let (stand, walk) = (ramp(0.3, 6.6, 1.8), ramp(0.9, 3.6, 4.0));
            step = (step + walk * 1.15 / 30.0_f32).fract();
            let frame = Frame { time, stand, walk, step, ..frame(Emotion::Calm, Mood::Calm) };
            studio.face.update(frame.emotion, frame.mood, frame.look, 1.0, time);
            studio.gpu.set_face(&studio.face.pen.pixels);
            let places = motion.pose(&frame, walk * 1.25).to_vec();
            let mut out = vec![0; SIZE.0 * SIZE.1];
            studio.gpu.draw(&studio.model, &places, &frame, motion.flutter, &[], &mut out).unwrap();
            keep(&format!("film-{name}-{index:03}"), &out);
        }
    }
}

/// Setiap maskot punya watak sendiri, jadi tidak ada dua yang duduk, berdiri, atau berjalan dengan cara sama.
#[test]
fn no_two_mascots_carry_themselves_alike() {
    let poses = KINDS.map(|(_, kind)| {
        let one = super::nature::of(kind);
        (one.sit, one.stand, one.idle.hand, one.cadence)
    });
    for (at, one) in poses.iter().enumerate() {
        for other in &poses[..at] {
            assert!(one.0 != other.0 && one.1 != other.1 && one.2 != other.2 && one.3 != other.3);
        }
    }
}

/// Pose di luar duduk dan berjalan: mengetik, diangkat, jatuh, dan mendarat.
#[test]
fn working_falling_and_landing_look_different_and_never_jump() {
    let calm = frame(Emotion::Calm, Mood::Calm);
    for (name, kind) in KINDS {
        let mut studio = Studio::new(kind, "black", None);
        let up = Frame { stand: 1.0, ..calm };
        let poses = [
            ("duduk", calm),
            ("berdiri", up),
            ("kebiasaan", Frame { time: 15.4, ..up }),
            ("senang", Frame { emotion: Emotion::Happy, ..up }),
            ("ketik", Frame { work: 1.0, look: (0.0, 0.55), ..calm }),
            ("minum", Frame { time: 12.3, ..calm }),
            ("menaruh", Frame { work: 0.4, look: (0.0, 0.3), ..calm }),
            ("gantung", Frame { air: 1.0, swing: 0.25, emotion: Emotion::Surprised, ..up }),
            ("jatuh", Frame { air: 1.0, time: 3.3, ..up }),
            ("mendarat", Frame { land: 0.72, ..up }),
        ];
        let mut seen = std::collections::HashSet::new();
        for (pose, frame) in poses {
            let picture = studio.shoot(&frame, 0.0, &[]);
            keep(&format!("{name}-{pose}"), &picture);
            assert!(seen.insert(picture), "{name} {pose} sama dengan pose lain");
        }
        let stride = |step| Frame { walk: 1.0, step, ..up };
        keep(&format!("{name}-langkah1"), &studio.shoot(&stride(0.12), 1.25, &[]));
        keep(&format!("{name}-langkah2"), &studio.shoot(&stride(0.8), 1.25, &[]));
        // Diangkat, dilepas, mendarat, lalu duduk mengetik.
        let mut motion = Motion::new(kind, &studio.model);
        let mut before: Option<Vec<[f32; 3]>> = None;
        for index in 0..480 {
            let time = index as f32 / 60.0;
            let ramp = |from: f32, to: f32, pace: f32| {
                ((time - from) / pace).min((to - time) / pace).clamp(0.0, 1.0)
            };
            let frame = Frame {
                time,
                stand: ramp(0.0, 5.0, 0.55),
                air: ramp(0.0, 3.0, 0.18),
                land: if time < 2.8 { 0.0 } else { (1.0 - (time - 2.8) / 0.45).max(0.0) },
                swing: (time * 3.0).sin() * 0.3 * ramp(0.0, 3.0, 0.5),
                work: ramp(4.0, 7.9, 0.5),
                ..calm
            };
            let places = motion.pose(&frame, 0.0).to_vec();
            let now: Vec<_> =
                studio.model.world(&places).iter().map(|place| [place[12], place[13], place[14]]).collect();
            if let Some(before) = &before {
                let far =
                    now.iter().zip(before).flat_map(|(a, b)| (0..3).map(move |at| (a[at] - b[at]).abs()));
                let most = far.fold(0.0, f32::max);
                assert!(most < 0.12, "{kind:?} melompat {most} pada detik {time}");
            }
            before = Some(now);
        }
    }
}

/// Rekaman tiap maskot dengan latar tembus pandang, 30 gambar per detik, bahan untuk proyek di `video`:
/// `cargo test --lib films_for_the_video -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn films_for_the_video() {
    const EACH: (usize, usize) = (480, 608);
    let ramp = |clock: f32, from: f32, to: f32, pace: f32| {
        ((clock - from) / pace).min((to - clock) / pace).clamp(0.0, 1.0)
    };
    let act = |kind: Kind, clock: f32| {
        let base = Frame { time: 4.0 + clock, levels: [0.3, 0.55], ..frame(Emotion::Calm, Mood::Calm) };
        // Jatuh dari atas, mendarat, lalu menunjukkan wataknya.
        let landed = clock - 0.45;
        let land = if landed < 0.0 { 0.0 } else { (1.0 - landed / 0.45).max(0.0) };
        let air = if landed < 0.0 { 1.0 } else { (1.0 - landed / 0.18).max(0.0) };
        let drop = Frame { stand: 1.0, air, land, ..base };
        match kind {
            Kind::Boss => {
                let sit = ((clock - 0.9) / 0.55).clamp(0.0, 1.0);
                Frame {
                    stand: 1.0 - sit,
                    work: ((clock - 1.4) / 0.7).clamp(0.0, 1.0),
                    look: (0.0, 0.3 * sit),
                    ..drop
                }
            }
            Kind::Cool => Frame { look: ((clock * 1.4).sin() * 0.5, 0.0), ..drop },
            Kind::Cute if clock > 0.8 => Frame { emotion: Emotion::Happy, mood: Mood::Calm, ..drop },
            Kind::Meme => {
                let sit = ((clock - 1.2) / 0.55).clamp(0.0, 1.0);
                Frame { stand: 1.0 - sit, look: (0.0, 0.1), ..drop }
            }
            Kind::Rabbit => {
                let walk = ramp(clock, 0.9, 2.5, 0.2);
                Frame { walk, step: ((clock - 0.9).max(0.0) * 1.6).fract(), ..drop }
            }
            _ => drop,
        }
    };
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../video/public/mascot");
    let save = |name: &str, kind: Kind, coat: &str, count: usize, act: &dyn Fn(f32) -> Frame| {
        let folder = folder.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        let mut studio = Studio::sized(kind, coat, None, EACH);
        let mut motion = Motion::new(kind, &studio.model);
        let mut signs = Signs::default();
        for index in 0..count {
            let frame = act(index as f32 / 30.0);
            let open = super::motion::blink(frame.time);
            studio.face.update(frame.emotion, frame.mood, frame.look, open, frame.time);
            studio.gpu.set_face(&studio.face.pen.pixels);
            let places = motion.pose(&frame, frame.walk * 0.8).to_vec();
            let sprites = signs.update(frame.emotion, frame.time);
            let mut out = vec![0; EACH.0 * EACH.1];
            studio.gpu.draw(&studio.model, &places, &frame, motion.flutter, &sprites, &mut out).unwrap();
            // PNG menyimpan warna yang belum dikalikan dengan kepekatannya.
            let bytes = out.iter().flat_map(|pixel| {
                let alpha = pixel >> 24;
                let own = |shift: u32| ((pixel >> shift & 255) * 255 / alpha.max(1)).min(255) as u8;
                [own(0), own(8), own(16), alpha as u8]
            });
            let png = crate::native::app::mascot_image::png(bytes.collect(), EACH.0, EACH.1).unwrap();
            std::fs::write(folder.join(format!("{index:03}.png")), png).unwrap();
        }
    };
    for (name, kind) in KINDS {
        let coat = match kind {
            Kind::Cute => "gray",
            Kind::Rabbit => "white",
            _ => "black",
        };
        save(name, kind, coat, 96, &|clock| act(kind, clock));
    }
}

/// BMP 24 bit, satu-satunya bentuk yang dibaca NSIS. Barisnya dari bawah ke atas.
fn bitmap(pixels: &[u32], (wide, high): (usize, usize)) -> Vec<u8> {
    let row = (wide * 3).next_multiple_of(4);
    let size = (row * high) as u32;
    let mut out = b"BM".to_vec();
    for value in [54 + size, 0, 54, 40, wide as u32, high as u32, 1 | 24 << 16, 0, size, 0, 0, 0, 0] {
        out.extend(value.to_le_bytes());
    }
    for line in pixels.chunks(wide).rev() {
        out.extend(line.iter().flat_map(|pixel| pixel.to_le_bytes()[..3].to_vec()));
        out.resize(out.len() + row - wide * 3, 0);
    }
    out
}

/// Gambar di halaman installer Windows, dua kali ukuran aslinya supaya tetap tajam di layar rapat:
/// `cargo test --lib draws_the_installer -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn draws_the_installer() {
    use crate::native::app::header::logo;
    use crate::native::canvas::{Align, Canvas, Ink, Rect};
    use crate::native::theme::{DARK, LIGHT, TITLE};
    use crate::native::ui::{Input, Ui};
    use crate::native::words::Words;
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/installer");
    let paint = |theme, size: (usize, usize), ground: u32, draw: &dyn Fn(&mut Ui)| {
        let canvas = Canvas::new(size.0 as i32, size.1 as i32, 2.0).unwrap().with_app_font();
        let mut ui = Ui::new(canvas, theme, Words::new("en"));
        ui.still = true;
        ui.frame(Input::default(), 0.0, |ui| {
            let whole = Rect::new(0.0, 0.0, size.0 as f32 / 2.0, size.1 as f32 / 2.0);
            ui.canvas.fill(whole.grown(2.0), 0.0, Ink(ground, 1.0));
            draw(ui);
        });
        ui.canvas.pixels().to_vec()
    };

    let side = (328, 628);
    let mut picture = paint(&DARK, side, 0x111111, &|ui| {
        logo(ui, Rect::new(16.0, 22.0, 30.0, 30.0));
        ui.text("Tokki", Rect::new(54.0, 18.0, 100.0, 38.0), TITLE, 0xf2f2f2, Align::Left);
    });
    // Kiko, karena tokki berarti kelinci.
    let stage = (328, 420);
    let calm = Frame { levels: [0.3, 0.55], ..frame(Emotion::Happy, Mood::Calm) };
    let kiko =
        Studio::sized(Kind::Rabbit, "white", None, stage).shoot(&Frame { stand: 1.0, ..calm }, 0.0, &[]);
    let start = (side.1 - stage.1 - 8) * side.0;
    for (under, over) in picture[start..].iter_mut().zip(kiko) {
        let clear = 255 - (over >> 24);
        let part =
            |shift: u32| ((over >> shift & 255) + (*under >> shift & 255) * clear / 255).min(255) << shift;
        *under = part(0) | part(8) | part(16);
    }
    std::fs::write(format!("{folder}/sidebar.bmp"), bitmap(&picture, side)).unwrap();

    // Tampil sejak installernya dibuka sampai panggungnya siap.
    let splash = (360, 360);
    let picture = paint(&DARK, splash, 0x111113, &|ui| {
        logo(ui, Rect::new(49.0, 26.0, 82.0, 82.0));
        ui.text("Tokki", Rect::new(0.0, 118.0, 180.0, 38.0), TITLE, 0xf2f2f2, Align::Center);
    });
    std::fs::write(format!("{folder}/splash.bmp"), bitmap(&picture, splash)).unwrap();

    let head = (300, 114);
    let picture = paint(&LIGHT, head, 0xffffff, &|ui| {
        logo(ui, Rect::new(14.0, 12.0, 33.0, 33.0));
        ui.text("Tokki", Rect::new(56.0, 9.0, 90.0, 38.0), TITLE, 0x171717, Align::Left);
    });
    std::fs::write(format!("{folder}/header.bmp"), bitmap(&picture, head)).unwrap();
}

/// Gambar kelima maskot untuk README dan halaman unduh, masing-masing dengan wataknya:
/// `cargo test --lib draws_the_site -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn draws_the_site_mascots() {
    const EACH: (usize, usize) = (400, 480);
    const PAPER: [f32; 3] = [244.0, 241.0, 236.0];
    let calm = Frame { levels: [0.3, 0.55], ..frame(Emotion::Calm, Mood::Calm) };
    let typing = Frame { work: 1.0, look: (0.0, 0.55), ..calm };
    let happy = Frame { stand: 1.0, emotion: Emotion::Happy, ..calm };
    let hop = Frame { stand: 1.0, walk: 1.0, step: 0.8, ..calm };
    let shots = [
        (Kind::Boss, "black", typing, 0.0),
        (Kind::Cool, "black", Frame { stand: 1.0, look: (0.3, 0.0), ..calm }, 0.0),
        (Kind::Cute, "gray", happy, 0.0),
        (Kind::Meme, "black", calm, 0.0),
        (Kind::Rabbit, "white", hop, 0.7),
    ];
    let wide = EACH.0 * shots.len();
    let mut out = vec![255u8; wide * EACH.1 * 4];
    for (index, (kind, coat, frame, facing)) in shots.into_iter().enumerate() {
        let mut signs = Signs::default();
        signs.update(frame.emotion, 2.2);
        let sprites = signs.update(frame.emotion, 3.0);
        let picture = Studio::sized(kind, coat, None, EACH).shoot(&frame, facing, &sprites);
        for (at, pixel) in picture.into_iter().enumerate() {
            let to = ((at / EACH.0) * wide + index * EACH.0 + at % EACH.0) * 4;
            // Warnanya sudah dikalikan dengan kepekatannya.
            let clear = 1.0 - (pixel >> 24) as f32 / 255.0;
            for part in 0..3 {
                let own = (pixel >> (8 * part) & 255) as f32;
                out[to + part] = (own + PAPER[2 - part] * clear).min(255.0) as u8;
            }
        }
    }
    let png = super::super::app::mascot_image::png(out, wide, EACH.1).unwrap();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../site/mascots.png"), png).unwrap();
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
        let settings = Settings {
            theme: theme.into(),
            language: "id".into(),
            mascot_ai: "off".into(),
            ..Default::default()
        };
        let accounts = vec![account("claude", 42.0), account("codex", 91.0), account("copilot", 1.0)];
        let data = super::window::Data::sample(settings.clone(), accounts);
        let (pixels, size, nodes) = super::bubble::picture(&data, 1.5, None);
        let labels: Vec<_> = nodes.iter().map(|node| node.label.as_str()).collect();
        assert!(labels.iter().any(|label| label.starts_with("Codex")), "{labels:?}");
        assert!(!labels.iter().any(|label| label.starts_with("GitHub")), "{labels:?}");
        assert!(labels.contains(&"Buka Tokki") && labels.contains(&"Sembunyikan"));
        keep(&format!("gelembung-{theme}-{}x{}", size.0, size.1), &pixels);
        for (query, expected) in [("", 5), ("lapor", 2), ("tidak ada", 1)] {
            let (pixels, size, nodes) = super::bubble::picture(&data, 1.5, Some(query));
            let rows = nodes.iter().filter(|node| node.role == accesskit::Role::Button).count();
            assert_eq!(rows - 1, expected, "{query}");
            keep(&format!("perintah-{theme}-{expected}-{}x{}", size.0, size.1), &pixels);
        }
        let theme_now = super::window::theme_of(&settings);
        for (at, text) in
            ["Ngapain sih lo?", "Buset, dari tadi nggak berdiri. Pantat lo aman?"].iter().enumerate()
        {
            let (pixels, size) = super::speech::picture(text, theme_now, 1.5);
            assert!(size.0 > 100 && size.1 > 60);
            keep(&format!("ucapan-{theme}-{at}-{}x{}", size.0, size.1), &pixels);
        }
        let empty = super::window::Data::sample(settings, Vec::new());
        let (pixels, size, _) = super::bubble::picture(&empty, 1.5, None);
        keep(&format!("gelembung-kosong-{theme}-{}x{}", size.0, size.1), &pixels);
    }
}

/// Kelima maskot dengan setiap aksesorinya: `TOKKI_SHOTS=<folder> cargo test wears_every -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn wears_every_accessory() {
    let folder = std::path::PathBuf::from(std::env::var_os("TOKKI_SHOTS").unwrap());
    for (row, kind) in [Kind::Boss, Kind::Cool, Kind::Cute, Kind::Meme, Kind::Rabbit].into_iter().enumerate()
    {
        for (column, name) in
            ["ribbon", "party", "scholar", "crown", "nightcap", "farmer", "umbrella"].into_iter().enumerate()
        {
            let pixels = super::actor::portrait(kind, "white", name).unwrap();
            std::fs::write(folder.join(format!("pakai-{row}{column}.bgra")), pixels).unwrap();
        }
    }
}

/// Kartu pengingat di kedua tema: `TOKKI_SHOTS=<folder> cargo test reminder_cards -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn reminder_cards() {
    let folder = std::path::PathBuf::from(std::env::var_os("TOKKI_SHOTS").unwrap());
    let words = crate::native::words::Words::new("id");
    let news = [
        ("Waktu Magrib, pukul 18.13", "Udah waktunya salat. Yuk, kerjaan bisa nunggu."),
        ("Sudah 60 menit tanpa jeda", "Sudah lama sekali kamu duduk di situ. Istirahat, ini perintah."),
    ];
    for (theme, name) in [(&crate::native::theme::DARK, "gelap"), (&crate::native::theme::LIGHT, "terang")] {
        for (index, one) in news.into_iter().enumerate() {
            let (canvas, buttons) =
                super::speech::card(one, ["Oke", "10 menit lagi"], theme, words, 1.5).unwrap();
            assert_eq!(buttons.len(), 2);
            let (wide, high) = canvas.size();
            let bytes: Vec<u8> = canvas.pixels().iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
            std::fs::write(folder.join(format!("kartu-{name}-{index}-{wide}x{high}.bgra")), bytes).unwrap();
        }
    }
}

/// Kelima maskot yang sedang bermalasan: `TOKKI_SHOTS=<folder> cargo test lazes_about -- --ignored`
#[test]
#[ignore = "menulis gambar"]
fn lazes_about() {
    let folder = std::path::PathBuf::from(std::env::var_os("TOKKI_SHOTS").unwrap());
    const WIDE: (usize, usize) = (680, 620);
    for (row, kind) in [Kind::Boss, Kind::Cool, Kind::Cute, Kind::Meme, Kind::Rabbit].into_iter().enumerate()
    {
        let mut studio = Studio::sized(kind, "black", None, WIDE);
        let calm = frame(Emotion::Bored, Mood::Calm);
        let shots = [
            Frame { grow: 0.33, ..calm },
            Frame { grow: 0.7, laze: 0.5, stand: 0.5, ..calm },
            Frame { laze: 1.0, stand: 1.0, ..calm },
            Frame { laze: 1.0, stand: 1.0, time: 9.0, ..frame(Emotion::Sleep, Mood::Calm) },
        ];
        for (column, frame) in shots.into_iter().enumerate() {
            let mut signs = Signs::default();
            signs.update(frame.emotion, 2.2);
            let mut sprites = signs.update(frame.emotion, 3.0);
            super::laze::shift(&mut sprites, kind, frame.laze);
            let pixels = studio.shoot(&frame, 0.0, &sprites);
            let bytes: Vec<u8> = pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
            std::fs::write(folder.join(format!("malas-{row}{column}.bgra")), bytes).unwrap();
        }
    }
}
