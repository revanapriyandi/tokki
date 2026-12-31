//! Gerak tubuh setiap maskot, sama dengan `update` di `src/mascot/scene`. Pergantian perasaan dibaurkan supaya
//! telinga dan ekornya tidak pernah melompat.

use super::model::{Model, Place, combined, turned, wine_level, wine_surface};
use super::rig::{HEAD_BACK, Rig, crouch, dangle, recline};
use super::{Emotion, Frame, Kind};

/// Lama pembauran antara dua perasaan.
const BLEND: f32 = 0.35;
const HOPS_PER_SECOND: f32 = 2.6;
const SIP_EVERY: f32 = 11.0;
const SIP_LENGTH: f32 = 2.6;

pub struct Motion {
    kind: Kind,
    rig: Option<Rig>,
    group: Option<usize>,
    body: Option<usize>,
    head: Option<usize>,
    ears: [Option<usize>; 2],
    fills: [Option<usize>; 2],
    chime: Option<usize>,
    scarf: [Option<usize>; 2],
    spectacles: Option<usize>,
    surface: Option<usize>,
    tail: Vec<usize>,
    rest: Vec<Place>,
    emotion: Option<Emotion>,
    since: f32,
    before: Vec<Place>,
    shown: Vec<Place>,
    last: f32,
    /// Ayunan syal. Dijumlahkan sedikit demi sedikit karena lajunya berubah saat berjalan.
    pub flutter: f32,
}

/// Bukaan mata, 0 sampai 1.
pub fn blink(time: f32) -> f32 {
    let phase = (time + (time * 0.37).sin() * 0.8).rem_euclid(4.2);
    if phase < 0.16 { (phase - 0.08).abs() / 0.08 } else { 1.0 }
}

/// Laju kedipan setiap bentuk. Yang malas lebih jarang berkedip.
pub fn blink_pace(kind: Kind) -> f32 {
    match kind {
        Kind::Boss => 0.75,
        Kind::Meme => 0.7,
        _ => 1.0,
    }
}

/// Kemiringan kepala: penasaran memiringkan, panik dan marah gemetar, pusing oleng.
fn tilt(emotion: Emotion, time: f32) -> f32 {
    match emotion {
        Emotion::Curious => 0.24 + (time * 1.2).sin() * 0.04,
        Emotion::Happy | Emotion::Love => (time * 5.0).sin() * 0.1,
        Emotion::Angry => (time * 30.0).sin() * 0.03,
        Emotion::Dizzy => (time * 4.0).sin() * 0.22,
        Emotion::Bored => 0.13,
        Emotion::Panic => (time * 38.0).sin() * 0.022,
        _ => (time * 0.7).sin() * 0.035,
    }
}

fn ear_droop(kind: Kind, emotion: Emotion) -> f32 {
    use Emotion::*;
    match kind {
        Kind::Boss => match emotion {
            Worried => 0.22,
            Panic => 0.4,
            Angry => 0.5,
            Sad => 0.45,
            Sleep => 0.14,
            Surprised => -0.1,
            Curious => -0.08,
            _ => 0.0,
        },
        // Telinganya memang sudah menyamping. Perasaan hanya menggesernya.
        Kind::Meme => match emotion {
            Happy => 0.6,
            Curious => 0.5,
            Surprised => 0.42,
            Worried => 1.05,
            Panic => 1.2,
            Angry => 1.35,
            Sad => 1.3,
            _ => 0.82,
        },
        Kind::Rabbit => match emotion {
            Worried => 0.35,
            Panic => 0.5,
            Angry | Bored => 0.45,
            Sad => 0.95,
            Sleep => 0.8,
            _ => 0.0,
        },
        _ => match emotion {
            Calm => 0.0,
            Happy => -0.06,
            Love => 0.12,
            Curious => -0.14,
            Surprised => -0.16,
            Worried => 0.34,
            Panic => 0.52,
            Angry => 0.62,
            Sad => 0.6,
            Dizzy | Sleep => 0.2,
            Bored => 0.28,
        },
    }
}

fn tail_pace(kind: Kind, emotion: Emotion) -> f32 {
    use Emotion::*;
    match kind {
        Kind::Boss => match emotion {
            Angry => 7.0,
            Panic => 6.0,
            Sleep => 0.4,
            _ => 1.2,
        },
        Kind::Meme => {
            if emotion == Angry {
                7.0
            } else {
                1.4
            }
        }
        _ => match emotion {
            Calm => 1.5,
            Happy => 4.5,
            Love => 2.6,
            Curious => 2.2,
            Surprised => 6.0,
            Worried | Dizzy => 3.0,
            Panic | Angry => 7.0,
            Sad | Bored => 0.9,
            Sleep => 0.5,
        },
    }
}

/// Tinggi gelas: positif diangkat bersulang, negatif diturunkan.
fn toast(emotion: Emotion) -> f32 {
    match emotion {
        Emotion::Happy => 0.5,
        Emotion::Love => 0.4,
        Emotion::Sleep => -0.35,
        Emotion::Sad => -0.3,
        _ => 0.0,
    }
}

impl Motion {
    pub fn new(kind: Kind, model: &Model) -> Self {
        let find = |name: &str| model.find(name);
        let rest: Vec<Place> = model.nodes.iter().map(|node| node.rest).collect();
        Self {
            kind,
            rig: Rig::new(kind, model),
            group: find("group"),
            body: find("body"),
            head: find("head"),
            ears: [find("ear-1"), find("ear1")],
            fills: [find("fill-1"), find("fill1")],
            chime: find("chime"),
            scarf: [find("scarf0"), find("scarf1")],
            spectacles: find("spectacles"),
            surface: find("surface"),
            tail: (0..).map_while(|index| find(&format!("tail{index}"))).collect(),
            shown: rest.clone(),
            before: rest.clone(),
            rest,
            emotion: None,
            since: f32::NEG_INFINITY,
            last: 0.0,
            flutter: 0.0,
        }
    }

    /// Aksesori sudah ada di modelnya dengan ukuran nol. Yang dipakai saja yang ditampilkan.
    pub fn wear(&mut self, model: &Model, names: &[&str]) {
        for (place, node) in self.rest.iter_mut().zip(&model.nodes) {
            if let Some(one) = node.name.strip_prefix("wear-") {
                place.scale = [if names.contains(&one) { 1.0 } else { 0.0 }; 3];
            }
        }
        self.shown.clone_from(&self.rest);
        self.before.clone_from(&self.rest);
    }

    /// Jam geraknya diulang. Letak sekarang dibaurkan ke letak yang baru supaya tidak terlihat.
    pub fn rebase(&mut self, time: f32) {
        self.before.clone_from(&self.shown);
        (self.since, self.last) = (time, time);
    }

    /// Letak setiap benda pada bingkai ini. `facing` adalah arah hadap seluruh tubuhnya.
    pub fn pose(&mut self, frame: &Frame, facing: f32) -> &[Place] {
        let passed = (frame.time - self.last).clamp(0.0, 0.1);
        self.last = frame.time;
        self.flutter += passed * (3.0 + (frame.walk.abs() + frame.poke) * 4.0);
        if self.emotion != Some(frame.emotion) {
            // Perasaan pertama langsung tampil, karena belum ada gerak sebelumnya.
            if self.emotion.is_some() {
                self.before.clone_from(&self.shown);
                self.since = frame.time;
            }
            self.emotion = Some(frame.emotion);
        }
        let mut places = self.rest.clone();
        self.body(&mut places, frame);
        self.limbs(&mut places, frame);
        self.whole(&mut places, frame, facing);
        let share = (frame.time - self.since) / BLEND;
        if share < 1.0 {
            let share = share.max(0.0);
            let share = share * share * (3.0 - 2.0 * share);
            for (place, before) in places.iter_mut().zip(&self.before) {
                *place = between(before, place, share);
            }
        }
        self.shown = places;
        &self.shown
    }

    /// Napas dan kepala.
    fn body(&self, places: &mut [Place], frame: &Frame) {
        let Frame { time, look, emotion, poke, .. } = *frame;
        let asleep = emotion == Emotion::Sleep;
        let sleepy = if asleep { 1.0 } else { 0.0 };
        let sip = self.sip(frame);
        let nod = |least: f32, most: f32| if asleep { least } else { look.1 * most };
        let (stretch, lift, turn) = match self.kind {
            Kind::Sticker => return,
            Kind::Boss => {
                let breath = (time * if asleep { 1.1 } else { 1.7 }).sin() * 0.012;
                let turn = [
                    if asleep { 0.26 } else { -0.05 + look.1 * 0.16 } - sip * 0.1,
                    if asleep { 0.0 } else { look.0 * 0.4 } - sip * 0.28,
                    tilt(emotion, time) * 0.7,
                ];
                ([1.0 + breath, 1.0 - breath * 0.6], breath * 0.4 - sleepy * 0.05, turn)
            }
            Kind::Meme => {
                let breath = (time * if asleep { 1.2 } else { 1.9 }).sin() * 0.014;
                let side = if asleep { 0.0 } else { look.0 * 0.4 };
                let turn = [nod(0.22, 0.18), side, tilt(emotion, time) * 0.8];
                ([1.0 + breath, 1.0 - breath * 0.6], breath * 0.4 - sleepy * 0.05, turn)
            }
            _ => {
                let breath = (time * if asleep { 1.3 } else { 2.4 }).sin() * 0.016;
                let rabbit = self.kind == Kind::Rabbit;
                let shiver = if rabbit { 0.0 } else { poke * (time * 22.0).sin() * 0.06 };
                let side = if asleep { 0.0 } else { look.0 * 0.42 };
                let turn = [nod(if rabbit { 0.18 } else { 0.2 }, 0.22), side, tilt(emotion, time) + shiver];
                let sink = if rabbit { 0.04 } else { 0.05 };
                ([1.0 + breath * 0.6, 1.0 - breath], -breath * 0.5 - sleepy * sink, turn)
            }
        };
        if let Some(body) = self.body {
            places[body].scale = [stretch[0], stretch[1], stretch[0]];
        }
        if let Some(head) = self.head {
            places[head].at[1] += lift;
            // Wajahnya tetap terlihat walau badannya menyamping saat berjalan.
            places[head].turn = turned(turn[0], turn[1] - frame.walk * HEAD_BACK, turn[2]);
        }
    }

    /// Bos sesekali menyesap minumannya.
    fn sip(&self, frame: &Frame) -> f32 {
        let cycle = frame.time.rem_euclid(SIP_EVERY);
        let calm = matches!(frame.emotion, Emotion::Calm | Emotion::Bored);
        // Gelasnya tidak disentuh selama bekerja.
        if self.kind != Kind::Boss || !calm || cycle >= SIP_LENGTH || frame.work > 0.0 {
            return 0.0;
        }
        (cycle / SIP_LENGTH * std::f32::consts::PI).sin().max(0.0).powf(0.7)
    }

    /// Telinga, ekor, lengan, dan perlengkapannya.
    fn limbs(&self, places: &mut [Place], frame: &Frame) {
        let Frame { time, emotion, walk, poke, levels, .. } = *frame;
        let droop = ear_droop(self.kind, emotion);
        for (index, (ear, side)) in self.ears.iter().zip([-1.0, 1.0]).enumerate() {
            let Some(ear) = *ear else { continue };
            let twitch = |pace: f32| ((time * pace + side).sin() - 0.97).max(0.0) * 7.0;
            let lean = match self.kind {
                Kind::Boss => 0.2 + droop + twitch(0.8),
                Kind::Meme => droop + twitch(0.8),
                Kind::Rabbit => 0.14 + droop + (time * 1.3 + index as f32).sin() * 0.03 + poke * 0.2,
                _ => 0.3 + droop + twitch(0.9),
            };
            places[ear].turn = combined(places[ear].turn, turned(0.0, 0.0, -side * lean));
        }
        for (fill, level) in self.fills.iter().zip(levels) {
            let Some(fill) = *fill else { continue };
            let length = 0.5 * level.max(0.02);
            places[fill].scale = [1.0, length / 1.16, 0.25];
            places[fill].at[1] = length / 2.0;
        }
        let count = self.tail.len().saturating_sub(1).max(1) as f32;
        let (pace, asleep) = (tail_pace(self.kind, emotion), emotion == Emotion::Sleep);
        for (index, joint) in self.tail.iter().enumerate() {
            let along = index as f32 / count;
            let wave = |lag: f32, reach: f32| (time * pace - along * lag).sin() * along * reach;
            places[*joint].at = match self.kind {
                Kind::Boss => [
                    0.36 + (along * 2.3).sin() * 0.42 + wave(2.0, 0.16),
                    0.1 + along.powf(1.8) * 0.62,
                    -0.3 + along * 0.1,
                ],
                Kind::Meme => [
                    0.36 + (along * 2.0).sin() * 0.36 + wave(1.6, 0.13),
                    0.14 + along.powf(1.7) * 0.5,
                    -0.24 + along * 0.1,
                ],
                _ => [
                    0.34 + (along * 2.0).sin() * 0.42 + wave(1.6, 0.13),
                    0.17 + if asleep { 0.02 } else { along.powf(1.7) * 0.5 },
                    -0.2 + along * 0.12,
                ],
            };
        }
        if let Some(chime) = self.chime {
            let swing = (poke * 0.4).max(walk.abs() * 0.35);
            places[chime].turn = turned(0.0, 0.0, (time * 9.0).sin() * swing);
        }
        for (index, end) in self.scarf.iter().enumerate() {
            let Some(end) = *end else { continue };
            let wind = walk.abs() + poke;
            places[end].turn = turned(0.0, 0.0, -1.05 - index as f32 * 0.32 - wind * 0.25);
        }
        self.boss(places, frame);
    }

    fn boss(&self, places: &mut [Place], frame: &Frame) {
        let Frame { emotion, levels, .. } = *frame;
        // Kacamata melorot saat kaget.
        if let Some(spectacles) = self.spectacles
            && matches!(emotion, Emotion::Surprised | Emotion::Panic)
        {
            places[spectacles].at[1] -= 0.09;
        }
        if let Some(surface) = self.surface {
            let level = wine_level(1.0 - levels[0].max(levels[1]));
            let (height, radius) = wine_surface(level);
            places[surface].at[1] = height;
            places[surface].scale = if level > 0 { [radius; 3] } else { [0.0; 3] };
        }
    }

    /// Yang bertulang digerakkan rangkanya. Stiker melompat saat berjalan, lengkap dengan memipih ketika mendarat.
    fn whole(&self, places: &mut [Place], frame: &Frame, facing: f32) {
        if let Some(rig) = &self.rig {
            let poke = if self.kind == Kind::Boss { frame.poke * 0.5 } else { frame.poke };
            let trembles = matches!(frame.emotion, Emotion::Panic | Emotion::Angry);
            let shake = if trembles { (frame.time * 34.0).sin() * 0.05 } else { 0.0 };
            let lift = toast(frame.emotion) + frame.poke * 0.3 + shake;
            rig.pose(places, &Frame { poke, ..*frame }, facing, (self.sip(frame), lift));
            return;
        }
        let Some(group) = self.group else { return };
        let Frame { time, walk, poke, land, swing, laze, .. } = *frame;
        let stride = walk.abs();
        let air = ((time * HOPS_PER_SECOND).fract() * std::f32::consts::PI).sin();
        let squash = (0.24 - air).max(0.0) * 0.36 * stride + crouch(land) * 0.2;
        let jump = (poke * std::f32::consts::PI).sin() * 0.22;
        places[group].at[1] = air * 0.2 * stride + jump;
        places[group].scale = [1.0 + squash, 1.0 - squash, 1.0 + squash];
        dangle(&mut places[group], facing, swing);
        recline(&mut places[group], -laze);
    }
}

/// Putaran stiker: menoleh ke kursor, bergoyang pelan, dan berputar penuh saat diklik.
pub fn sticker_turn(frame: &Frame) -> [f32; 4] {
    let Frame { time, look, emotion, poke, .. } = *frame;
    let pace = match emotion {
        Emotion::Panic => 9.0,
        Emotion::Sleep => 0.8,
        _ => 1.6,
    };
    let spin = look.0 * 0.6 + poke * std::f32::consts::TAU;
    turned(look.1 * 0.22, spin, (time * pace).sin() * 0.04 + tilt(emotion, time))
}

fn between(from: &Place, to: &Place, share: f32) -> Place {
    let mix = |a: f32, b: f32| a + (b - a) * share;
    // Arah yang berlawanan mewakili putaran yang sama, jadi dipilih jalan yang terpendek.
    let same = from.turn.iter().zip(to.turn).map(|(a, b)| a * b).sum::<f32>() >= 0.0;
    let turn: [f32; 4] =
        std::array::from_fn(|at| mix(if same { from.turn[at] } else { -from.turn[at] }, to.turn[at]));
    let length = turn.iter().map(|part| part * part).sum::<f32>().sqrt().max(1e-6);
    Place {
        at: std::array::from_fn(|at| mix(from.at[at], to.at[at])),
        turn: turn.map(|part| part / length),
        scale: std::array::from_fn(|at| mix(from.scale[at], to.scale[at])),
    }
}
