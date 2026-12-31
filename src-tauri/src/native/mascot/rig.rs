//! Rangka maskot: pinggul, dada, leher, ekor, dua kaki, dan lengan. Sama dengan `src/mascot/scene/rig.ts`.

use std::f32::consts::{PI, TAU};

use super::model::{Model, Place, combined, mul, turned};
use super::nature::{self, Move, Nature, Typing};
use super::{Emotion, Frame, Kind};

type Point = [f32; 3];

/// Ukuran rangka satu maskot, untuk sisi kanannya.
struct Build {
    /// Panggul saat duduk.
    hip: Point,
    /// Setengah jarak kedua kaki saat berdiri.
    stance: f32,
    /// Panjang paha, dan betis yang sama panjang.
    leg: f32,
    /// Tengah telapak saat duduk, dan hadapnya ke samping.
    foot: Point,
    splay: f32,
    /// Kenaikan badan saat berdiri.
    lift: f32,
    shoulder: Point,
    /// Panjang lengan atas dan lengan bawah.
    arm: f32,
}

const BOSS: Build = Build {
    hip: [0.3, 0.2, 0.14],
    stance: 0.2,
    leg: 0.26,
    foot: [0.3, 0.11, 0.42],
    splay: 0.32,
    lift: 0.4,
    shoulder: [0.33, 0.68, 0.12],
    arm: 0.25,
};
const CUTE: Build = Build {
    hip: [0.2, 0.2, 0.12],
    stance: 0.15,
    leg: 0.215,
    foot: [0.15, 0.09, 0.35],
    splay: -0.2,
    lift: 0.3,
    shoulder: [0.32, 0.6, 0.08],
    arm: 0.22,
};
/// Si keren duduk bersila lebih lebar.
const COOL: Build = Build { stance: 0.23, foot: [0.27, 0.09, 0.27], splay: 0.75, ..CUTE };
const MEME: Build = Build {
    hip: [0.24, 0.2, 0.14],
    stance: 0.19,
    leg: 0.22,
    foot: [0.27, 0.09, 0.38],
    splay: 0.5,
    lift: 0.31,
    shoulder: [0.38, 0.66, 0.08],
    arm: 0.22,
};
const RABBIT: Build = Build {
    hip: [0.22, 0.18, 0.08],
    stance: 0.17,
    leg: 0.205,
    foot: [0.2, 0.08, 0.3],
    splay: 0.2,
    lift: 0.3,
    shoulder: [0.31, 0.54, 0.08],
    arm: 0.21,
};

/// Bagian langkah saat telapaknya menapak.
const PLANTED: f32 = 0.6;
/// Kemiringan badannya saat berbaring, dan tangan yang menyangga pipinya.
const RECLINE: f32 = 1.22;
const PROP: Point = [0.95, 0.75, 0.75];
/// Lengan yang tergantung santai saat berjalan.
const LOOSE: Point = [0.65, -1.6, 0.0];
/// Pengecilan saat berdiri, supaya telinganya tetap di dalam jendela.
const STANDING: f32 = 0.95;
/// Hadap badan saat berjalan. Kepalanya diputar balik supaya wajahnya tetap terlihat.
pub const PROFILE: f32 = 1.25;
pub const HEAD_BACK: f32 = 0.5;

const WAVE_EVERY: f32 = 23.0;
const WAVE_FROM: f32 = 14.0;
const WAVE_LENGTH: f32 = 2.6;
const FLICK: f32 = 0.5;

/// Titik gantung saat diangkat, setinggi tengkuk.
const NAPE: f32 = 1.15;

/// Tekukan lutut saat mendarat: cepat turun, lalu pelan bangkit.
pub fn crouch(land: f32) -> f32 {
    (PI * land.powf(2.2)).sin()
}

/// Badan berayun dari tengkuknya, bukan dari kakinya.
pub fn dangle(place: &mut Place, facing: f32, swing: f32) {
    place.turn = turned(0.0, facing, swing);
    place.at[0] = swing.sin() * NAPE;
    place.at[1] += (1.0 - swing.cos()) * NAPE;
}

/// Merebahkan seluruh badan ke samping. `side` negatif berarti kepalanya di kiri.
pub fn recline(place: &mut Place, side: f32) {
    place.turn = combined(turned(0.0, 0.0, -side * RECLINE), place.turn);
    place.at[0] -= side * 0.86;
    place.at[1] += side.abs() * 0.33;
}

/// Letak tangan pada saat ini dari sebuah gerakan.
fn shaken(hand: Point, shake: Point, angle: f32) -> Point {
    along(hand, shake, angle.sin())
}

/// Kedua tangan bergantian mengetuk papan ketik.
fn tapping(Typing { pace, high }: &Typing, side: f32, time: f32) -> Point {
    let tap = (time * pace + side * 1.9).sin().max(0.0);
    [-0.3 + (time * 3.1 + side).sin() * 0.1, -1.25 + tap * high, 1.2]
}

fn build(kind: Kind) -> &'static Build {
    match kind {
        Kind::Meme => &MEME,
        Kind::Rabbit => &RABBIT,
        Kind::Cool => &COOL,
        Kind::Cute => &CUTE,
        Kind::Boss | Kind::Sticker => &BOSS,
    }
}

/// Laju jalan dalam satuan adegan, supaya telapak yang menapak tidak bergeser di lantai.
/// Stiker tidak berkaki, jadi tidak punya laju sendiri.
pub fn walk_speed(kind: Kind) -> Option<f32> {
    let nature = nature::of(kind);
    let stride = 2.0 * build(kind).leg * nature.reach;
    (kind != Kind::Sticker).then(|| stride / PLANTED * nature.cadence * STANDING * PROFILE.sin())
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn blend(from: Point, to: Point, share: f32) -> Point {
    std::array::from_fn(|axis| mix(from[axis], to[axis], share))
}

fn ease(share: f32) -> f32 {
    share * share * (3.0 - 2.0 * share)
}

/// Letak telapak dalam satu langkah: maju-mundur, terangkat, dan jungkitannya.
fn gait(phase: f32) -> (f32, f32, f32) {
    if phase < PLANTED {
        let landing = (1.0 - phase / 0.1).max(0.0) * -0.3;
        let leaving = ((phase - PLANTED + 0.15) / 0.15).max(0.0) * 0.5;
        return (0.5 - phase / PLANTED, 0.0, landing + leaving);
    }
    let swing = (phase - PLANTED) / (1.0 - PLANTED);
    (ease(swing) - 0.5, (swing * PI).sin(), mix(0.5, -0.3, swing))
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along(from: Point, way: Point, far: f32) -> Point {
    std::array::from_fn(|axis| from[axis] + way[axis] * far)
}

fn unit(way: Point) -> Point {
    let length = dot(way, way).sqrt().max(1e-6);
    way.map(|part| part / length)
}

fn between(from: Point, to: Point) -> Point {
    std::array::from_fn(|axis| to[axis] - from[axis])
}

/// Sendi tengah dan ujung dari dua tulang sepanjang `bone`, ditekuk ke arah `pole`.
fn bend(from: Point, to: Point, bone: f32, pole: Point) -> (Point, Point) {
    let way = between(from, to);
    let far = dot(way, way).sqrt().clamp(1e-4, 2.0 * bone - 1e-3);
    let way = unit(way);
    let side = unit(along(pole, way, -dot(pole, way)));
    let middle = along(along(from, way, far / 2.0), side, (bone * bone - far * far / 4.0).max(0.0).sqrt());
    (middle, along(from, way, far))
}

/// Tulang menggantung dari pangkalnya, lalu diputar sampai ujungnya menunjuk `to`.
fn aim(place: &mut Place, from: Point, to: Point) {
    let [x, y, z] = unit(between(from, to));
    let w = 1.0 - y;
    let length = (z * z + x * x + w * w).sqrt();
    place.at = from;
    // Lurus ke atas tidak punya sumbu putar yang pasti, jadi dipilih sumbu mendatar.
    place.turn =
        if length < 1e-4 { [1.0, 0.0, 0.0, 0.0] } else { [-z / length, 0.0, x / length, w / length] };
}

/// Seberapa penuh lambaiannya, 0 sampai 1.
fn waving(time: f32) -> f32 {
    let at = (time.rem_euclid(WAVE_EVERY) - WAVE_FROM) / WAVE_LENGTH;
    if (0.0..1.0).contains(&at) { ((at * PI).sin() * 2.2).min(1.0) } else { 0.0 }
}

/// Letak tangan untuk setiap perasaan, dihitung dari bahu dalam panjang satu ruas lengan, dan seberapa penuh
/// isyaratnya. Sisi 1 adalah tangan yang bebas pada semua maskot.
fn gesture(nature: &Nature, emotion: Emotion, side: f32, time: f32) -> Option<(Point, f32)> {
    let wave = |pace: f32, most: f32| (time * pace + side).sin() * most;
    let is_free = side > 0.0;
    let moved = |one: &Move| shaken(one.hand, one.shake, time * one.pace + side);
    let hand = match emotion {
        Emotion::Happy if is_free || nature.cheer.both => moved(&nature.cheer),
        Emotion::Love => [-0.75, -0.35 + (time * 5.0).sin() * 0.1, 1.45],
        Emotion::Surprised => [0.1, 0.45, 1.9],
        Emotion::Worried => [-0.65, -0.35 + wave(6.0, 0.08), 1.4],
        Emotion::Panic => [1.55, 0.8 + wave(18.0, 0.18), 0.5],
        Emotion::Angry => [0.75, -1.15, 0.45],
        Emotion::Sad => [0.1, -1.6, 0.8],
        Emotion::Dizzy => [1.75, wave(4.0, 0.5) - 0.2, 0.4],
        Emotion::Curious | Emotion::Bored if is_free => [-0.5, 0.1 + (time * 1.6).sin() * 0.06, 1.8],
        // Kebiasaannya sendiri: melambai, membetulkan kacamata, atau membasuh muka.
        Emotion::Calm if is_free || nature.idle.both => return Some((moved(&nature.idle), waving(time))),
        _ => return None,
    };
    Some((hand, 1.0))
}

/// Setiap telinga menjentik menurut jamnya sendiri, dua kali berturut-turut.
fn flick(side: f32, time: f32) -> f32 {
    let at = (time + side).rem_euclid(if side > 0.0 { 5.3 } else { 7.1 });
    if at < FLICK { (at / FLICK * TAU).sin().powi(2) } else { 0.0 }
}

/// Gerak telinga di luar rebahannya: condong ke depan, menoleh, dan merebah.
fn ear_motion(emotion: Emotion, side: f32, time: f32, look: (f32, f32)) -> Point {
    let drop = flick(side, time) * 0.3;
    let (lean, aside) = (look.1 * 0.16, look.0 * 0.4);
    match emotion {
        Emotion::Sleep => [0.0, 0.0, drop * 0.4],
        Emotion::Happy | Emotion::Love => [lean, aside, drop + (time * 8.0 + side).sin() * 0.1],
        // Satu telinga tegak ke depan, seperti sedang menyimak.
        Emotion::Curious => {
            [lean + if side > 0.0 { 0.28 } else { -0.05 }, aside, drop + (time * 2.2).sin() * 0.04]
        }
        Emotion::Surprised => [lean + 0.16, aside, drop],
        Emotion::Worried | Emotion::Panic => [lean - 0.12, aside, drop + (time * 24.0 + side).sin() * 0.05],
        Emotion::Angry => [lean - 0.38, aside, drop + (time * 12.0).sin() * 0.03],
        Emotion::Sad => [lean - 0.1, aside * 0.3, drop + (time * 1.1 + side).sin() * 0.05],
        Emotion::Dizzy => [(time * 4.0 + side).sin() * 0.2, aside, (time * 4.0 + side).cos() * 0.16],
        Emotion::Calm | Emotion::Bored => [lean, aside, drop],
    }
}

struct Leg {
    side: f32,
    thigh: usize,
    shin: usize,
    foot: usize,
}

struct Arm {
    side: f32,
    upper: usize,
    lower: usize,
}

pub struct Rig {
    build: &'static Build,
    nature: &'static Nature,
    group: usize,
    trunk: usize,
    pelvis: usize,
    chest: usize,
    neck: usize,
    wag: usize,
    body: usize,
    laptop: usize,
    held: Option<usize>,
    /// Sisi dan letak setiap telinga.
    ears: Vec<(f32, usize)>,
    legs: Vec<Leg>,
    arms: Vec<Arm>,
}

impl Rig {
    /// Kosong untuk stiker, yang tidak bertulang.
    pub fn new(kind: Kind, model: &Model) -> Option<Self> {
        if kind == Kind::Sticker {
            return None;
        }
        let find = |name: &str| model.find(name);
        let sided = |name: &str, side: i32| find(&format!("{name}{side}"));
        let legs = [-1, 1].into_iter().filter_map(|side| {
            let (thigh, shin, foot) = (sided("thigh", side)?, sided("shin", side)?, sided("foot", side)?);
            Some(Leg { side: side as f32, thigh, shin, foot })
        });
        let arms = [-1, 1].into_iter().filter_map(|side| {
            Some(Arm { side: side as f32, upper: sided("upper", side)?, lower: sided("lower", side)? })
        });
        Some(Self {
            build: build(kind),
            nature: nature::of(kind),
            group: find("group")?,
            trunk: find("trunk")?,
            pelvis: find("pelvis")?,
            chest: find("chest")?,
            neck: find("neck")?,
            wag: find("wag")?,
            body: find("body")?,
            laptop: find("laptop")?,
            held: find("held"),
            ears: [-1, 1].into_iter().filter_map(|side| Some((side as f32, sided("ear", side)?))).collect(),
            legs: legs.collect(),
            arms: arms.collect(),
        })
    }

    /// Menempatkan semua tulang. `sip` dan `raise` menggerakkan tangan yang memegang barang.
    pub fn pose(&self, places: &mut [Place], frame: &Frame, facing: f32, (sip, raise): (f32, f32)) {
        let Frame { time, look, emotion, walk, stand, step, poke, air, land, swing, laze, .. } = *frame;
        let laze = ease(laze);
        // Berbaring ke arah tangan yang bebas, supaya yang memegang gelas tetap di atas.
        let under = if self.nature.hold.is_some() { 1.0 } else { -1.0 };
        let (build, nature) = (self.build, self.nature);
        let up = ease(stand);
        let squat = crouch(land) * up * nature.squat;
        // Barangnya ditaruh dulu di paruh pertama, baru kedua tangannya mengetik.
        let phase = frame.work * (1.0 - up);
        let (put, work) = match nature.hold {
            Some(_) => (ease((phase * 2.0).min(1.0)), ease((phase * 2.0 - 1.0).max(0.0))),
            None => (0.0, ease(phase)),
        };
        let pace = walk.abs() * up;
        let rising = 4.0 * up * (1.0 - up);
        let turn = TAU * step;
        let asleep = if emotion == Emotion::Sleep { 1.0 } else { 0.0 };
        // Berat badan berpindah ke kaki yang menapak, dan paling tinggi saat kakinya lurus.
        let sway = -(turn - 0.3).sin() * 0.03 * pace * nature.sway;
        let leap = if nature.hops { gait(step.fract()).1 * 0.17 * pace } else { 0.0 };
        let bob = -(2.0 * turn - 0.6).cos() * 0.016 * pace * nature.bounce + leap;
        let lift = build.lift * up - 0.03 * pace + bob - squat * 0.15;
        let twist = if nature.hops { 0.0 } else { turn.sin() * pace };
        let lounge = nature.lounge * (1.0 - up) * (1.0 - work);
        let idle = (time * 0.9).sin() * (1.0 - pace) * (1.0 - asleep * 0.7);
        places[self.trunk].at = [sway, lift, 0.0];
        places[self.trunk].turn =
            turned(rising * 0.14 + nature.lean * pace, twist * 0.13, sway * 1.4 + nature.tilt * up);
        // Dada berputar melawan pinggul, dan sedikit menoleh mengikuti kursor.
        let glance = look.0 * (1.0 - asleep) * (1.0 - pace);
        places[self.chest].turn = turned(
            rising * 0.16 + pace * 0.08 + asleep * 0.07 + squat * 0.2 + work * 0.1
                - (2.0 * turn).cos() * 0.025 * pace,
            -twist * 0.3 + glance * 0.14,
            -sway * 2.6 + idle * 0.028,
        );
        // Leher menahan kepala tetap tenang, lalu mengangguk pelan di setiap langkah.
        places[self.neck].turn = turned(
            -rising * 0.18 - nature.lean * pace * 0.7 - lounge * 0.8 - squat * 0.12
                + (2.0 * turn - 0.8).cos() * 0.05 * pace
                + look.1 * 0.08 * (1.0 - asleep),
            twist * 0.15 + glance * 0.12,
            sway * 1.6 - idle * 0.05 - nature.tilt * up,
        );
        places[self.wag].turn = turned(0.0, twist * 0.22, -sway * 3.0 - swing * 0.8);
        for (side, ear) in &self.ears {
            let [lean, aside, drop] = ear_motion(emotion, *side, time, look);
            // Telinga menyusul sesaat setelah kepalanya naik turun.
            let lean = lean - (2.0 * turn - 1.2).cos() * 0.2 * pace;
            let drop = drop + (2.0 * turn - 1.6).cos() * 0.07 * pace;
            let turned_to = combined(turned(lean, aside, 0.0), places[*ear].turn);
            places[*ear].turn = combined(turned_to, turned(0.0, 0.0, -side * drop));
        }
        let slim = mix(1.0, 0.9, up);
        places[self.body].scale[0] *= slim;
        places[self.body].scale[2] *= slim;
        places[self.pelvis].scale = [slim, 1.0, slim];
        places[self.group].at[1] = (poke * PI).sin() * 0.22;
        places[self.group].scale = [mix(1.0, STANDING, up); 3];
        dangle(&mut places[self.group], facing, swing);
        recline(&mut places[self.group], under * laze);
        // Kepalanya ditegakkan lagi, dan disangga tangan yang di bawah.
        places[self.neck].turn = combined(turned(0.0, 0.0, under * laze * 0.62), places[self.neck].turn);
        let [_, y, z] = build.shoulder;
        places[self.laptop].at = [0.04, y - 1.3 * build.arm - 0.12, z + 1.25 * build.arm + 0.06];
        places[self.laptop].turn = turned(0.0, -0.5, 0.0);
        places[self.laptop].scale = [work; 3];

        let restless = if matches!(emotion, Emotion::Happy | Emotion::Bored) { 1.0 - up } else { 0.0 };
        for Leg { side, thigh, shin, foot } in &self.legs {
            let (ahead, raised, pitch) =
                gait((step + if *side > 0.0 && !nature.hops { 0.5 } else { 0.0 }).fract());
            let hip = [
                side * mix(build.hip[0], build.stance, up) + sway,
                build.hip[1] + lift,
                mix(build.hip[2], 0.0, up) - side * twist * 0.02,
            ];
            // Di udara kakinya mengayuh pelan, dan sedikit tertinggal dari ayunan badannya.
            let kick = (time * 7.0 + side * 1.6).sin() * nature.air.kick;
            let seated = [side * build.foot[0], build.foot[1], build.foot[2]];
            let planted = [
                side * build.stance - swing * 0.22 * air,
                build.foot[1]
                    + raised * 0.56 * build.leg * pace
                    + leap
                    + (0.05 + kick * 0.03 + nature.air.tuck * 0.16) * air,
                0.03 + ahead * 2.0 * build.leg * nature.reach * pace
                    + (kick * 0.13 + nature.air.tuck * 0.08) * air,
            ];
            let mut target = blend(seated, planted, up);
            target[1] += rising * 0.03;
            if *side != under {
                // Kaki yang di atas ditekuk, dan sesekali bergoyang.
                let idle = (time * 1.3).sin() * 0.04;
                target = blend(target, [side * (build.stance + 0.16), build.leg * 1.05 + idle, 0.3], laze);
            }
            let pole = blend([side * 0.9, 0.7, 0.2], [side * 0.12, 0.0, 1.0], up);
            let (knee, end) = bend(hip, target, build.leg, pole);
            aim(&mut places[*thigh], hip, knee);
            aim(&mut places[*shin], knee, end);
            // Saat duduk, ujung kakinya bergoyang kalau senang atau bosan.
            let tap = (time * 5.0 + side).sin().max(0.0) * -0.35 * restless;
            places[*foot].at = end;
            places[*foot].turn = turned(pitch * pace + tap, side * mix(build.splay, 0.1, up), 0.0);
        }
        for Arm { side, upper, lower } in &self.arms {
            let sweep = -(turn + if *side > 0.0 { PI } else { 0.0 }).cos() * pace * nature.swing;
            // Tangan yang bersedekap atau berkacak pinggang dilepas saat berjalan.
            let loose = pace * (nature.swing * 1.6).min(1.0);
            let hand = blend(nature.sit, blend(nature.stand, LOOSE, loose), up);
            let mut hand = along(build.shoulder, hand, build.arm);
            hand[1] += sweep.abs() * 0.05 + (time * 1.7).sin() * 0.008;
            hand[2] += sweep * build.arm * 1.5;
            let reach = |hand, wanted, share| blend(hand, along(build.shoulder, wanted, build.arm), share);
            let hold = nature.hold.as_ref().filter(|_| *side < 0.0);
            if let Some(hold) = hold {
                hand = along(build.shoulder, hold.hand, build.arm);
                hand[1] += raise * 0.55 + (time * 1.7).sin() * 0.008;
                hand[2] += sweep * 0.05;
                hand = reach(hand, hold.sip, sip);
                // Menaruh dan mengambilnya sambil memegang tangkainya.
                hand = blend(hand, [-hold.floor[0], hold.floor[1], hold.floor[2]], put);
            } else if let Some((wanted, share)) = gesture(nature, emotion, *side, time) {
                hand = reach(hand, wanted, share * (1.0 - pace * 0.75));
            }
            let air_hand = if *side > 0.0 { nature.air.hand } else { nature.air.other };
            let flail = shaken(air_hand, nature.air.shake, time * nature.air.pace + side * 1.4);
            if hold.is_none() {
                hand = reach(hand, flail, (air * 0.85).max((squat * 0.5).min(0.6)));
            }
            hand = reach(hand, tapping(&nature.typing, *side, time), work);
            if *side == under {
                hand = reach(hand, PROP, laze);
            } else if hold.is_none() {
                // Menggaruk perut sebentar, lalu diam lagi.
                let itch = (time * 9.0).sin() * 0.16 * (time * 0.45).sin().max(0.0);
                hand = reach(hand, [-0.75, -0.95 + itch, 1.45], laze);
            }
            let flip = |[x, y, z]: Point| [side * x, y, z];
            let shoulder = flip(build.shoulder);
            let (elbow, end) = bend(shoulder, flip(hand), build.arm, [*side, -0.3, -0.8]);
            aim(&mut places[*upper], shoulder, elbow);
            aim(&mut places[*lower], elbow, end);
            if let (Some(hold), Some(held)) = (hold, self.held) {
                let (trunk, chest) = (places[self.trunk], places[self.chest]);
                let from = between(chest.at, along(end, hold.grip, 1.0));
                let m = mul(&trunk.matrix(), &chest.matrix());
                let there = std::array::from_fn(|axis| {
                    m[axis] * from[0] + m[4 + axis] * from[1] + m[8 + axis] * from[2] + m[12 + axis]
                });
                places[held].at = blend(there, hold.floor, put * put);
                // Selalu tegak, dan baru miring saat diminum.
                places[held].turn = turned(-0.25 * sip, 0.0, -0.35 * sip + under * laze * RECLINE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn far(a: Point, b: Point) -> f32 {
        let way = between(a, b);
        dot(way, way).sqrt()
    }

    #[test]
    fn joints_keep_their_length_and_reach_the_target() {
        let from = [0.2, 0.6, 0.0];
        for to in [[0.2, 0.1, 0.2], [0.3, 0.55, 0.3], [0.2, 0.3, -0.2]] {
            let (middle, end) = bend(from, to, 0.28, [0.1, 0.0, 1.0]);
            assert!((far(from, middle) - 0.28).abs() < 1e-3 && (far(middle, end) - 0.28).abs() < 1e-3);
            assert!(far(end, to) < 1e-3);
        }
        // Yang terlalu jauh tetap searah, tanpa memanjangkan tulangnya.
        let (middle, end) = bend(from, [0.2, -3.0, 0.0], 0.28, [0.0, 0.0, 1.0]);
        assert!((far(from, middle) - 0.28).abs() < 1e-3 && far(from, end) < 0.56);
        let mut place = Place { at: [0.0; 3], turn: [0.0; 4], scale: [1.0; 3] };
        aim(&mut place, from, [0.5, 0.2, 0.3]);
        let m = place.matrix();
        let tip = unit([-m[4], -m[5], -m[6]]);
        assert!(far(tip, unit(between(from, [0.5, 0.2, 0.3]))) < 1e-3);
    }

    #[test]
    fn ears_follow_the_cursor_and_flick_on_their_own() {
        let calm = |side, time, x| ear_motion(Emotion::Calm, side, time, (x, 0.0));
        assert!(calm(1.0, 3.0, 1.0)[1] > 0.3 && calm(1.0, 3.0, -1.0)[1] < -0.3);
        let is_flicking = |side: f32, at: usize| flick(side, at as f32 / 60.0) > 0.5;
        assert!((0..1200).any(|at| is_flicking(1.0, at) && !is_flicking(-1.0, at)));
        assert!((0..1200).any(|at| is_flicking(-1.0, at) && !is_flicking(1.0, at)));
        assert!(ear_motion(Emotion::Angry, 1.0, 3.0, (0.0, 0.0))[0] < -0.3);
    }

    #[test]
    fn a_planted_foot_never_slides() {
        // Laju telapak yang menapak harus sama dengan laju badannya di layar.
        let nature = nature::of(Kind::Boss);
        let slide = |phase: f32| (gait(phase).0 - gait(phase + 0.01).0) / 0.01 * nature.cadence;
        for phase in [0.0, 0.2, 0.45, 0.58] {
            let speed = slide(phase) * 2.0 * BOSS.leg * nature.reach * STANDING * PROFILE.sin();
            assert!((speed - walk_speed(Kind::Boss).unwrap()).abs() < 0.01, "{phase}: {speed}");
        }
        // Langkahnya menyambung tanpa lompatan.
        for (a, b) in [(PLANTED - 1e-4, PLANTED), (1.0 - 1e-4, 0.0)] {
            let ((x, y, turn), (next_x, next_y, next_turn)) = (gait(a), gait(b));
            assert!(
                (x - next_x).abs() < 0.01 && (y - next_y).abs() < 0.01 && (turn - next_turn).abs() < 0.01
            );
        }
    }
}
