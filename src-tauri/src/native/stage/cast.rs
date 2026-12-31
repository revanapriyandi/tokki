//! Kelima maskot di panggung: jatuh dari atas layar, mendarat, mengetik selama memasang, lalu bersorak.

use std::sync::mpsc::{Receiver, channel};

use super::super::mascot::actor::Actor;
use super::super::mascot::speech;
use super::super::mascot::{Emotion, Frame, Kind, Mood};
use super::super::theme::DARK;
use super::super::words::Words;
use super::gpu::{Sheet, Stage};
use crate::companion;

/// Urutan dan letaknya dari kiri ke kanan, dalam bagian dari lebar layar.
const PLACES: [(Kind, &str, f32); 5] = [
    (Kind::Boss, "black", 0.11),
    (Kind::Meme, "black", 0.29),
    (Kind::Rabbit, "white", 0.5),
    (Kind::Cute, "gray", 0.71),
    (Kind::Cool, "black", 0.89),
];
const FALL: f32 = 0.6;
const BETWEEN: f32 = 0.17;
const RISE: f32 = 0.55;
const LAND: f32 = 0.45;
/// Bagian bawah gambarnya yang hanya berisi bayangan.
const SOLE: f32 = 0.1;
const CHEER: f32 = 1.3;
/// Jeda antargambar satu maskot. Letaknya di layar tetap bergerak setiap bingkai.
const PACE: f32 = 1.0 / 26.0;
/// Bingkai yang lebih lama dari ini berarti komputernya sedang berat.
const HEAVY: f32 = 1.0 / 48.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Task {
    Rest,
    Type,
    Cheer,
    /// Memohon supaya tidak dicopot.
    Plead,
    /// Berpamitan lalu jatuh satu per satu ke luar layar.
    Leave,
}

/// Balon ucapan di atas satu maskot.
struct Speech {
    player: usize,
    sheet: Sheet,
    size: (f32, f32),
    from: f32,
    until: f32,
}

struct Player {
    actor: Actor,
    sheet: Sheet,
    /// Titik tengahnya di layar.
    x: f32,
    starts: f32,
    landed: Option<f32>,
    stand: f32,
    work: f32,
    look: (f32, f32),
    poked: f32,
    /// Kapan terakhir digambar ulang.
    drawn: f32,
    top: f32,
    left: Option<f32>,
}

pub struct Cast {
    waiting: Receiver<(usize, Actor)>,
    players: Vec<Player>,
    screen: (f32, f32),
    size: (usize, usize),
    scale: f32,
    words: Words,
    speech: Option<Speech>,
    next: f32,
    spoken: usize,
    /// Isi panelnya panjang, jadi balon ucapan harus tetap di sampingnya.
    pub is_narrow: bool,
}

impl Cast {
    /// Modelnya disiapkan di thread lain, supaya pembukaannya tidak tersendat.
    pub fn new(screen: (f32, f32), scale: f32, words: Words) -> Self {
        let high = (screen.1 * 0.33).min(430.0 * scale).round();
        let size = ((high * 0.79) as usize, high as usize);
        let (send, waiting) = channel();
        std::thread::spawn(move || {
            for (at, (kind, coat, _)) in PLACES.into_iter().enumerate() {
                match Actor::new(kind, coat, size) {
                    // Tanpa kartu grafis, satu maskot saja sudah cukup berat.
                    Ok(actor) if actor.is_slow() && at > 0 => return,
                    Ok(actor) => {
                        if send.send((at, actor)).is_err() {
                            return;
                        }
                    }
                    Err(error) => eprintln!("maskot tidak bisa tampil: {error}"),
                }
            }
        });
        Self {
            waiting,
            players: Vec::new(),
            screen,
            size,
            scale,
            words,
            speech: None,
            next: f32::INFINITY,
            spoken: 0,
            is_narrow: false,
        }
    }

    fn floor(&self) -> f32 {
        self.screen.1 - self.size.1 as f32 * (1.0 - SOLE * 0.35)
    }

    /// Mengembalikan titik-titik yang baru saja didarati.
    pub fn step(
        &mut self,
        stage: &Stage,
        time: f32,
        passed: f32,
        mouse: (f32, f32),
        task: Task,
        still: bool,
    ) -> Vec<(f32, f32)> {
        while let Ok((at, actor)) = self.waiting.try_recv() {
            let Ok(sheet) = stage.sheet(self.size) else { continue };
            let last = self.players.iter().map(|player| player.starts).fold(time, f32::max);
            let starts = if self.players.is_empty() { time } else { last + BETWEEN };
            self.players.push(Player {
                actor,
                sheet,
                x: PLACES[at].2 * self.screen.0,
                starts: if still { time - FALL } else { starts },
                landed: None,
                stand: 1.0,
                work: 0.0,
                look: (0.0, 0.0),
                poked: f32::NEG_INFINITY,
                drawn: f32::NEG_INFINITY,
                top: -(self.size.1 as f32),
                left: None,
            });
        }
        let (floor, high) = (self.floor(), self.size.1 as f32);
        let mut landings = Vec::new();
        // Paling banyak dua maskot per bingkai, yang paling lama menunggu lebih dulu, supaya kartu grafis
        // bawaan laptop tidak pernah tersendat. Saat komputernya berat, cukup satu.
        let mut waiting: Vec<usize> =
            (0..self.players.len()).filter(|index| time - self.players[*index].drawn >= PACE).collect();
        waiting.sort_by(|a, b| self.players[*a].drawn.total_cmp(&self.players[*b].drawn));
        waiting.truncate(if passed > HEAVY { 1 } else { 2 });
        for (index, player) in self.players.iter_mut().enumerate() {
            let fallen = ((time - player.starts) / FALL).clamp(0.0, 1.0);
            if fallen <= 0.0 {
                continue;
            }
            player.top = floor - (floor + high) * (1.0 - fallen * fallen);
            if fallen >= 1.0 && player.landed.is_none() {
                player.landed = Some(time);
                landings.push((player.x, floor + high * (1.0 - SOLE)));
                self.next = time + 0.9;
            }
            if task == Task::Leave && !still {
                let from = *player.left.get_or_insert(time + 0.5 + index as f32 * 0.22);
                let gone = (time - from).max(0.0);
                player.top += gone * gone * 2600.0 * self.scale;
            }
            let since = player.landed.map_or(-1.0, |landed| time - landed);
            // Si bos dan si jahil lebih suka duduk.
            let sits = task == Task::Type
                || task == Task::Rest && matches!(player.actor.kind, Kind::Boss | Kind::Meme) && since > 0.9;
            let toward = |from: f32, to: f32, seconds: f32| {
                from + (to - from).clamp(-passed / seconds, passed / seconds)
            };
            let is_down = since >= 0.0;
            player.stand = toward(player.stand, if sits && is_down { 0.0 } else { 1.0 }, RISE);
            player.work = toward(player.work, if task == Task::Type && is_down { 1.0 } else { 0.0 }, 0.7);
            let typing = player.work * (1.0 - player.stand);
            let (dx, dy) = (mouse.0 - player.x, mouse.1 - (player.top + high * 0.35));
            let part = |far: f32| (far / (self.screen.1 * 0.45)).clamp(-1.0, 1.0);
            let goal = (part(dx) * (1.0 - typing), part(dy) + (0.55 - part(dy)) * typing);
            let follow = 1.0 - (-passed * 6.0).exp();
            player.look.0 += (goal.0 - player.look.0) * follow;
            player.look.1 += (goal.1 - player.look.1) * follow;
            if !waiting.contains(&index) {
                continue;
            }
            player.drawn = time;
            let is_poked = time - player.poked < CHEER;
            let emotion = match task {
                _ if !is_down => Emotion::Surprised,
                Task::Cheer => Emotion::Happy,
                Task::Plead => Emotion::Sad,
                Task::Leave if player.left.is_some_and(|from| time > from) => Emotion::Surprised,
                Task::Leave => Emotion::Happy,
                _ if is_poked => Emotion::Happy,
                _ => Emotion::Calm,
            };
            let hop = if task == Task::Cheer { (time * 1.6 + index as f32 * 0.23).fract() } else { 1.0 };
            let poke = (1.0 - (time - player.poked) / 0.6).clamp(0.0, 1.0);
            let frame = Frame {
                time: time + index as f32 * 3.7,
                look: player.look,
                mood: Mood::Calm,
                emotion,
                walk: 0.0,
                stand: player.stand,
                step: 0.0,
                levels: [0.3, 0.55],
                poke: poke.max(if hop < 0.42 { 1.0 - hop / 0.42 } else { 0.0 }),
                air: if is_down { (1.0 - since / 0.18).max(0.0) } else { 1.0 },
                land: if is_down { (1.0 - since / LAND).max(0.0) } else { 0.0 },
                swing: 0.0,
                work: player.work,
                laze: 0.0,
                grow: 1.0,
            };
            if player.actor.draw(&frame, 0.0).is_ok() {
                stage.fill(&player.sheet, &player.actor.pixels);
            }
        }
        landings
    }

    /// Bergantian menyapa dengan kalimatnya sendiri, dimulai setelah semuanya mendarat.
    pub fn talk(&mut self, stage: &Stage, time: f32, task: Task) {
        if self.speech.as_ref().is_some_and(|speech| time > speech.until) {
            self.speech = None;
        }
        let occasion = match task {
            Task::Rest => "chat",
            Task::Cheer => "done",
            Task::Plead => "leaving",
            Task::Type | Task::Leave => {
                self.speech = None;
                return;
            }
        };
        if time < self.next || self.players.is_empty() || self.speech.is_some() {
            return;
        }
        // Urutannya melompat, supaya tidak terbaca seperti absen.
        let index = self.spoken * 2 % self.players.len();
        self.say(stage, index, occasion, time);
        self.next = time + 4.4;
    }

    /// Sudah mendarat dan bisa bicara.
    pub fn is_ready(&self, index: usize) -> bool {
        self.players.get(index).is_some_and(|player| player.landed.is_some())
    }

    fn say(&mut self, stage: &Stage, index: usize, occasion: &str, time: f32) {
        let kind = self.players[index].actor.kind.name();
        let language = if self.words.english { "en" } else { "id" };
        // Yang di tengah persis di bawah panelnya, jadi saat itu ia diam.
        if self.is_narrow && self.players[index].x == self.screen.0 / 2.0 {
            self.spoken += 1;
            return;
        }
        let lines = companion::lines(language, kind, occasion);
        let Some(line) = lines.get(self.spoken / self.players.len() % lines.len().max(1)) else { return };
        self.spoken += 1;
        self.tell(stage, index, line, time);
    }

    /// Satu kalimat di balon ucapan maskot itu.
    pub fn tell(&mut self, stage: &Stage, index: usize, line: &str, time: f32) {
        let kind = self.players[index].actor.kind.name();
        let text = format!("{}: {line}", self.words.t(&format!("mascotName.{kind}")));
        let Ok(canvas) = speech::paint(&text, &DARK, self.words, self.scale) else { return };
        let (wide, high) = canvas.size();
        let Ok(sheet) = stage.sheet((wide as usize, high as usize)) else { return };
        stage.fill(&sheet, canvas.pixels());
        let until = time + 2.2 + text.chars().count() as f32 * 0.045;
        self.speech =
            Some(Speech { player: index, sheet, size: (wide as f32, high as f32), from: time, until });
    }

    pub fn draw(&self, stage: &Stage, time: f32, alpha: f32) {
        for player in &self.players {
            stage.show(&player.sheet, (player.x - self.size.0 as f32 / 2.0, player.top), alpha);
        }
        if let Some(speech) = &self.speech {
            let player = &self.players[speech.player];
            let shown = ((time - speech.from) / 0.22).min((speech.until - time) / 0.18).clamp(0.0, 1.0);
            let most = (self.screen.0 - speech.size.0).max(0.0);
            let mut x = (player.x - speech.size.0 / 2.0).clamp(0.0, most);
            if self.is_narrow {
                let (middle, half) = (self.screen.0 / 2.0, 280.0 * self.scale);
                x = if player.x < middle {
                    x.min(middle - half - speech.size.0).max(0.0)
                } else {
                    x.max(middle + half).min(most)
                };
            }
            // Yang sedang duduk lebih rendah kepalanya.
            let head = player.top + self.size.1 as f32 * (0.15 - 0.12 * player.stand);
            stage.show(
                &speech.sheet,
                (x, head - speech.size.1 + (1.0 - shown) * 14.0 * self.scale),
                shown * alpha,
            );
        }
    }

    /// Maskot di bawah kursor.
    pub fn under(&self, (x, y): (f32, f32)) -> Option<usize> {
        let (wide, high) = (self.size.0 as f32 * 0.32, self.size.1 as f32);
        self.players.iter().position(|player| {
            (player.x - x).abs() < wide && (player.top + high * 0.1..player.top + high).contains(&y)
        })
    }

    pub fn poke(&mut self, stage: &Stage, index: usize, time: f32) {
        self.players[index].poked = time;
        self.say(stage, index, "hover", time);
        self.next = time + 5.0;
    }
}
