//! Watak setiap maskot: cara duduk, berjalan, melambai, dan kebiasaannya. Berkasnya dipakai bersama
//! antarmuka web, jadi keduanya selalu sama.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

use super::Kind;

type Point = [f32; 3];

/// Letak tangan dari bahu dalam panjang satu ruas lengan, beserta goyangannya.
#[derive(Deserialize)]
pub struct Move {
    pub hand: Point,
    pub shake: Point,
    pub pace: f32,
    pub both: bool,
}

#[derive(Deserialize)]
pub struct Typing {
    pub pace: f32,
    pub high: f32,
}

#[derive(Deserialize)]
pub struct Air {
    pub hand: Point,
    pub other: Point,
    pub shake: Point,
    pub pace: f32,
    pub kick: f32,
    pub tuck: f32,
}

/// Letak tangan yang memegang, saat diminum, letak barang dari tangannya, dan tempatnya di lantai.
#[derive(Deserialize)]
pub struct Hold {
    pub hand: Point,
    pub sip: Point,
    pub grip: Point,
    pub floor: Point,
}

#[derive(Deserialize)]
pub struct Habit {
    /// Jeda antara dua jalan-jalan dalam detik, dan jaraknya dalam piksel logis.
    pub pause: (f32, f32),
    pub distance: (f32, f32),
    /// Peluang naik ke jendela lain, dan peluang berjalan melewati tepinya.
    pub climb: f32,
    pub stroll: f32,
    pub bored: f32,
    /// Jeda antara dua sapaan, dalam menit.
    pub chatty: (f32, f32),
    /// Klik beruntun yang membuatnya marah, dan elusan yang membuatnya senang.
    pub pokes: usize,
    pub pet: f32,
    /// Jatuh setinggi ini membuatnya pusing.
    pub dizzy: f32,
}

#[derive(Deserialize)]
pub struct Nature {
    /// Langkah lengkap tiap detik, dan panjang langkah dibanding panjang kakinya.
    pub cadence: f32,
    pub reach: f32,
    pub sway: f32,
    pub bounce: f32,
    pub swing: f32,
    /// Kedua kaki melompat bersama, seperti kelinci.
    pub hops: bool,
    /// Condong badan saat berjalan dan saat duduk, dan miringnya saat berdiri.
    pub lean: f32,
    pub lounge: f32,
    pub tilt: f32,
    pub sit: Point,
    pub stand: Point,
    /// Kebiasaan yang sesekali dilakukan saat santai.
    pub idle: Move,
    pub cheer: Move,
    pub typing: Typing,
    pub air: Air,
    /// Barang di tangan kirinya.
    pub hold: Option<Hold>,
    /// Sedalam apa ia menekuk lutut saat mendarat.
    pub squat: f32,
    pub habit: Habit,
}

static NATURES: LazyLock<HashMap<String, Nature>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../src/mascot/natures.json")).expect("natures.json rusak")
});

pub fn of(kind: Kind) -> &'static Nature {
    // Gambar pengguna tidak punya watak sendiri, jadi memakai kebiasaan si imut.
    let name = match kind {
        Kind::Boss => "boss",
        Kind::Cool => "cool",
        Kind::Cute | Kind::Sticker => "cute",
        Kind::Meme => "meme",
        Kind::Rabbit => "rabbit",
    };
    &NATURES[name]
}
