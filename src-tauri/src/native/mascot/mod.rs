//! Maskot 3D di Windows, digambar Direct3D 11 tanpa WebView2. Modelnya diekspor dari `src/mascot/scene`
//! dengan `scripts/export-mascots.mjs`, sedangkan gerak dan wajahnya mengikuti berkas yang sama di sana.

pub mod actor;
mod body;
mod bubble;
mod face;
pub mod gpu;
mod laze;
mod ledges;
mod model;
mod motion;
pub mod nature;
mod orders;
mod pen;
mod rig;
mod signs;
pub mod speech;
mod talk;
pub use talk::idle_seconds;
mod temper;
#[cfg(test)]
mod tests;
pub mod window;

/// Perasaan menentukan wajah dan gerak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Emotion {
    Calm,
    Happy,
    Love,
    Curious,
    Surprised,
    Worried,
    Panic,
    Angry,
    Sad,
    Dizzy,
    Bored,
    Sleep,
}

/// Keadaan limit, menentukan warna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Calm,
    Warn,
    Critical,
    Sleep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Boss,
    Cool,
    Cute,
    Meme,
    Rabbit,
    Sticker,
}

impl Kind {
    /// Namanya di pengaturan dan di berkas kalimatnya.
    pub fn name(self) -> &'static str {
        match self {
            Self::Boss => "boss",
            Self::Cool => "cool",
            Self::Cute => "cute",
            Self::Meme => "meme",
            Self::Rabbit => "rabbit",
            Self::Sticker => "image",
        }
    }

    pub fn named(name: &str) -> Self {
        match name {
            "cool" => Self::Cool,
            "cute" => Self::Cute,
            "meme" => Self::Meme,
            "rabbit" => Self::Rabbit,
            "image" => Self::Sticker,
            _ => Self::Boss,
        }
    }
}

/// Keadaan satu bingkai animasi.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    /// Detik sejak maskot muncul.
    pub time: f32,
    /// Arah pandang, -1 sampai 1.
    pub look: (f32, f32),
    pub mood: Mood,
    pub emotion: Emotion,
    /// -1 berjalan ke kiri, 1 ke kanan, 0 diam. Berubah berangsur supaya langkahnya tidak menyentak.
    pub walk: f32,
    /// 0 duduk, 1 berdiri.
    pub stand: f32,
    /// Langkah yang sudah ditempuh. Pecahannya adalah letak di dalam satu langkah.
    pub step: f32,
    /// Pemakaian tertinggi dua akun, 0 sampai 1.
    pub levels: [f32; 2],
    /// 1 tepat setelah diklik, lalu turun ke 0.
    pub poke: f32,
    /// 0 berpijak, 1 menggantung atau jatuh.
    pub air: f32,
    /// 1 tepat setelah mendarat, lalu turun ke 0.
    pub land: f32,
    /// Ayunan seluruh badan dari tengkuknya, dalam radian.
    pub swing: f32,
    /// 0 santai, 1 mengetik di laptop. Hanya saat duduk.
    pub work: f32,
    /// 0 biasa, 1 berbaring miring sambil menyangga kepala.
    pub laze: f32,
    /// Besarnya di dalam jendela, dihitung dari telapaknya.
    pub grow: f32,
}
