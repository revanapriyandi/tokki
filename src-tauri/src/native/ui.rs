//! Lapisan antarmuka kecil di atas kanvas. Setiap bingkai menggambar ulang seluruh tampilan sekaligus membaca
//! masukan, jadi tidak ada salinan keadaan yang bisa berbeda dengan yang terlihat.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use accesskit::{Role, Toggled};

use super::canvas::{Align, Canvas, Font, Ink, Picture, Rect};
use super::icons::Icon;
use super::logos;
use super::theme::{BODY, SMALL, Theme, mix};
use super::words::Words;

pub type Id = u64;

/// Pengenal dari nama yang unik di jendelanya.
pub fn id(name: impl Hash) -> Id {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

/// Kode tombol Windows yang dipakai.
pub mod keys {
    pub const BACK: u16 = 0x08;
    pub const TAB: u16 = 0x09;
    pub const ENTER: u16 = 0x0D;
    pub const ESCAPE: u16 = 0x1B;
    pub const SPACE: u16 = 0x20;
    pub const PAGE_UP: u16 = 0x21;
    pub const PAGE_DOWN: u16 = 0x22;
    pub const END: u16 = 0x23;
    pub const HOME: u16 = 0x24;
    pub const LEFT: u16 = 0x25;
    pub const UP: u16 = 0x26;
    pub const RIGHT: u16 = 0x27;
    pub const DOWN: u16 = 0x28;
    pub const DELETE: u16 = 0x2E;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub code: u16,
    pub ctrl: bool,
    pub shift: bool,
}

/// Permintaan dari pembaca layar atau alat otomasi.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Click(Id),
    Focus(Id),
    SetValue(Id, String),
}

/// Yang terjadi sejak bingkai sebelumnya.
#[derive(Debug, Clone, Default)]
pub struct Input {
    /// `None` bila kursor di luar jendela.
    pub mouse: Option<(f32, f32)>,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub wheel: f32,
    pub keys: Vec<Key>,
    /// Huruf yang diketik atau ditempel.
    pub text: String,
    pub requests: Vec<Request>,
}

/// Satu bagian antarmuka seperti yang dikenal pembaca layar.
#[derive(Debug, Clone)]
pub struct Node {
    pub id: Id,
    pub role: Role,
    pub label: String,
    pub value: String,
    pub hint: String,
    pub area: Rect,
    pub layer: usize,
    pub disabled: bool,
    pub toggled: Option<Toggled>,
    pub expanded: Option<bool>,
    /// Nilai, terendah, dan tertinggi untuk pengukur.
    pub range: Option<[f64; 3]>,
    pub clickable: bool,
    pub editable: bool,
    /// Perubahannya dibacakan tanpa perlu difokus.
    pub live: bool,
}

impl Node {
    pub fn new(role: Role, label: impl Into<String>) -> Self {
        Self {
            id: 0,
            role,
            label: label.into(),
            value: String::new(),
            hint: String::new(),
            area: Rect::default(),
            layer: 0,
            disabled: false,
            toggled: None,
            expanded: None,
            range: None,
            clickable: false,
            editable: false,
            live: false,
        }
    }

    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(Toggled::from(on));
        self
    }

    pub fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Press {
    pub hovered: bool,
    pub focused: bool,
    pub clicked: bool,
    /// Terang sorotan, 0 sampai 1.
    pub glow: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    Outline,
    Solid,
    Quiet,
}

pub struct Button<'a> {
    pub label: &'a str,
    /// Nama lengkap untuk pembaca layar bila `label` terlalu singkat.
    pub spoken: Option<&'a str>,
    pub icon: Option<Icon>,
    pub look: Look,
    pub busy: bool,
    pub disabled: bool,
    pub expanded: Option<bool>,
    pub font: Font,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            spoken: None,
            icon: None,
            look: Look::Outline,
            busy: false,
            disabled: false,
            expanded: None,
            font: super::theme::STRONG,
        }
    }

    pub fn solid(mut self) -> Self {
        self.look = Look::Solid;
        self
    }

    pub fn quiet(mut self) -> Self {
        self.look = Look::Quiet;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn spoken(mut self, spoken: &'a str) -> Self {
        self.spoken = Some(spoken);
        self
    }

    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct Choice {
    pub label: String,
    pub hint: String,
}

impl Choice {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), hint: String::new() }
    }
}

/// Daftar pilihan yang sedang terbuka.
struct Popup {
    owner: Id,
    anchor: Rect,
    choices: Vec<Choice>,
    chosen: Option<usize>,
    cursor: usize,
    opened: bool,
}

#[derive(Default, Clone, Copy)]
struct Scroll {
    offset: f32,
    target: f32,
    most: f32,
    /// Kapan terakhir digulir, untuk menampilkan batang gulirnya sebentar.
    moved: f64,
}

#[derive(Default, Clone, Copy)]
struct Caret {
    at: usize,
    anchor: usize,
    shift: f32,
}

#[derive(Default)]
pub struct FieldOptions<'a> {
    pub placeholder: &'a str,
    pub password: bool,
    pub numeric: bool,
    pub icon: Option<Icon>,
    pub align_right: bool,
    /// Tanpa garis tepi, misalnya di palet perintah.
    pub bare: bool,
    pub most: usize,
}

#[derive(Default, Clone, Copy)]
pub struct Edited {
    pub changed: bool,
    pub submitted: bool,
    /// Fokusnya baru saja lepas.
    pub left: bool,
}

const FIELD_HEIGHT: f32 = 32.0;
/// Berapa kali tampilan dihitung ulang sebelum ditampilkan, bila sebuah klik mengubah isinya.
const PASSES: usize = 5;
/// Lama satu bagian masuk dan jeda ke bagian berikutnya, dalam detik.
const RISE: f64 = 0.52;
const STEP: f64 = 0.034;
const TIP_DELAY: f64 = 0.5;
const BAR_SECONDS: f64 = 1.2;

pub struct Ui {
    /// Letak kanvasnya di dalam jendela, bila jendelanya lebih besar.
    pub origin: (f32, f32),
    pub canvas: Canvas,
    pub theme: &'static Theme,
    pub words: Words,
    pub size: (f32, f32),
    pub input: Input,
    /// Waktu sekarang dalam milidetik.
    pub now: i64,
    /// Detik sejak jendela dibuka, untuk animasi.
    pub clock: f64,
    pub passed: f32,
    /// Jendelanya sedang dipakai. Hiasan yang bergerak berhenti saat tidak.
    pub is_active: bool,
    /// Pengguna meminta Windows mengurangi animasi.
    pub still: bool,
    /// Masih ada yang bergerak, jadi bingkai berikutnya tetap diperlukan.
    pub moving: bool,
    /// Paling lama berapa detik sampai bingkai berikutnya, walau tidak ada yang bergerak.
    pub wake: f64,
    /// Isinya berubah di tengah bingkai, jadi harus digambar ulang sebelum ditampilkan.
    pub dirty: bool,
    pub hand: bool,
    pub typing_cursor: bool,
    /// Teks yang harus disalin ke papan klip.
    pub copy: Option<String>,
    pub nodes: Vec<Node>,
    pub focus: Option<Id>,
    /// Fokusnya datang dari papan ketik, jadi garisnya ditampilkan.
    pub focus_visible: bool,
    reveal: bool,
    /// Fokusnya baru diminta, jadi digulir ke tempatnya pada bingkai berikutnya.
    wanted: bool,
    /// Bagian ini tetap menerima masukan walau ada lapisan di atasnya.
    always: bool,
    returns: Vec<Option<Id>>,
    order: Vec<(usize, Id)>,
    fields_seen: Vec<Id>,
    was_focused: Option<Id>,
    active: Option<Id>,
    layer: usize,
    /// Lapisan teratas pada bingkai sebelumnya. Hanya lapisan ini yang menerima masukan.
    top: usize,
    highest: usize,
    clip: Rect,
    pub alpha: f32,
    pub shift: f32,
    values: HashMap<Id, f32>,
    /// Isi, waktu mulai, dan apakah masih digambar. Yang tidak digambar dilupakan, jadi animasinya berputar lagi.
    scenes: HashMap<Id, (u64, f64, bool)>,
    scrolls: HashMap<Id, Scroll>,
    scrolling: Vec<(Id, Rect)>,
    carets: HashMap<Id, Caret>,
    /// Isi sebelumnya dari isian yang sedang diketik, untuk Ctrl+Z. Kata sandi tidak pernah disimpan.
    undo: (Id, Vec<String>),
    popup: Option<Popup>,
    picked: Option<(Id, usize)>,
    tip: Option<(Id, String, Rect)>,
    tip_since: (Id, f64),
    ring: Option<(Rect, Rect, f32)>,
}

impl Ui {
    pub fn new(canvas: Canvas, theme: &'static Theme, words: Words) -> Self {
        Self {
            origin: (0.0, 0.0),
            canvas,
            theme,
            words,
            size: (0.0, 0.0),
            input: Input::default(),
            now: 0,
            clock: 0.0,
            passed: 0.0,
            is_active: true,
            still: false,
            moving: false,
            wake: 30.0,
            dirty: false,
            hand: false,
            typing_cursor: false,
            copy: None,
            nodes: Vec::new(),
            focus: None,
            focus_visible: false,
            reveal: false,
            wanted: false,
            always: false,
            returns: Vec::new(),
            order: Vec::new(),
            fields_seen: Vec::new(),
            was_focused: None,
            active: None,
            layer: 0,
            top: 0,
            highest: 0,
            clip: Rect::default(),
            alpha: 1.0,
            shift: 0.0,
            values: HashMap::new(),
            scenes: HashMap::new(),
            scrolls: HashMap::new(),
            scrolling: Vec::new(),
            carets: HashMap::new(),
            undo: (0, Vec::new()),
            popup: None,
            picked: None,
            tip: None,
            tip_since: (0, 0.0),
            ring: None,
        }
    }

    /// Satu bingkai. `draw` bisa dipanggil lagi bila sebuah klik mengubah isinya.
    pub fn frame(&mut self, input: Input, clock: f64, mut draw: impl FnMut(&mut Self)) {
        self.passed = (clock - self.clock).clamp(0.0, 0.1) as f32;
        self.clock = clock;
        self.canvas.begin();
        let (width, height) = self.canvas.size();
        self.size = (width as f32 / self.canvas.scale(), height as f32 / self.canvas.scale());
        let quiet = Input { mouse: input.mouse, down: input.down, ..Default::default() };
        self.input = input;
        self.moving = false;
        self.wake = 30.0;
        for pass in 0..PASSES {
            self.dirty = false;
            self.begin();
            draw(self);
            self.finish();
            self.scenes.retain(|_, scene| std::mem::take(&mut scene.2));
            if !self.dirty {
                return;
            }
            self.input = quiet.clone();
            self.passed = 0.0;
            if pass == PASSES - 1 {
                self.moving = true;
            }
        }
    }

    fn begin(&mut self) {
        self.nodes.clear();
        self.order.clear();
        self.fields_seen.clear();
        self.scrolling.clear();
        (self.layer, self.highest) = (0, 0);
        (self.alpha, self.shift) = (1.0, 0.0);
        (self.hand, self.typing_cursor) = (false, false);
        (self.tip, self.ring) = (None, None);
        self.reveal |= std::mem::take(&mut self.wanted);
        self.clip = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        self.canvas.set_clip(self.clip);
        for request in std::mem::take(&mut self.input.requests) {
            if let Request::Focus(id) = request {
                (self.focus, self.reveal) = (Some(id), true);
            } else {
                self.input.requests.push(request);
            }
        }
    }

    fn finish(&mut self) {
        self.draw_popup();
        let full = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        if let Some((area, clip, radius)) = self.ring.take() {
            self.canvas.set_clip(clip.grown(3.0).overlap(full));
            self.canvas.stroke(area.grown(3.0), radius + 3.0, 2.0, Ink(self.theme.focus, 1.0));
        }
        self.canvas.set_clip(full);
        self.draw_tip();
        self.reveal = false;

        if self.highest != self.top {
            if self.highest > self.top {
                self.returns.push(self.focus.take());
                self.focus = self.order.iter().find(|(layer, _)| *layer == self.highest).map(|(_, id)| *id);
            } else {
                let gone = self.returns.len().saturating_sub(self.top - self.highest);
                self.focus = self.returns.drain(gone..).next().flatten();
            }
            self.top = self.highest;
            self.active = None;
            self.dirty = true;
        }
        let order: Vec<Id> =
            self.order.iter().filter(|(layer, _)| *layer == self.highest).map(|(_, id)| *id).collect();
        while let Some(at) = self.input.keys.iter().position(|key| key.code == keys::TAB) {
            let back = self.input.keys.remove(at).shift;
            if order.is_empty() {
                continue;
            }
            let now = self.focus.and_then(|focus| order.iter().position(|id| *id == focus));
            let next = match (now, back) {
                (Some(now), false) => (now + 1) % order.len(),
                (Some(now), true) => (now + order.len() - 1) % order.len(),
                (None, false) => 0,
                (None, true) => order.len() - 1,
            };
            self.focus = Some(order[next]);
            (self.focus_visible, self.reveal, self.dirty) = (true, true, true);
        }
        if self.input.pressed && self.active.is_none() {
            self.focus = None;
        }
        // Isian yang ditinggalkan harus sempat menyimpan isinya.
        if self.was_focused != self.focus {
            self.dirty |= self.was_focused.is_some_and(|id| self.fields_seen.contains(&id));
            self.was_focused = self.focus;
        }
        if self.input.released || !self.input.down && self.active.is_some() {
            self.active = None;
        }
    }

    /// Ada lapisan di atas halaman, misalnya dialog.
    pub fn is_covered(&self) -> bool {
        self.top > 0
    }

    fn listens(&self) -> bool {
        self.always || self.layer == self.top
    }

    /// Untuk tombol jendela, yang harus bisa diklik walau ada dialog.
    pub fn always<T>(&mut self, draw: impl FnOnce(&mut Self) -> T) -> T {
        self.always = true;
        let result = draw(self);
        self.always = false;
        result
    }

    /// Kursor berada di `area` dan bagian itu tidak tertutup.
    pub fn over(&self, area: Rect) -> bool {
        let visible = area.moved(0.0, self.shift).overlap(self.clip);
        self.listens() && self.input.mouse.is_some_and(|(x, y)| visible.contains(x, y))
    }

    /// Posisi kursor relatif terhadap tampilan yang sedang digambar.
    pub fn mouse(&self) -> (f32, f32) {
        let (x, y) = self.input.mouse.unwrap_or((-1.0, -1.0));
        (x, y - self.shift)
    }

    /// Mengambil satu tombol dari antrean.
    pub fn key(&mut self, code: u16) -> bool {
        self.take_key(|key| key.code == code && !key.ctrl).is_some()
    }

    pub fn take_key(&mut self, wanted: impl Fn(&Key) -> bool) -> Option<Key> {
        let at = self.input.keys.iter().position(wanted)?;
        Some(self.input.keys.remove(at))
    }

    /// Nilai yang mendekati `goal` sedikit demi sedikit. Nilai pertamanya langsung `goal`.
    pub fn ease(&mut self, id: Id, goal: f32, speed: f32) -> f32 {
        self.ease_from(id, goal, goal, speed)
    }

    pub fn ease_from(&mut self, id: Id, from: f32, goal: f32, speed: f32) -> f32 {
        let value = self.values.entry(id).or_insert(from);
        if self.still {
            *value = goal;
        }
        let gap = goal - *value;
        let done = gap.abs() < 0.002_f32.max(goal.abs() * 0.0005);
        *value = if done { goal } else { *value + gap * (1.0 - (-self.passed * speed).exp()) };
        self.moving |= !done;
        *value
    }

    /// Ukuran yang baru diketahui setelah isinya digambar, untuk latar di bawahnya.
    pub fn remember(&mut self, id: Id, value: f32) {
        // Selisih kecil hanya sisa pembulatan. Tanpa batas ini keduanya bisa saling mengubah tanpa henti.
        if (self.remembered(id, f32::MIN) - value).abs() > 0.5 {
            self.values.insert(id, value);
            self.dirty = true;
        }
    }

    pub fn remembered(&self, id: Id, first: f32) -> f32 {
        self.values.get(&id).copied().unwrap_or(first)
    }

    /// Detik sejak isi `id` berganti, yaitu sejak `content` berubah.
    pub fn scene(&mut self, id: Id, content: impl Hash) -> f64 {
        let content = self::id(content);
        let clock = self.clock;
        let scene = self.scenes.entry(id).or_insert((content, clock, true));
        if scene.0 != content {
            *scene = (content, clock, true);
        }
        scene.2 = true;
        if self.still { f64::MAX } else { clock - scene.1 }
    }

    /// Kemajuan masuk bagian ke-`order`, 0 sampai 1, dengan pegas tanpa pantulan.
    pub fn entered(&mut self, seconds: f64, order: usize) -> f32 {
        let at = (seconds - order.min(7) as f64 * STEP) / RISE;
        self.moving |= at < 1.0;
        super::view::spring(at.clamp(0.0, 1.0) as f32)
    }

    /// Menggambar bagian yang masuk sambil naik dan menjadi jelas.
    pub fn rise<T>(&mut self, seconds: f64, order: usize, draw: impl FnOnce(&mut Self) -> T) -> T {
        let shown = self.entered(seconds, order);
        let before = (self.alpha, self.shift);
        self.alpha *= shown;
        self.shift += (1.0 - shown) * 12.0;
        let result = draw(self);
        (self.alpha, self.shift) = before;
        result
    }

    pub fn faded<T>(&mut self, alpha: f32, draw: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.alpha;
        self.alpha *= alpha;
        let result = draw(self);
        self.alpha = before;
        result
    }

    /// Lapisan yang menutupi semua yang sudah digambar, seperti dialog.
    pub fn above<T>(&mut self, draw: impl FnOnce(&mut Self) -> T) -> T {
        let before = (self.layer, self.clip, self.alpha, self.shift, std::mem::take(&mut self.scrolling));
        self.layer = self.highest + 1;
        self.highest = self.layer;
        self.clip = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        (self.alpha, self.shift) = (1.0, 0.0);
        self.canvas.set_clip(self.clip);
        // Garis fokus dan petunjuk milik lapisan bawah tidak boleh tembus.
        (self.ring, self.tip) = (None, None);
        let result = draw(self);
        (self.layer, self.clip, self.alpha, self.shift, self.scrolling) = before;
        self.canvas.set_clip(self.clip);
        result
    }

    pub fn clipped<T>(&mut self, area: Rect, draw: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.clip;
        self.clip = area.moved(0.0, self.shift).overlap(before);
        self.canvas.set_clip(self.clip);
        let result = draw(self);
        self.clip = before;
        self.canvas.set_clip(before);
        result
    }

    // Gambar dasar. Semuanya mengikuti kepekatan dan geseran bagian yang sedang masuk.

    fn ink(&self, color: u32) -> Ink {
        Ink(color, self.alpha)
    }

    pub fn is_visible(&self, area: Rect) -> bool {
        !area.moved(0.0, self.shift).overlap(self.clip).is_empty()
    }

    pub fn fill(&mut self, area: Rect, radius: f32, color: u32) {
        self.canvas.fill(area.moved(0.0, self.shift), radius, self.ink(color));
    }

    pub fn wash(&mut self, area: Rect, radius: f32, color: u32, alpha: f32) {
        self.canvas.fill(area.moved(0.0, self.shift), radius, Ink(color, self.alpha * alpha));
    }

    pub fn stroke(&mut self, area: Rect, radius: f32, color: u32) {
        self.canvas.stroke(area.moved(0.0, self.shift), radius, 1.0, self.ink(color));
    }

    pub fn shadow(&mut self, area: Rect, radius: f32, blur: f32, alpha: f32) {
        self.canvas.shadow(
            area.moved(0.0, self.shift + blur / 5.0),
            radius,
            blur,
            Ink(0, self.alpha * alpha),
        );
    }

    /// Garis mendatar setipis satu piksel layar.
    pub fn rule(&mut self, x: f32, y: f32, width: f32) {
        let thin = self.canvas.scale().floor().max(1.0) / self.canvas.scale();
        let scale = self.canvas.scale();
        let y = ((y + self.shift) * scale).round() / scale;
        self.canvas.fill(Rect::new(x, y, width, thin), 0.0, self.ink(self.theme.line));
    }

    pub fn text(&mut self, text: &str, area: Rect, font: Font, color: u32, align: Align) {
        if self.is_visible(area) {
            self.canvas.label(text, area.moved(0.0, self.shift), font, self.ink(color), align);
        }
    }

    pub fn left(&mut self, text: &str, area: Rect, font: Font, color: u32) {
        self.text(text, area, font, color, Align::Left);
    }

    pub fn right(&mut self, text: &str, area: Rect, font: Font, color: u32) {
        self.text(text, area, font, color, Align::Right);
    }

    pub fn width(&mut self, text: &str, font: Font) -> f32 {
        self.canvas.measure(text, font).0
    }

    /// Teks beberapa baris. Mengembalikan tingginya, dan ikut dibaca pembaca layar.
    pub fn paragraph(&mut self, text: &str, x: f32, y: f32, width: f32, font: Font, color: u32) -> f32 {
        let height = self.canvas.paragraph_height(text, font, width);
        let area = Rect::new(x, y, width, height + 1.0);
        if self.is_visible(area) {
            self.canvas.paragraph(text, area.moved(0.0, self.shift), font, self.ink(color));
        }
        self.say(Role::Label, text, area);
        height
    }

    pub fn icon(&mut self, icon: Icon, area: Rect, size: f32, color: u32) {
        self.canvas.icon(icon, area.moved(0.0, self.shift), size, self.ink(color));
    }

    /// Logo sebuah AI, atau `false` bila tidak ada.
    pub fn logo(&mut self, name: &str, area: Rect, size: f32, color: u32) -> bool {
        let Some(index) = logos::find(name) else { return false };
        self.canvas.logo(index, area.moved(0.0, self.shift), size, Ink(color, self.alpha));
        true
    }

    pub fn line(&mut self, points: &[(f32, f32)], thickness: f32, color: u32) {
        let moved: Vec<_> = points.iter().map(|(x, y)| (*x, y + self.shift)).collect();
        self.canvas.line(&moved, thickness, self.ink(color));
    }

    pub fn picture(&mut self, picture: &Picture, area: Rect) {
        if self.is_visible(area) {
            self.canvas.picture(picture, area.moved(0.0, self.shift), self.alpha);
        }
    }

    /// Lingkaran memutar untuk pekerjaan yang sedang berjalan.
    pub fn spinner(&mut self, area: Rect, size: f32, color: u32) {
        let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
        let start = if self.still { 0.0 } else { self.clock as f32 * std::f32::consts::TAU };
        let radius = size * 0.38;
        let points: Vec<_> = (0..=18)
            .map(|step| start + step as f32 * 0.27)
            .map(|angle| (cx + radius * angle.cos(), cy + radius * angle.sin()))
            .collect();
        self.line(&points, size / 12.0, color);
        self.wake = self.wake.min(0.033);
    }

    // Pembaca layar.

    pub fn node(&mut self, id: Id, area: Rect, node: Node) {
        self.nodes.push(Node { id, area: area.moved(0.0, self.shift), layer: self.layer, ..node });
    }

    /// Teks yang tidak bisa diklik.
    pub fn say(&mut self, role: Role, text: &str, area: Rect) {
        let id = id(("teks", self.layer, self.nodes.len(), text));
        self.node(id, area, Node::new(role, text));
    }

    /// Judul bagian, sekaligus digambar.
    pub fn heading(&mut self, text: &str, x: f32, y: f32, width: f32) {
        let area = Rect::new(x, y, width, 22.0);
        self.left(text, area, super::theme::HEAD, self.theme.ink);
        self.say(Role::Heading, text, area);
    }

    /// Kabar yang dibacakan saat berubah.
    pub fn status(&mut self, name: &str, text: &str, area: Rect) {
        self.node(id(("kabar", name)), area, Node { live: true, ..Node::new(Role::Status, text) });
    }

    // Masukan.

    /// Bagian yang bisa diklik, difokus dengan Tab, dan dipakai pembaca layar.
    pub fn press(&mut self, id: Id, area: Rect, radius: f32, node: Node) -> Press {
        let disabled = node.disabled;
        self.node(id, area, Node { clickable: true, ..node });
        self.sense(id, area, radius, disabled, true)
    }

    fn sense(&mut self, id: Id, area: Rect, radius: f32, disabled: bool, in_order: bool) -> Press {
        let hovered = !disabled && self.over(area);
        let mut press = Press { hovered, ..Default::default() };
        if disabled {
            press.glow = self.ease(self::id((id, "sorot")), 0.0, 18.0);
            return press;
        }
        if in_order {
            self.order.push((self.layer, id));
        }
        if self.listens() {
            if hovered && self.input.pressed {
                self.active = Some(id);
                self.focus = Some(id);
                self.focus_visible = false;
            }
            press.clicked = hovered && self.input.released && self.active == Some(id);
            press.clicked |= self.requested(id);
            press.focused = self.focus == Some(id);
            if press.focused {
                if self.key(keys::ENTER) || self.key(keys::SPACE) {
                    press.clicked = true;
                }
                if self.focus_visible {
                    self.ring = Some((area.moved(0.0, self.shift), self.clip, radius));
                }
                self.keep_in_view(area);
            }
        }
        self.hand |= hovered;
        self.dirty |= press.clicked;
        let goal = if hovered { 1.0 } else { 0.0 };
        press.glow = self.ease(self::id((id, "sorot")), goal, 18.0);
        press
    }

    fn requested(&mut self, id: Id) -> bool {
        let at = self.input.requests.iter().position(|request| *request == Request::Click(id));
        at.map(|at| self.input.requests.remove(at)).is_some()
    }

    /// Fokus yang pindah lewat papan ketik menggulir halamannya.
    fn keep_in_view(&mut self, area: Rect) {
        let Some((scroll, view)) = self.scrolling.last().copied().filter(|_| self.reveal) else { return };
        let area = area.grown(12.0);
        if let Some(scroll) = self.scrolls.get_mut(&scroll) {
            if area.y < view.y {
                scroll.target = (scroll.target - (view.y - area.y)).max(0.0);
            } else if area.bottom() > view.bottom() {
                scroll.target = (scroll.target + area.bottom() - view.bottom()).min(scroll.most);
            }
            scroll.offset = scroll.target;
            self.reveal = false;
            self.dirty = true;
        }
    }

    /// Petunjuk singkat yang muncul setelah kursor diam sebentar.
    pub fn tip(&mut self, id: Id, press: Press, text: &str, area: Rect) {
        if press.hovered && !text.is_empty() {
            self.tip = Some((id, text.to_owned(), area.moved(0.0, self.shift)));
        }
    }

    fn draw_tip(&mut self) {
        let Some((id, text, area)) = self.tip.take().filter(|_| !self.input.down) else {
            self.tip_since = (0, self.clock);
            return;
        };
        if self.tip_since.0 != id {
            self.tip_since = (id, self.clock);
        }
        let waited = self.clock - self.tip_since.1;
        if waited < TIP_DELAY {
            self.moving = true;
            return;
        }
        let most = 380.0;
        let wide = self.width(&text, SMALL).min(most);
        let high = self.canvas.paragraph_height(&text, SMALL, wide + 1.0);
        let size = (wide + 18.0, high + 10.0);
        let x = (area.x + area.w / 2.0 - size.0 / 2.0).clamp(8.0, (self.size.0 - size.0 - 8.0).max(8.0));
        let below = area.bottom() + 8.0;
        let y = if below + size.1 > self.size.1 - 4.0 { area.y - size.1 - 8.0 } else { below };
        let bubble = Rect::new(x, y, size.0, size.1);
        (self.alpha, self.shift) = (1.0, 0.0);
        self.shadow(bubble, 6.0, 12.0, 0.25);
        self.fill(bubble, 6.0, self.theme.raised);
        self.stroke(bubble, 6.0, self.theme.line);
        let inside = Rect::new(x + 9.0, y + 5.0, wide + 2.0, high + 1.0);
        self.canvas.paragraph(&text, inside, SMALL, Ink(self.theme.ink, 1.0));
    }

    // Komponen.

    pub fn button_width(&mut self, button: &Button) -> f32 {
        let icon = if button.icon.is_some() || button.busy { 24.0 } else { 0.0 };
        let padding = if button.look == Look::Quiet { 8.0 } else { 12.0 };
        self.width(button.label, button.font).ceil() + icon + 2.0 * padding
    }

    /// Tombol setinggi 32 dengan sudut kiri atas di `x`, `y`. Lebarnya mengikuti isinya bila `width` nol.
    pub fn button(&mut self, name: impl Hash, x: f32, y: f32, width: f32, button: &Button) -> bool {
        let id = id(name);
        let width = if width > 0.0 { width } else { self.button_width(button) };
        let area = Rect::new(x, y, width, 32.0);
        let label = button.spoken.unwrap_or(button.label);
        let mut node = Node::new(Role::Button, label).disabled(button.disabled || button.busy);
        node.expanded = button.expanded;
        let press = self.press(id, area, 6.0, node);
        let theme = self.theme;
        let dim = if button.disabled || button.busy { 0.5 } else { 1.0 };
        self.faded(dim, |ui| {
            let color = match button.look {
                Look::Solid => {
                    ui.wash(area, 6.0, theme.ink, 1.0 - press.glow * 0.15);
                    theme.bg
                }
                look => {
                    ui.wash(area, 6.0, theme.sunken, press.glow);
                    if look == Look::Outline {
                        ui.stroke(area, 6.0, theme.edge);
                        theme.ink
                    } else {
                        mix(theme.ink, press.glow, theme.muted)
                    }
                }
            };
            let text = ui.width(button.label, button.font);
            let has_icon = button.icon.is_some() || button.busy;
            let content = text + if has_icon { 24.0 } else { 0.0 };
            let mut start = area.x + (area.w - content).max(0.0) / 2.0;
            if has_icon {
                let place = Rect::new(start, area.y, 16.0, area.h);
                if button.busy {
                    ui.spinner(place, 16.0, color);
                } else if let Some(icon) = button.icon {
                    ui.icon(icon, place, 16.0, color);
                }
                start += 24.0;
            }
            let place = Rect::new(start, area.y, (area.right() - start).max(0.0), area.h);
            ui.left(button.label, place, button.font, color);
        });
        press.clicked
    }

    /// Tombol ikon 32 kali 32 dengan nama yang muncul sebagai petunjuk.
    pub fn icon_button(
        &mut self,
        name: impl Hash,
        x: f32,
        y: f32,
        icon: Icon,
        label: &str,
        tip: &str,
    ) -> bool {
        let id = id(name);
        let area = Rect::new(x, y, 32.0, 32.0);
        let press = self.press(id, area, 6.0, Node::new(Role::Button, label));
        self.tip(id, press, tip, area);
        self.wash(area, 6.0, self.theme.sunken, press.glow);
        let color = mix(self.theme.ink, press.glow, self.theme.muted);
        self.icon(icon, area, 16.0, color);
        press.clicked
    }

    /// Panah yang membuka rincian satu baris.
    pub fn expand(&mut self, name: impl Hash, x: f32, y: f32, open: bool, label: &str) -> bool {
        let id = id(name);
        let area = Rect::new(x, y, 32.0, 32.0);
        let spoken = self.words.fill("details.for", &[("name", label)]);
        let press = self.press(id, area, 6.0, Node::new(Role::Button, spoken).expanded(open));
        self.tip(id, press, self.words.t(if open { "details.hide" } else { "details.show" }), area);
        self.wash(area, 6.0, self.theme.sunken, press.glow);
        let turn = self.ease(self::id((id, "putar")), if open { 1.0 } else { 0.0 }, 16.0);
        let color = mix(self.theme.ink, press.glow, self.theme.muted);
        self.chevron(area, 16.0, turn, color);
        press.clicked
    }

    /// Panah ke bawah yang berbalik ke atas saat `turn` mendekati satu.
    pub fn chevron(&mut self, area: Rect, size: f32, turn: f32, color: u32) {
        let (cx, cy, unit) = (area.x + area.w / 2.0, area.y + area.h / 2.0, size / 24.0);
        let rise = 3.0 * unit * (1.0 - 2.0 * turn);
        let points = [(cx - 6.0 * unit, cy - rise), (cx, cy + rise), (cx + 6.0 * unit, cy - rise)];
        self.line(&points, 2.0 * unit, color);
    }

    pub fn toggle(&mut self, name: impl Hash, x: f32, y: f32, on: bool, label: &str, disabled: bool) -> bool {
        let id = id(name);
        let area = Rect::new(x, y, 40.0, 24.0);
        let node = Node::new(Role::Switch, label).toggled(on).disabled(disabled);
        let press = self.press(id, area, 12.0, node);
        let at = self.ease(self::id((id, "geser")), if on { 1.0 } else { 0.0 }, 20.0);
        let color = mix(self.theme.good_fill, at, self.theme.edge);
        self.faded(if disabled { 0.4 } else { 1.0 }, |ui| {
            ui.fill(area, 12.0, color);
            ui.fill(Rect::new(x + 2.0 + at * 16.0, y + 2.0, 20.0, 20.0), 10.0, 0xFFFFFF);
        });
        press.clicked
    }

    /// Kotak centang 24 kali 24. `state` kosong berarti hanya sebagian yang terpilih.
    pub fn checkbox(&mut self, name: impl Hash, area: Rect, state: Option<bool>, label: &str) -> bool {
        let mut node = Node::new(Role::CheckBox, label);
        node.toggled = Some(state.map_or(Toggled::Mixed, Toggled::from));
        let press = self.press(id(name), area, 6.0, node);
        let place = Rect::new(area.x, area.y + (area.h - 24.0) / 2.0, 24.0, 24.0);
        if state == Some(true) {
            self.fill(place, 6.0, self.theme.ink);
            self.icon(Icon::Check, place, 16.0, self.theme.bg);
        } else {
            self.wash(place, 6.0, self.theme.sunken, press.glow);
            self.stroke(place, 6.0, self.theme.edge);
            if state.is_none() {
                self.fill(Rect::new(place.x + 6.0, place.y + 11.0, 12.0, 2.0), 1.0, self.theme.ink);
            }
        }
        press.clicked
    }

    /// Kelompok pilihan tunggal. Satu perhentian Tab, lalu panah kiri dan kanan berpindah di dalamnya.
    pub fn radio(
        &mut self,
        name: impl Hash,
        label: &str,
        areas: &[(Rect, String)],
        now: Option<usize>,
    ) -> Radio {
        let group = id(name);
        let stop = now.unwrap_or(0);
        let mut result = Radio { clicked: None, glows: Vec::with_capacity(areas.len()) };
        for (index, (area, text)) in areas.iter().enumerate() {
            let id = id((group, index));
            let node = Node::new(Role::RadioButton, text.clone()).toggled(now == Some(index)).hint(label);
            self.node(id, *area, Node { clickable: true, ..node });
            let press = self.sense(id, *area, 6.0, false, index == stop);
            result.glows.push(press.glow);
            if press.clicked {
                result.clicked = Some(index);
            }
            if press.focused && !areas.is_empty() {
                let next = if self.key(keys::RIGHT) || self.key(keys::DOWN) {
                    Some((index + 1) % areas.len())
                } else if self.key(keys::LEFT) || self.key(keys::UP) {
                    Some((index + areas.len() - 1) % areas.len())
                } else {
                    None
                };
                if let Some(next) = next {
                    self.focus = Some(self::id((group, next)));
                    (self.focus_visible, self.dirty) = (true, true);
                    result.clicked = Some(next);
                    // Tombol yang dituju tidak boleh ikut membaca panah yang sama.
                    self.input.keys.clear();
                }
            }
        }
        result.clicked = result.clicked.filter(|index| now != Some(*index));
        result
    }

    pub fn segmented_width(&mut self, options: &[String]) -> f32 {
        options.iter().map(|option| self.width(option, BODY).ceil() + 24.0).sum::<f32>() + 4.0
    }

    pub fn segmented(
        &mut self,
        name: &str,
        label: &str,
        x: f32,
        y: f32,
        options: &[String],
        now: Option<usize>,
    ) -> Option<usize> {
        let width = self.segmented_width(options);
        self.fill(Rect::new(x, y, width, 32.0), 8.0, self.theme.sunken);
        let mut left = x + 2.0;
        let mut areas = Vec::with_capacity(options.len());
        for option in options {
            let wide = self.width(option, BODY).ceil() + 24.0;
            areas.push((Rect::new(left, y + 2.0, wide, 28.0), option.clone()));
            left += wide;
        }
        if let Some((area, _)) = now.and_then(|now| areas.get(now)) {
            // Posisinya relatif terhadap kelompoknya, jadi tidak ikut meluncur saat halaman bergeser.
            let start = self.ease(id((name, "awal")), area.x - x, 18.0);
            let wide = self.ease(id((name, "lebar")), area.w, 18.0);
            let place = Rect::new(x + start, area.y, wide, area.h);
            self.fill(place, 6.0, self.theme.selected);
            self.faded(0.4, |ui| ui.stroke(place, 6.0, ui.theme.edge));
        }
        let radio = self.radio((name, "pilihan"), label, &areas, now);
        for (index, (area, text)) in areas.iter().enumerate() {
            let strength = if now == Some(index) { 1.0 } else { radio.glows[index] };
            let color = mix(self.theme.ink, strength, self.theme.muted);
            self.text(text, *area, BODY, color, Align::Center);
        }
        radio.clicked
    }

    /// Pilihan yang membuka daftar di bawahnya. Mengembalikan pilihan baru.
    pub fn picker(
        &mut self,
        name: impl Hash,
        label: &str,
        area: Rect,
        choices: &[Choice],
        now: usize,
        quiet: bool,
    ) -> Option<usize> {
        let id = id(name);
        let shown = choices.get(now).map_or("", |choice| &choice.label).to_owned();
        let open = self.popup.as_ref().is_some_and(|popup| popup.owner == id);
        let node = Node::new(Role::ComboBox, label).value(shown.clone()).expanded(open);
        let press = self.press(id, area, 6.0, node);
        self.wash(area, 6.0, self.theme.sunken, press.glow);
        let padding = if quiet { 8.0 } else { 12.0 };
        if !quiet {
            self.stroke(area, 6.0, self.theme.edge);
        }
        let text = Rect::new(area.x + padding, area.y, area.w - 2.0 * padding - 18.0, area.h);
        self.left(&shown, text, if quiet { super::theme::STRONG } else { BODY }, self.theme.ink);
        let arrow = Rect::new(area.right() - padding - 14.0, area.y, 14.0, area.h);
        self.chevron(arrow, 14.0, 0.0, self.theme.muted);
        let by_key = press.focused && (self.key(keys::DOWN) || self.key(keys::UP));
        if (press.clicked || by_key) && !choices.is_empty() {
            self.popup = Some(Popup {
                owner: id,
                anchor: area.moved(0.0, self.shift),
                choices: choices.to_vec(),
                chosen: Some(now),
                cursor: now,
                opened: true,
            });
            self.scrolls.remove(&self::id("daftar pilihan"));
            self.dirty = true;
        } else if let Some(popup) = self.popup.as_mut().filter(|popup| popup.owner == id) {
            popup.anchor = area.moved(0.0, self.shift);
        }
        let (_, index) = self.picked.take_if(|(owner, _)| *owner == id)?;
        self.dirty = true;
        (index != now).then_some(index)
    }

    pub fn picker_width(&mut self, choices: &[Choice], now: usize, quiet: bool) -> f32 {
        let text = choices.get(now).map_or(0.0, |choice| self.width(&choice.label, BODY)).ceil();
        (text + 20.0 + if quiet { 18.0 } else { 26.0 }).min(224.0)
    }

    fn draw_popup(&mut self) {
        let Some(mut popup) = self.popup.take() else { return };
        let count = popup.choices.len();
        let mut keep = true;
        self.above(|ui| {
            let mut wide = popup.anchor.w;
            for choice in &popup.choices {
                let hint =
                    if choice.hint.is_empty() { 0.0 } else { ui.width(&choice.hint, SMALL).min(288.0) + 8.0 };
                wide = wide.max(ui.width(&choice.label, BODY) + hint + 50.0);
            }
            let wide = wide.min(ui.size.0 - 16.0);
            let full = count as f32 * 33.0 + 8.0;
            let below = ui.size.1 - popup.anchor.bottom() - 14.0;
            let above = popup.anchor.y - 14.0;
            let high = full.min(320.0).min(below.max(above));
            let y = if high <= below { popup.anchor.bottom() + 6.0 } else { popup.anchor.y - 6.0 - high };
            let x = popup.anchor.x.clamp(8.0, (ui.size.0 - wide - 8.0).max(8.0));
            let panel = Rect::new(x, y, wide, high);
            let time = ui.scene(id("pilihan terbuka"), popup.owner);
            let shown = if popup.opened { super::view::spring((time / 0.16).min(1.0) as f32) } else { 1.0 };
            ui.moving |= shown < 1.0;
            ui.alpha = shown;
            ui.shift = (shown - 1.0) * 6.0;
            ui.shadow(panel, 8.0, 24.0, 0.3);
            ui.fill(panel, 8.0, ui.theme.raised);
            ui.stroke(panel, 8.0, ui.theme.line);

            let before = popup.cursor;
            if ui.key(keys::DOWN) {
                popup.cursor = (popup.cursor + 1).min(count - 1);
            }
            if ui.key(keys::UP) {
                popup.cursor = popup.cursor.saturating_sub(1);
            }
            if ui.key(keys::HOME) {
                popup.cursor = 0;
            }
            if ui.key(keys::END) {
                popup.cursor = count - 1;
            }
            // Mengetik huruf melompat ke pilihan yang diawali huruf itu.
            let typed = std::mem::take(&mut ui.input.text).trim().to_lowercase();
            if !typed.is_empty() {
                let starts = |index: &usize| popup.choices[*index].label.to_lowercase().starts_with(&typed);
                let after = (popup.cursor + 1..count).chain(0..count).find(starts);
                popup.cursor = after.unwrap_or(popup.cursor);
            }
            let by_key = popup.cursor != before || std::mem::take(&mut popup.opened);
            let list = panel.grown(-4.0);
            if by_key {
                let top = popup.cursor as f32 * 33.0;
                let scroll = ui.scrolls.entry(id("daftar pilihan")).or_default();
                scroll.most = (count as f32 * 33.0 - list.h).max(0.0);
                let target = scroll.target.clamp((top + 33.0 - list.h).max(0.0), top).min(scroll.most);
                (scroll.target, scroll.offset) = (target, target);
            }
            let mut choose =
                if ui.key(keys::ENTER) || ui.key(keys::SPACE) { Some(popup.cursor) } else { None };
            ui.scroll("daftar pilihan", list, |ui, area| {
                for (index, choice) in popup.choices.iter().enumerate() {
                    let row = Rect::new(area.x, area.y + index as f32 * 33.0, area.w, 33.0);
                    let node = Node::new(Role::ListBoxOption, choice.label.clone())
                        .toggled(popup.chosen == Some(index))
                        .hint(choice.hint.clone());
                    let press = ui.press(id(("pilihan", index)), row, 6.0, node);
                    if press.hovered && (ui.input.pressed || ui.input.mouse_moved(&mut ui.values)) {
                        popup.cursor = index;
                    }
                    if press.clicked {
                        choose = Some(index);
                    }
                    if popup.cursor == index {
                        ui.fill(row, 6.0, ui.theme.sunken);
                    }
                    if popup.chosen == Some(index) {
                        ui.icon(Icon::Check, Rect::new(row.x + 6.0, row.y, 14.0, row.h), 14.0, ui.theme.ink);
                    }
                    let label = Rect::new(row.x + 28.0, row.y, row.w - 34.0, row.h);
                    ui.left(&choice.label, label, BODY, ui.theme.ink);
                    if !choice.hint.is_empty() {
                        let start = row.x + 36.0 + ui.width(&choice.label, BODY);
                        let hint = Rect::new(start, row.y, (row.right() - start - 8.0).max(0.0), row.h);
                        ui.left(&choice.hint, hint, SMALL, ui.theme.muted);
                    }
                }
                count as f32 * 33.0
            });
            // Daftar ini memakai panah, jadi fokusnya tidak ditampilkan per baris.
            ui.ring = None;
            let outside = ui.input.pressed && !ui.over(panel);
            if let Some(index) = choose {
                ui.picked = Some((popup.owner, index));
                keep = false;
            } else if ui.key(keys::ESCAPE) || ui.key(keys::TAB) || outside && ui.top == ui.layer {
                keep = false;
            }
        });
        if keep {
            self.popup = Some(popup);
        } else {
            self.dirty = true;
        }
    }

    /// Bagian yang bisa digulir. `draw` menerima letak isinya dan mengembalikan tingginya.
    pub fn scroll(&mut self, name: impl Hash, view: Rect, draw: impl FnOnce(&mut Self, Rect) -> f32) {
        let id = id(name);
        let mut scroll = self.scrolls.get(&id).copied().unwrap_or_default();
        // Dialog dan daftar yang lebih dalam membaca roda lebih dulu, jadi nilainya diambil setelah isinya digambar.
        let seen = scroll;
        self.scrolls.insert(id, scroll);
        self.scrolling.push((id, view));
        let content = Rect::new(view.x, view.y - scroll.offset, view.w, view.h);
        let height = self.clipped(view, |ui| draw(ui, content));
        self.scrolling.pop();
        scroll = self.scrolls.get(&id).copied().unwrap_or(seen);
        scroll.most = (height - view.h).max(0.0);

        if self.over(view) && self.input.wheel != 0.0 && scroll.most > 0.0 {
            scroll.target -= std::mem::take(&mut self.input.wheel);
            scroll.moved = self.clock;
        }
        if self.scrolling.is_empty() && self.listens() && self.popup.is_none() {
            let page = view.h * 0.9;
            let moves = [
                (keys::PAGE_DOWN, page),
                (keys::PAGE_UP, -page),
                (keys::HOME, f32::MIN),
                (keys::END, f32::MAX),
                (keys::DOWN, 60.0),
                (keys::UP, -60.0),
            ];
            for (code, distance) in moves {
                if self.key(code) {
                    scroll.target = (scroll.target + distance).clamp(0.0, scroll.most);
                    scroll.moved = self.clock;
                }
            }
        }

        let bar = Rect::new(view.right() - 8.0, view.y, 8.0, view.h);
        let size = (view.h * view.h / (view.h + scroll.most)).max(28.0);
        let grip = self::id((id, "batang"));
        if scroll.most > 0.0 {
            let travel = view.h - size;
            if self.input.pressed && self.over(bar) {
                (self.active, self.focus) = (Some(grip), None);
                let top = view.y + scroll.offset / scroll.most * travel;
                let inside = self.mouse().1 - top;
                let hold = if (0.0..size).contains(&inside) { inside } else { size / 2.0 };
                self.values.insert(self::id((grip, "pegang")), hold);
            }
            if self.active == Some(grip) {
                let hold = self.values.get(&self::id((grip, "pegang"))).copied().unwrap_or(0.0);
                scroll.target = (self.mouse().1 - hold - view.y) / travel.max(1.0) * scroll.most;
                scroll.offset = scroll.target.clamp(0.0, scroll.most);
                scroll.moved = self.clock;
            }
        }
        scroll.target = scroll.target.clamp(0.0, scroll.most);
        let gap = scroll.target - scroll.offset;
        if self.still || gap.abs() < 0.3 {
            scroll.offset = scroll.target;
        } else {
            scroll.offset += gap * (1.0 - (-self.passed * 22.0).exp());
            self.moving = true;
        }
        // Isinya sudah digambar dengan letak lama, misalnya saat halamannya memendek.
        self.dirty |= (scroll.offset - seen.offset).abs() > 0.01;
        self.scrolls.insert(id, scroll);

        let recent = self.clock - scroll.moved < BAR_SECONDS && scroll.moved > 0.0;
        let wanted = scroll.most > 0.0 && (recent || self.over(bar) || self.active == Some(grip));
        self.moving |= recent;
        let shown = self.ease(self::id((id, "tampak")), if wanted { 1.0 } else { 0.0 }, 14.0);
        if shown > 0.01 && scroll.most > 0.0 {
            let top = view.y + scroll.offset / scroll.most * (view.h - size);
            self.wash(Rect::new(bar.x + 2.0, top + 2.0, 4.0, size - 4.0), 2.0, self.theme.edge, shown);
        }
    }

    pub fn scroll_to_top(&mut self, name: impl Hash) {
        self.scrolls.remove(&id(name));
    }

    /// Menggulir sampai `area` terlihat.
    pub fn scroll_into(&mut self, name: impl Hash, view: Rect, area: Rect) {
        if let Some(scroll) = self.scrolls.get_mut(&id(name)) {
            let hidden = (view.y - area.y).max(0.0) - (area.bottom() - view.bottom()).max(0.0);
            scroll.target = (scroll.target - hidden).clamp(0.0, scroll.most);
            self.moving = true;
        }
    }

    /// Isian satu baris. `value` langsung berubah saat diketik.
    pub fn field(
        &mut self,
        name: impl Hash,
        label: &str,
        area: Rect,
        value: &mut String,
        options: &FieldOptions,
    ) -> Edited {
        let id = id(name);
        let mut edited = Edited::default();
        self.fields_seen.push(id);
        let spoken = if options.password { "•".repeat(value.chars().count()) } else { value.clone() };
        let role = if options.password { Role::PasswordInput } else { Role::TextInput };
        let node = Node::new(role, label).value(spoken).hint(options.placeholder);
        self.node(id, area, Node { editable: true, clickable: true, ..node });
        let arriving = self.reveal && self.focus == Some(id);
        // Enter dan spasi milik isian ini, bukan klik.
        let held = std::mem::take(&mut self.input.keys);
        let press = self.sense(id, area, 6.0, false, true);
        self.input.keys = held;
        self.hand &= !press.hovered;
        self.typing_cursor |= press.hovered;
        if press.clicked && self.focus != Some(id) {
            self.focus = Some(id);
        }
        let set =
            self.input.requests.iter().position(|one| matches!(one, Request::SetValue(to, _) if *to == id));
        if let Some(Request::SetValue(_, text)) = set.map(|at| self.input.requests.remove(at)) {
            *value = text;
            edited.changed = true;
        }

        let mut caret = self.carets.get(&id).copied().unwrap_or_default();
        let count = value.chars().count();
        (caret.at, caret.anchor) = (caret.at.min(count), caret.anchor.min(count));
        let start = area.x
            + if options.icon.is_some() {
                32.0
            } else if options.bare {
                16.0
            } else {
                12.0
            };
        let inner = Rect::new(start, area.y, area.right() - 10.0 - start, area.h);
        let font = if options.bare { Font { size: 16.0, weight: 400 } } else { BODY };
        let shown = |value: &str| {
            if options.password { "•".repeat(value.chars().count()) } else { value.to_owned() }
        };

        if self.active == Some(id) {
            let at = self.nearest(&shown(value), font, self.mouse().0 - inner.x + caret.shift);
            caret.at = at;
            if self.input.pressed {
                caret.anchor = at;
            }
        }
        if press.focused && self.listens() {
            // Pindah lewat Tab memilih seluruh isinya, seperti isian Windows.
            if arriving || self.was_focused != Some(id) && self.focus_visible {
                (caret.anchor, caret.at) = (0, count);
            }
            if self.undo.0 != id {
                self.undo = (id, Vec::new());
            }
            if self.take_key(|key| key.ctrl && key.code == u16::from(b'Z')).is_some()
                && let Some(before) = self.undo.1.pop()
            {
                *value = before;
                (caret.at, caret.anchor) = (value.chars().count(), value.chars().count());
                edited.changed = true;
            }
            let before = (!options.password).then(|| value.clone());
            let typed = self.edit(value, &mut caret, options);
            if let Some(before) = before.filter(|_| typed) {
                self.undo.1.push(before);
                let extra = self.undo.1.len().saturating_sub(100);
                self.undo.1.drain(..extra);
            }
            edited.changed |= typed;
            edited.submitted = self.key(keys::ENTER);
        }
        edited.left = self.was_focused == Some(id) && self.focus != Some(id);

        let text = shown(value);
        let before: String = text.chars().take(caret.at).collect();
        let at = self.width(&before, font);
        let whole = self.width(&text, font);
        caret.shift = caret
            .shift
            .clamp((at - inner.w + 2.0).max(0.0), at.max(0.0))
            .min((whole - inner.w + 2.0).max(0.0));
        let slack = if options.align_right { (inner.w - whole - 2.0).max(0.0) } else { 0.0 };
        self.carets.insert(id, caret);

        if !options.bare {
            self.stroke(area, 6.0, self.theme.edge);
        }
        if let Some(icon) = options.icon {
            self.icon(icon, Rect::new(area.x + 10.0, area.y, 14.0, area.h), 14.0, self.theme.muted);
        }
        self.clipped(inner.grown(1.0), |ui| {
            if press.focused && caret.at != caret.anchor {
                let (from, to) = (caret.at.min(caret.anchor), caret.at.max(caret.anchor));
                let head: String = text.chars().take(from).collect();
                let part: String = text.chars().take(to).collect();
                let (left, right) = (ui.width(&head, font), ui.width(&part, font));
                let mark = Rect::new(
                    inner.x + slack + left - caret.shift,
                    inner.y + 6.0,
                    right - left,
                    inner.h - 12.0,
                );
                ui.wash(mark, 2.0, ui.theme.focus, 0.35);
            }
            if text.is_empty() {
                ui.left(options.placeholder, inner, font, ui.theme.muted);
            } else {
                let line = Rect::new(inner.x + slack - caret.shift, inner.y, whole + 4.0, inner.h);
                ui.left(&text, line, font, ui.theme.ink);
            }
            if press.focused {
                let x = inner.x + slack + at - caret.shift;
                let high = font.size + 5.0;
                ui.fill(Rect::new(x, inner.y + (inner.h - high) / 2.0, 1.2, high), 0.0, ui.theme.ink);
            }
        });
        self.dirty |= edited.changed || edited.submitted || edited.left;
        edited
    }

    pub fn search(
        &mut self,
        name: impl Hash,
        label: &str,
        x: f32,
        y: f32,
        width: f32,
        value: &mut String,
    ) -> bool {
        let options = FieldOptions { placeholder: label, icon: Some(Icon::Search), ..Default::default() };
        self.field(name, label, Rect::new(x, y, width, FIELD_HEIGHT), value, &options).changed
    }

    fn nearest(&mut self, text: &str, font: Font, x: f32) -> usize {
        let mut best = (x.abs(), 0);
        let mut head = String::new();
        for (index, letter) in text.chars().enumerate() {
            head.push(letter);
            let gap = (self.width(&head, font) - x).abs();
            if gap < best.0 {
                best = (gap, index + 1);
            }
        }
        best.1
    }

    /// Menjalankan ketikan dan pintasan pada isian yang sedang difokus.
    fn edit(&mut self, value: &mut String, caret: &mut Caret, options: &FieldOptions) -> bool {
        let mut letters: Vec<char> = value.chars().collect();
        let original = letters.clone();
        let cut = |letters: &mut Vec<char>, caret: &mut Caret| {
            let (from, to) = (caret.at.min(caret.anchor), caret.at.max(caret.anchor));
            letters.drain(from..to);
            (caret.at, caret.anchor) = (from, from);
            from != to
        };
        let mut rest = Vec::new();
        for key in std::mem::take(&mut self.input.keys) {
            let word = |letters: &[char], from: usize, back: bool| {
                let solid = |at: usize| !letters[at].is_whitespace();
                let mut at = from;
                if back {
                    while at > 0 && !solid(at - 1) {
                        at -= 1;
                    }
                    while at > 0 && solid(at - 1) {
                        at -= 1;
                    }
                } else {
                    while at < letters.len() && solid(at) {
                        at += 1;
                    }
                    while at < letters.len() && !solid(at) {
                        at += 1;
                    }
                }
                at
            };
            let moved = match key.code {
                keys::LEFT if key.ctrl => Some(word(&letters, caret.at, true)),
                keys::RIGHT if key.ctrl => Some(word(&letters, caret.at, false)),
                keys::LEFT if caret.at != caret.anchor && !key.shift => Some(caret.at.min(caret.anchor)),
                keys::RIGHT if caret.at != caret.anchor && !key.shift => Some(caret.at.max(caret.anchor)),
                keys::LEFT => Some(caret.at.saturating_sub(1)),
                keys::RIGHT => Some((caret.at + 1).min(letters.len())),
                keys::HOME => Some(0),
                keys::END => Some(letters.len()),
                _ => None,
            };
            if let Some(at) = moved {
                caret.at = at;
                if !key.shift {
                    caret.anchor = at;
                }
                continue;
            }
            match key.code {
                keys::BACK | keys::DELETE => {
                    if caret.at == caret.anchor {
                        caret.anchor = match (key.code == keys::BACK, key.ctrl) {
                            (true, true) => word(&letters, caret.at, true),
                            (true, false) => caret.at.saturating_sub(1),
                            (false, true) => word(&letters, caret.at, false),
                            (false, false) => (caret.at + 1).min(letters.len()),
                        };
                    }
                    cut(&mut letters, caret);
                }
                0x41 if key.ctrl => (caret.anchor, caret.at) = (0, letters.len()),
                0x43 | 0x58 if key.ctrl => {
                    let (from, to) = (caret.at.min(caret.anchor), caret.at.max(caret.anchor));
                    if from != to && !options.password {
                        self.copy = Some(letters[from..to].iter().collect());
                        if key.code == 0x58 {
                            cut(&mut letters, caret);
                        }
                    }
                }
                _ => rest.push(key),
            }
        }
        self.input.keys = rest;
        let most = if options.most > 0 { options.most } else { 4000 };
        for letter in std::mem::take(&mut self.input.text).chars() {
            let fits = !letter.is_control()
                && (!options.numeric || letter.is_ascii_digit() || ",.".contains(letter));
            if fits {
                cut(&mut letters, caret);
                if letters.len() < most {
                    letters.insert(caret.at, letter);
                    caret.at += 1;
                    caret.anchor = caret.at;
                }
            }
        }
        let changed = letters != original;
        if changed {
            *value = letters.into_iter().collect();
        }
        changed
    }

    /// Dialog di tengah jendela. `draw` menerima panelnya. Mengembalikan benar bila diminta tutup.
    pub fn modal(
        &mut self,
        name: &str,
        title: &str,
        size: (f32, f32),
        dismissable: bool,
        draw: impl FnOnce(&mut Self, Rect),
    ) -> bool {
        self.above(|ui| {
            let time = ui.scene(id(("dialog", name)), ());
            let shown = super::view::spring((time / 0.3).clamp(0.0, 1.0) as f32);
            ui.moving |= shown < 1.0;
            let whole = Rect::new(0.0, 0.0, ui.size.0, ui.size.1);
            ui.wash(whole, 0.0, 0x000000, 0.5 * shown);
            let panel = Rect::new((ui.size.0 - size.0) / 2.0, (ui.size.1 - size.1) / 2.0, size.0, size.1);
            (ui.alpha, ui.shift) = (shown, (1.0 - shown) * 14.0);
            ui.shadow(panel, 12.0, 40.0, 0.35);
            ui.fill(panel, 12.0, ui.theme.raised);
            ui.stroke(panel, 12.0, ui.theme.line);
            ui.node(id(("dialog", name)), panel, Node::new(Role::Dialog, title));
            draw(ui, panel);
            let outside = ui.input.pressed && ui.listens() && !ui.over(panel) && ui.active.is_none();
            let escaped = ui.listens() && ui.popup.is_none() && ui.key(keys::ESCAPE);
            let close = dismissable && (outside || escaped);
            ui.dirty |= close;
            close
        })
    }

    /// Memindahkan kursor ke sebuah isian, dan menggulir sampai terlihat.
    pub fn focus_to(&mut self, name: impl Hash) {
        (self.focus, self.focus_visible) = (Some(id(name)), true);
        self.wanted = true;
        self.dirty = true;
    }

    pub fn is_focused(&self, name: impl Hash) -> bool {
        self.focus == Some(id(name))
    }

    /// Sedang mengetik di sebuah isian, jadi pintasan satu huruf tidak berlaku.
    pub fn is_typing(&self) -> bool {
        self.focus.is_some_and(|focus| self.fields_seen.contains(&focus))
    }
}

impl Input {
    /// Kursor benar-benar bergerak, bukan daftarnya yang bergulir di bawahnya.
    fn mouse_moved(&self, values: &mut HashMap<Id, f32>) -> bool {
        let Some((x, y)) = self.mouse else { return false };
        let key = id("kursor terakhir");
        values.insert(key, x * 7.0 + y).is_some_and(|before| before != x * 7.0 + y)
    }
}

pub struct Radio {
    pub clicked: Option<usize>,
    pub glows: Vec<f32>,
}
