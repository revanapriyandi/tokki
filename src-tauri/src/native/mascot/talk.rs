//! Kapan maskot menyapa penggunanya lebih dulu. Yang dilihat hanya jam, letak kursor, dan sudah berapa lama
//! papan ketik dan tetikus diam, bukan apa yang diketik atau dibuka.

use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

use super::nature::Habit;
use super::temper::Chance;

/// Diam selama ini berarti penggunanya pergi.
const AWAY: f32 = 10.0 * 60.0;
/// Jeda sesingkat ini belum dihitung istirahat.
const BREAK: f32 = 3.0 * 60.0;
/// Bekerja selama ini tanpa istirahat membuatnya menegur.
const TIRING: f32 = 50.0 * 60.0;
/// Jarak antara dua kalimat spontan, dan antara dua teguran karena kursornya mendekat.
const GAP: f32 = 45.0;
const HOVER_GAP: f32 = 6.0 * 60.0;
const HOVER_SECONDS: f32 = 1.6;
const FIRST: (f32, f32) = (12.0, 25.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occasion {
    Chat,
    Busy,
    Back,
    Late,
    Hover,
    Done,
    Lifted,
    Fell,
}

impl Occasion {
    /// Namanya di `lines.json`.
    fn name(self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::Busy => "busy",
            Self::Back => "back",
            Self::Late => "late",
            Self::Hover => "hover",
            Self::Done => "done",
            Self::Lifted => "lifted",
            Self::Fell => "fell",
        }
    }
}

/// Sudah berapa detik papan ketik dan tetikus tidak disentuh.
pub fn idle_seconds() -> f32 {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    let known = unsafe { GetLastInputInfo(&mut info) }.as_bool();
    if known { unsafe { GetTickCount() }.wrapping_sub(info.dwTime) as f32 / 1000.0 } else { 0.0 }
}

pub struct Talk {
    habit: &'static Habit,
    chance: Chance,
    next: Option<f32>,
    last: f32,
    is_away: bool,
    /// Sejak kapan penggunanya bekerja tanpa istirahat.
    working_since: f32,
    hovered_since: Option<f32>,
    hovered: f32,
    said: Option<&'static str>,
}

impl Talk {
    pub fn new(habit: &'static Habit) -> Self {
        Self {
            habit,
            chance: Chance::new(),
            next: None,
            last: f32::NEG_INFINITY,
            is_away: false,
            working_since: 0.0,
            hovered_since: None,
            hovered: f32::NEG_INFINITY,
            said: None,
        }
    }

    /// Alasan untuk bicara sekarang, bila ada.
    pub fn occasion(&mut self, clock: f32, idle: f32, hour: u32, is_hovered: bool) -> Option<Occasion> {
        let next = *self.next.get_or_insert_with(|| clock + self.chance.between(FIRST));
        self.is_away |= idle >= AWAY;
        if idle >= BREAK {
            self.working_since = clock;
        }
        self.hovered_since = if is_hovered { self.hovered_since.or(Some(clock)) } else { None };
        // Tidak ada yang mendengar selama penggunanya pergi.
        if idle > BREAK || clock - self.last < GAP {
            return None;
        }
        let has_stayed = self.hovered_since.is_some_and(|since| clock - since >= HOVER_SECONDS);
        let found = if self.is_away {
            self.is_away = false;
            Occasion::Back
        } else if has_stayed && clock - self.hovered >= HOVER_GAP {
            self.hovered = clock;
            Occasion::Hover
        } else if clock - self.working_since >= TIRING {
            self.working_since = clock;
            Occasion::Busy
        } else if clock >= next {
            let is_late = !(5..23).contains(&hour);
            if is_late && self.chance.next() < 0.5 { Occasion::Late } else { Occasion::Chat }
        } else {
            return None;
        };
        self.spoke(clock);
        Some(found)
    }

    /// Setelah bicara karena alasan apa pun, sapaan berikutnya menunggu lagi.
    pub fn spoke(&mut self, clock: f32) {
        self.last = clock;
        let (least, most) = self.habit.chatty;
        self.next = Some(clock + self.chance.between((least * 60.0, most * 60.0)));
    }

    /// Kalimat untuk kejadian ini, dan bukan yang baru saja diucapkan.
    pub fn line(&mut self, language: &str, kind: &str, occasion: Occasion) -> Option<&'static str> {
        let all = crate::companion::lines(language, kind, occasion.name());
        let fresh: Vec<&str> =
            all.iter().map(String::as_str).filter(|line| Some(*line) != self.said).collect();
        let at = (self.chance.next() * fresh.len() as f32) as usize;
        self.said = fresh.get(at).copied().or(all.first().map(String::as_str));
        self.said
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kind, nature};
    use super::*;

    fn talk() -> Talk {
        Talk::new(&nature::of(Kind::Meme).habit)
    }

    #[test]
    fn it_greets_soon_and_then_waits() {
        let mut talk = talk();
        assert_eq!(talk.occasion(0.0, 0.0, 10, false), None);
        assert_eq!(talk.occasion(30.0, 0.0, 10, false), Some(Occasion::Chat));
        // Si jahil menunggu paling sedikit lima menit.
        assert_eq!(talk.occasion(300.0, 0.0, 10, false), None);
        assert_eq!(talk.occasion(1000.0, 0.0, 10, false), Some(Occasion::Chat));
    }

    #[test]
    fn it_notices_long_work_returns_and_a_waiting_cursor() {
        let mut talk = talk();
        talk.occasion(0.0, 0.0, 10, false);
        talk.spoke(TIRING - 60.0);
        assert_eq!(talk.occasion(TIRING + 1.0, 0.0, 10, false), Some(Occasion::Busy));
        // Selama pergi ia diam, lalu menyambut saat penggunanya kembali.
        assert_eq!(talk.occasion(TIRING + 700.0, 650.0, 10, false), None);
        assert_eq!(talk.occasion(TIRING + 701.0, 0.5, 10, false), Some(Occasion::Back));
        let start = TIRING + 760.0;
        assert_eq!(talk.occasion(start, 0.0, 10, true), None);
        assert_eq!(talk.occasion(start + 2.0, 0.0, 10, true), Some(Occasion::Hover));
        assert_eq!(talk.occasion(start + 60.0, 0.0, 10, true), None);
    }

    #[test]
    fn the_same_line_is_not_repeated_in_a_row() {
        let mut talk = talk();
        let mut before = None;
        for _ in 0..40 {
            let line = talk.line("id", "meme", Occasion::Chat);
            assert!(line.is_some() && line != before);
            before = line;
        }
    }
}
