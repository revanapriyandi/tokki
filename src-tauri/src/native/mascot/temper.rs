//! Perasaan maskot: dari keadaan akun (`emotion.ts`), dan reaksi sesaat terhadap pengguna (`useTemper.ts`).

use super::nature::Habit;
use super::{Emotion, Mood};
use crate::accounts::view::AccountView;
use crate::db::settings::Settings;
use crate::native::app::limit_math::{highest, runs_out_at};
use crate::notify::is_current;

/// Selama ini setelah reset, maskot masih merayakannya.
const JOY: i64 = 30 * 60_000;
/// Penurunan sebesar ini hanya terjadi karena reset.
const RESET_DROP: f64 = 20.0;

const POKE_WINDOW: f32 = 4.0;
const PET_WINDOW: f32 = 2.2;
/// Digeser lebih jauh dari ini, dalam piksel logis, membuatnya pusing.
const DIZZY_DISTANCE: f32 = 1800.0;

/// Akun yang diikuti: pilihan pengguna, akun yang alatnya sedang bekerja, atau semua akun yang sedang masuk.
pub fn followed(accounts: Vec<AccountView>, chosen: &str, live: &[String]) -> Vec<AccountView> {
    let allowed: Vec<_> = accounts.into_iter().filter(|account| account.allowed == Some(true)).collect();
    if let Some(one) = allowed.iter().find(|account| account.id == chosen) {
        return vec![one.clone()];
    }
    // Bila yang bekerja belum punya akun yang disambungkan, limit alat lain tidak dipinjam untuk mewakilinya.
    let is_wanted = |account: &AccountView| live.is_empty() || live.iter().any(|tool| tool == account.tool);
    allowed.into_iter().filter(|account| account.active && is_wanted(account)).collect()
}

/// Perasaan dari keadaan akun. Yang paling mendesak didahulukan.
pub fn feeling(accounts: &[AccountView], settings: &Settings, idle: bool, now: i64) -> (Emotion, Mood) {
    let used = |account: &AccountView| highest(account, now).map_or(0.0, |limit| limit.used);
    let peak = accounts.iter().map(used).fold(0.0, f64::max);
    let has = |statuses: &[&str]| accounts.iter().any(|account| statuses.contains(&account.status.as_str()));
    if has(&["rejected", "expired"]) {
        (Emotion::Angry, Mood::Warn)
    } else if peak >= 99.5 {
        (Emotion::Sad, Mood::Critical)
    } else if peak >= settings.critical_percent {
        (Emotion::Panic, Mood::Critical)
    } else if peak >= settings.warn_percent || accounts.iter().any(|account| is_too_fast(account, now)) {
        (Emotion::Worried, Mood::Warn)
    } else if accounts.iter().any(|account| has_just_reset(account, now)) {
        (Emotion::Happy, Mood::Calm)
    } else if has(&["unreachable", "unreadable", "rateLimited"]) {
        (Emotion::Dizzy, Mood::Warn)
    } else if idle {
        (Emotion::Sleep, Mood::Sleep)
    } else {
        (Emotion::Calm, Mood::Calm)
    }
}

/// Sudah lebih dari separuh terpakai dan akan habis sebelum reset.
fn is_too_fast(account: &AccountView, now: i64) -> bool {
    account.limits.iter().any(|limit| {
        let points = account.history.get(&limit.window).map_or(&[][..], |points| points.as_slice());
        is_current(limit, now) && limit.used >= 50.0 && runs_out_at(limit, now, points).is_some()
    })
}

fn has_just_reset(account: &AccountView, now: i64) -> bool {
    account.history.values().any(|points| match points.as_slice() {
        [.., before, after] => before.1 - after.1 >= RESET_DROP && now - after.0 < JOY,
        _ => false,
    })
}

/// Bilangan acak kecil untuk jeda dan jarak jalan. Tidak dipakai untuk apa pun yang rahasia.
pub struct Chance(u64);

impl Chance {
    pub fn new() -> Self {
        Self(crate::paths::now_ms() as u64 | 1)
    }

    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1 << 24) as f32
    }

    pub fn between(&mut self, (least, most): (f32, f32)) -> f32 {
        least + self.next() * (most - least)
    }
}

/// Reaksi sesaat. Setelah lewat, maskot kembali ke perasaan dari akunnya. Semua waktu dalam detik.
pub struct Temper {
    habit: &'static Habit,
    reaction: Option<(Emotion, f32)>,
    pokes: Vec<f32>,
    petted: (f32, f32),
    carried: f32,
    calm_since: Option<f32>,
}

impl Temper {
    pub fn new(habit: &'static Habit) -> Self {
        let (reaction, pokes, petted) = (None, Vec::new(), (0.0, 0.0));
        Self { habit, reaction, pokes, petted, carried: 0.0, calm_since: None }
    }

    pub fn reaction(&self, time: f32) -> Option<Emotion> {
        self.reaction.filter(|(_, until)| time < *until).map(|(emotion, _)| emotion)
    }

    pub fn react(&mut self, emotion: Emotion, until: f32) {
        self.reaction = Some((emotion, until));
    }

    pub fn poke(&mut self, time: f32) {
        self.pokes.retain(|poke| time - poke < POKE_WINDOW);
        self.pokes.push(time);
        if self.pokes.len() >= self.habit.pokes {
            self.react(Emotion::Angry, time + 4.0);
        } else {
            self.react(Emotion::Happy, time + 1.5);
        }
    }

    /// Kursor bergerak di atas maskot tanpa menekan tombol.
    pub fn pet(&mut self, distance: f32, time: f32) {
        if time - self.petted.0 > PET_WINDOW {
            self.petted = (time, 0.0);
        }
        self.petted.1 += distance;
        if self.petted.1 >= self.habit.pet {
            self.petted = (time, 0.0);
            self.react(Emotion::Love, time + 3.0);
        }
    }

    pub fn lift(&mut self) {
        self.carried = 0.0;
        self.react(Emotion::Surprised, f32::INFINITY);
    }

    pub fn carry(&mut self, distance: f32) {
        self.carried += distance;
    }

    pub fn drop(&mut self, time: f32) {
        if self.carried > DIZZY_DISTANCE {
            self.react(Emotion::Dizzy, time + 3.5);
        } else {
            self.react(Emotion::Happy, time + 1.2);
        }
    }

    /// Perasaan yang ditampilkan sekarang. Sesekali bosan bila lama tidak diajak bermain.
    pub fn emotion(&mut self, felt: Emotion, is_hovered: bool, is_open: bool, time: f32) -> Emotion {
        if felt == Emotion::Calm && !is_open {
            let since = *self.calm_since.get_or_insert(time);
            if time - since >= self.habit.bored {
                self.calm_since = Some(time);
                if self.reaction(time).is_none() {
                    self.react(Emotion::Bored, time + 4.0);
                }
            }
        } else {
            self.calm_since = None;
        }
        let is_curious = is_hovered && matches!(felt, Emotion::Calm | Emotion::Sleep);
        self.reaction(time).unwrap_or(if is_curious { Emotion::Curious } else { felt })
    }
}

/// Sesekali berjalan ke kiri atau kanan. Berbalik arah bila sudah di tepi layar.
pub struct Wander {
    habit: &'static Habit,
    pub chance: Chance,
    direction: f32,
    next: Option<f32>,
}

impl Wander {
    pub fn new(habit: &'static Habit) -> Self {
        let mut chance = Chance::new();
        let direction = if chance.next() < 0.5 { -1.0 } else { 1.0 };
        Self { habit, chance, direction, next: None }
    }

    /// Jarak yang harus ditempuh sekarang, dalam piksel logis. Negatif berarti ke kiri.
    pub fn step(&mut self, may_walk: bool, time: f32) -> Option<f32> {
        if !may_walk {
            self.next = None;
            return None;
        }
        let next = *self.next.get_or_insert_with(|| time + self.chance.between(self.habit.pause) / 3.0);
        (time >= next).then(|| self.direction * self.chance.between(self.habit.distance))
    }

    /// Dipanggil setelah sampai, atau bila tepi layarnya terlalu dekat.
    pub fn rest(&mut self, has_walked: bool, time: f32) {
        if !has_walked || self.chance.next() < 0.5 {
            self.direction = -self.direction;
        }
        self.next = Some(time + self.chance.between(self.habit.pause));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kind, nature};
    use super::*;
    use crate::accounts::Origin;
    use crate::db::accounts::Limit;

    fn account(id: &str, tool: &'static str, used: f64) -> AccountView {
        let limit = Limit {
            window: "seven_day".into(),
            minutes: 0,
            used,
            resets_at: None,
            observed_at: 0,
            origin: "api".into(),
        };
        AccountView {
            id: id.into(),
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
            limits: vec![limit],
            history: Default::default(),
        }
    }

    #[test]
    fn the_most_urgent_state_decides_the_feeling() {
        let settings = Settings { warn_percent: 75.0, critical_percent: 90.0, ..Default::default() };
        let felt = |used: f64, idle| feeling(&[account("a", "codex", used)], &settings, idle, 0).0;
        assert_eq!(felt(10.0, false), Emotion::Calm);
        assert_eq!(felt(10.0, true), Emotion::Sleep);
        assert_eq!(felt(80.0, true), Emotion::Worried);
        assert_eq!(felt(92.0, false), Emotion::Panic);
        assert_eq!(felt(100.0, false), Emotion::Sad);
        let mut reset = account("a", "codex", 2.0);
        reset.history.insert("seven_day".into(), vec![(0, 80.0), (1, 2.0)]);
        assert_eq!(feeling(&[reset.clone()], &settings, false, 2).0, Emotion::Happy);
        assert_eq!(feeling(&[reset.clone()], &settings, false, JOY + 2).0, Emotion::Calm);
        reset.status = "expired".into();
        assert_eq!(feeling(&[reset], &settings, false, 2), (Emotion::Angry, Mood::Warn));
    }

    #[test]
    fn follows_the_chosen_account_then_the_working_tool() {
        let all = || vec![account("a", "codex", 1.0), account("b", "claude", 1.0)];
        let ids = |chosen, live: &[&str]| {
            let live: Vec<_> = live.iter().map(|tool| (*tool).to_owned()).collect();
            followed(all(), chosen, &live).into_iter().map(|account| account.id).collect::<Vec<_>>()
        };
        assert_eq!(ids("b", &["codex"]), ["b"]);
        assert_eq!(ids("", &["codex"]), ["a"]);
        assert_eq!(ids("", &["codex", "claude"]), ["a", "b"]);
        assert_eq!(ids("sudah dihapus", &[]), ["a", "b"]);
        // Gemini bekerja tanpa akun: limit Codex dan Claude tidak boleh tampil seolah miliknya.
        assert!(ids("", &["gemini"]).is_empty());
    }

    #[test]
    fn pokes_petting_and_carrying_cause_reactions() {
        let mut temper = Temper::new(&nature::of(Kind::Cute).habit);
        let calm = |temper: &mut Temper, time| temper.emotion(Emotion::Calm, false, false, time);
        temper.poke(0.0);
        assert_eq!(calm(&mut temper, 0.1), Emotion::Happy);
        assert_eq!(calm(&mut temper, 1.6), Emotion::Calm);
        (0..7).for_each(|_| temper.poke(10.0));
        assert_eq!(calm(&mut temper, 10.1), Emotion::Angry);
        temper.pet(200.0, 20.0);
        assert_eq!(calm(&mut temper, 20.1), Emotion::Calm);
        temper.pet(60.0, 20.5);
        assert_eq!(calm(&mut temper, 20.6), Emotion::Love);
        temper.lift();
        assert_eq!(calm(&mut temper, 500.0), Emotion::Surprised);
        temper.carry(2000.0);
        temper.drop(500.0);
        assert_eq!(calm(&mut temper, 500.1), Emotion::Dizzy);
        assert_eq!(temper.emotion(Emotion::Sleep, true, false, 600.0), Emotion::Curious);
        calm(&mut temper, 700.0);
        assert_eq!(calm(&mut temper, 796.0), Emotion::Bored);
    }

    #[test]
    fn walks_after_a_pause_and_turns_around_at_the_edge() {
        let mut wander = Wander::new(&nature::of(Kind::Cute).habit);
        assert_eq!(wander.step(true, 0.0), None);
        let first = wander.step(true, 15.0).unwrap();
        assert!((90.0..=300.0).contains(&first.abs()));
        wander.rest(false, 15.0);
        assert_eq!(wander.step(true, 24.0), None);
        assert!(wander.step(true, 61.0).unwrap() * first < 0.0);
        assert_eq!(wander.step(false, 62.0), None);
    }
}
