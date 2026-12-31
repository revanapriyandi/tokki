//! Dialog peta gelembung di tab Konteks: satu kelompok adalah satu alat, dan luas gelembungnya sebanding dengan
//! tokennya. Garis menghubungkan pekerjaan yang sama di beberapa alat. Hitungan letaknya sama dengan
//! `src/lib/bubbles.ts`.

use std::collections::HashMap;

use accesskit::Role;

use super::super::canvas::{Align, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, SMALL_STRONG, tool_color};
use super::super::ui::{Id, Node, Ui, id, keys};
use super::super::words::folder_name;
use super::model::{Bubbles, Command, Grab, State, View};
use super::overview::{open_project, period};
use super::parts::{Cat, empty_state, list_skeleton, tool_name};
use crate::usage::replay::{Replay, Track};

/// Alat setelah ini digabung, supaya kelompoknya tetap terbaca.
const TOOLS: usize = 6;
/// Gelembung tiap alat. Sisanya digabung menjadi satu, supaya jumlah luasnya tetap benar.
const MOST: usize = 36;
/// Jari-jari terkecil, dibandingkan dengan gelembung yang memuat seluruh token.
const LEAST: f32 = 0.035;
const GAP: f32 = 0.012;
const BORDER: f32 = 0.045;
/// Jari-jari terbesar di layar, supaya satu proyek tidak memenuhi kartunya.
const LARGEST: f32 = 150.0;
/// Geseran yang lebih pendek dari ini tetap dianggap klik.
const CLICK: f32 = 4.0;
/// Lebar pudarnya di tepi peta, dalam garis dua piksel.
const EDGE: usize = 22;
/// Lama memutar seluruh rentangnya.
const PLAY_SECONDS: f32 = 10.0;
/// Kekuatan pegas dan redamannya saat kembali ke tempatnya.
const SPRING: (f32, f32) = (150.0, 13.0);

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Circle {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

impl Circle {
    fn away(&self, x: f32, y: f32) -> f32 {
        (self.x - x).hypot(self.y - y)
    }
}

/// Menyusun lingkaran dari yang terbesar. Yang berikutnya menyentuh dua lingkaran lain, sedekat mungkin
/// dengan pusatnya. `flat` lebih dari satu membuat susunannya melebar.
fn pack(radii: &[f32], gap: f32, flat: f32) -> Vec<Circle> {
    let mut order: Vec<usize> = (0..radii.len()).collect();
    order.sort_by(|a, b| radii[*b].total_cmp(&radii[*a]));
    let mut placed: Vec<Circle> = Vec::new();
    for index in &order {
        let r = radii[*index];
        let mut spots = Vec::new();
        for (at, a) in placed.iter().enumerate() {
            let near = a.r + r + gap;
            spots.push((a.x + near, a.y));
            for b in &placed[..at] {
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let (far, other) = (dx.hypot(dy), b.r + r + gap);
                let along = (near * near - other * other + far * far) / (2.0 * far);
                let side = near * near - along * along;
                if side < 0.0 {
                    continue;
                }
                let (ux, uy, side) = (dx / far, dy / far, side.sqrt());
                let (x, y) = (a.x + along * ux, a.y + along * uy);
                spots.push((x - side * uy, y + side * ux));
                spots.push((x + side * uy, y - side * ux));
            }
        }
        let is_free = |x: f32, y: f32| placed.iter().all(|one| one.away(x, y) > one.r + r + gap - 1e-4);
        let cost = |(x, y): (f32, f32)| (x / flat).powi(2) + y * y;
        let spot = spots.into_iter().filter(|(x, y)| is_free(*x, *y));
        let (x, y) = spot.min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or_default();
        placed.push(Circle { x, y, r });
    }
    let mut found = vec![Circle::default(); radii.len()];
    order.into_iter().zip(placed).for_each(|(index, one)| found[index] = one);
    found
}

/// Kiri, atas, kanan, bawah.
fn bounds(circles: &[Circle]) -> [f32; 4] {
    circles.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |[left, top, right, bottom], one| {
        [left.min(one.x - one.r), top.min(one.y - one.r), right.max(one.x + one.r), bottom.max(one.y + one.r)]
    })
}

/// Lingkaran tiap alat, dan gelembung di dalamnya, mulai dari sudut kiri atas `size`.
pub fn layout(slices: &[Vec<i64>], size: (f32, f32)) -> (Vec<Circle>, Vec<Vec<Circle>>) {
    let total = slices.iter().flatten().sum::<i64>().max(1) as f32;
    let mut inner = Vec::new();
    let mut radii = Vec::new();
    for tokens in slices {
        let sizes: Vec<f32> = tokens.iter().map(|one| (*one as f32 / total).sqrt().max(LEAST)).collect();
        let mut circles = pack(&sizes, GAP, 1.0);
        let [left, top, right, bottom] = bounds(&circles);
        let (x, y) = ((left + right) / 2.0, (top + bottom) / 2.0);
        circles.iter_mut().for_each(|one| (one.x, one.y) = (one.x - x, one.y - y));
        radii.push(circles.iter().map(|one| one.away(0.0, 0.0) + one.r).fold(LEAST, f32::max) + BORDER);
        inner.push(circles);
    }
    let mut halos = pack(&radii, 2.0 * GAP, size.0 / size.1);
    let [left, top, right, bottom] = bounds(&halos);
    let largest = inner.iter().flatten().map(|one| one.r).fold(LEAST, f32::max);
    let scale = (size.0 / (right - left)).min(size.1 / (bottom - top)).min(LARGEST / largest);
    let shift = (size.0 / 2.0 - (left + right) / 2.0 * scale, size.1 / 2.0 - (top + bottom) / 2.0 * scale);
    for (halo, circles) in halos.iter_mut().zip(&mut inner) {
        *halo = Circle { x: halo.x * scale + shift.0, y: halo.y * scale + shift.1, r: halo.r * scale };
        for one in circles {
            *one = Circle { x: halo.x + one.x * scale, y: halo.y + one.y * scale, r: one.r * scale };
        }
    }
    (halos, inner)
}

/// Yang terbuka saat gelembungnya diklik.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Target {
    Project,
    Model,
    Session,
    Memory,
}

const KINDS: [(Target, &str); 4] = [
    (Target::Project, "breakdown.project"),
    (Target::Model, "breakdown.model"),
    (Target::Session, "breakdown.session"),
    (Target::Memory, "context.memories"),
];

#[derive(Clone)]
struct Item {
    /// Alamat proyek, nama model, kode sesi, atau letak berkasnya.
    name: String,
    title: String,
    tool: String,
    tokens: i64,
    /// Token seluruh rentangnya, yang menentukan tempatnya di peta.
    total: i64,
    /// Seberapa ramai pada langkah yang sedang tampil, 0 sampai 1.
    busy: f32,
    /// Alat dan nama setiap isinya. Gabungan memuat lebih dari satu.
    parts: Vec<(String, String)>,
    /// Yang isinya sama dihubungkan. Kosong berarti tidak punya pasangan.
    link: String,
    /// Jumlah yang digabung di sini. Nol berarti berdiri sendiri.
    merged: usize,
}

struct Slice {
    name: String,
    color: u32,
    tokens: i64,
    items: Vec<Item>,
}

/// Yang terlalu banyak digabung menjadi satu gelembung di akhir.
fn gathered(ui: &Ui, mut items: Vec<Item>) -> Vec<Item> {
    items.sort_by_key(|item| -item.tokens);
    if items.len() <= MOST {
        return items;
    }
    let rest = items.split_off(MOST - 1);
    let title = ui.words.fill("bubbles.merged", &[("count", &rest.len().to_string())]);
    let tokens = rest.iter().map(|item| item.tokens).sum();
    let (name, tool, link) = Default::default();
    let merged = rest.len();
    let parts = rest.into_iter().flat_map(|item| item.parts).collect();
    items.push(Item { name, title, tool, tokens, total: tokens, busy: 0.0, parts, link, merged });
    items
}

/// Kosong bila datanya belum dibaca.
fn items(ui: &Ui, state: &State, target: Target) -> Option<Vec<Item>> {
    let folder = |path: &str| match folder_name(path) {
        "" => ui.words.t("breakdown.noProject").to_owned(),
        name => name.to_owned(),
    };
    let item = |name: &str, title: String, tool: &str, tokens: i64, link: &str| Item {
        name: name.to_owned(),
        title,
        tool: tool.to_owned(),
        tokens,
        total: tokens,
        busy: 0.0,
        parts: vec![(tool.to_owned(), name.to_owned())],
        link: link.to_owned(),
        merged: 0,
    };
    let mut found: Vec<Item> = match target {
        Target::Project | Target::Model => {
            let summary = state.summary.as_ref()?;
            let is_model = target == Target::Model;
            let groups = if is_model { &summary.models } else { &summary.projects };
            let title = |name: &str| if is_model { name.to_owned() } else { folder(name) };
            let one = |group: &crate::usage::summary::Group| {
                let name = group.name.as_str();
                item(name, title(name), &group.tool, group.totals.tokens, name)
            };
            groups.iter().map(one).collect()
        }
        Target::Session => {
            let sessions = &state.context.as_ref()?.sessions;
            sessions
                .iter()
                .map(|one| item(&one.id, folder(&one.project), &one.tool, one.tokens, &one.project))
                .collect()
        }
        Target::Memory => {
            let files = &state.context.as_ref()?.files;
            files
                .iter()
                .map(|one| item(&one.path, one.name.clone(), &one.tool, one.tokens as i64, &one.project))
                .collect()
        }
    };
    found.retain(|item| item.tokens > 0);
    Some(found)
}

fn slices(ui: &Ui, items: Vec<Item>) -> Vec<Slice> {
    let mut tools: Vec<(String, i64)> = Vec::new();
    for item in &items {
        match tools.iter_mut().find(|(tool, _)| *tool == item.tool) {
            Some((_, tokens)) => *tokens += item.tokens,
            None => tools.push((item.tool.clone(), item.tokens)),
        }
    }
    tools.sort_by_key(|(_, tokens)| -tokens);
    let alone = if tools.len() > TOOLS { TOOLS - 1 } else { tools.len() };
    let slice = |name: &str, color: u32, among: &[(String, i64)]| Slice {
        name: name.to_owned(),
        color,
        tokens: among.iter().map(|(_, tokens)| tokens).sum(),
        items: {
            let belongs = |item: &&Item| among.iter().any(|(tool, _)| *tool == item.tool);
            gathered(ui, items.iter().filter(belongs).cloned().collect())
        },
    };
    let mut all: Vec<Slice> = tools[..alone]
        .iter()
        .map(|one| match one.0.as_str() {
            "" => slice(ui.words.t("context.shared"), ui.theme.edge, std::slice::from_ref(one)),
            tool => slice(tool_name(tool), tool_color(tool, ui.theme), std::slice::from_ref(one)),
        })
        .collect();
    if alone < tools.len() {
        all.push(slice(ui.words.t("overview.others"), ui.theme.edge, &tools[alone..]));
    }
    all
}

/// Token yang terkumpul sampai langkah ke-`at`, dan keramaian pada langkah itu.
fn rewind(slices: &mut [Slice], tracks: &[Track], at: usize) {
    let known: HashMap<(&str, &str), &Track> =
        tracks.iter().map(|one| ((one.tool.as_str(), one.name.as_str()), one)).collect();
    for slice in slices {
        for item in &mut slice.items {
            let parts =
                || item.parts.iter().filter_map(|(tool, name)| known.get(&(tool.as_str(), name.as_str())));
            let day = |step: usize| parts().filter_map(|one| one.tokens.get(step)).sum::<i64>();
            let steps = parts().next().map_or(0, |one| one.tokens.len());
            let most = (0..steps).map(day).max().unwrap_or(0).max(1);
            let busy = (day(at) as f32 / most as f32).sqrt();
            item.tokens = (0..=at).map(day).sum::<i64>().min(item.total);
            item.busy = busy;
        }
        slice.tokens = slice.items.iter().map(|item| item.tokens).sum();
    }
}

/// Tombol putar dan penggeser waktunya. Mengembalikan langkah yang tampil.
fn play(ui: &mut Ui, map: &mut Bubbles, replay: &Replay, area: Rect) -> Option<usize> {
    let words = ui.words;
    let last = replay.steps.len() - 1;
    let label = words.t(if map.is_playing { "bubbles.pause" } else { "bubbles.play" });
    let icon = if map.is_playing { Icon::Pause } else { Icon::Play };
    if ui.icon_button("putar peta", area.x, area.y, icon, label, label) {
        map.is_playing = !map.is_playing;
        if map.is_playing && map.step.is_none_or(|step| step >= last) {
            (map.step, map.waited) = (Some(0), 0.0);
        }
    }
    if map.is_playing {
        ui.moving = true;
        map.waited += ui.passed;
        let pause = (PLAY_SECONDS / replay.steps.len() as f32).clamp(0.05, 0.7);
        if map.waited >= pause {
            map.waited = 0.0;
            let next = map.step.unwrap_or(0) + 1;
            // Di akhir, petanya kembali menampilkan seluruh rentangnya.
            (map.step, map.is_playing) = if next > last { (None, false) } else { (Some(next), true) };
        }
    }
    let now = map.step.unwrap_or(last).min(last);
    let name = |step: usize| {
        let at = replay.steps[step];
        if replay.hourly { words.time(at) } else { words.day(at) }
    };
    let text = name(now);
    let line = Rect::new(area.x + 44.0, area.y, area.w - 44.0 - 72.0, area.h);
    let mut node = Node::new(Role::Slider, words.t("bubbles.time")).value(text.as_str());
    node.range = Some([now as f64, 0.0, last as f64]);
    let press = ui.press(id("waktu peta"), line, 6.0, node);
    let mut chosen = None;
    if press.hovered && ui.input.down {
        let share = ((ui.mouse().0 - line.x) / line.w).clamp(0.0, 1.0);
        chosen = Some((share * last as f32).round() as usize);
    }
    if press.focused {
        for (code, to) in
            [(keys::LEFT, now.saturating_sub(1)), (keys::RIGHT, now + 1), (keys::HOME, 0), (keys::END, last)]
        {
            if ui.key(code) {
                (chosen, ui.dirty) = (Some(to.min(last)), true);
            }
        }
    }
    if let Some(step) = chosen {
        (map.step, map.is_playing) = (if step == last { None } else { Some(step) }, false);
    }
    let share = ui.ease(id("letak waktu peta"), now as f32 / last as f32, 18.0);
    let bar = Rect::new(line.x, line.y + 14.0, line.w, 4.0);
    ui.fill(bar, 2.0, ui.theme.line);
    ui.fill(Rect { w: bar.w * share, ..bar }, 2.0, ui.theme.ink);
    let r = 6.0 + press.glow * 1.5;
    ui.fill(Rect::new(bar.x + bar.w * share - r, bar.y + 2.0 - r, 2.0 * r, 2.0 * r), r, ui.theme.ink);
    ui.right(&text, Rect::new(area.right() - 64.0, area.y, 64.0, area.h), SMALL_STRONG, ui.theme.ink);
    map.step
}

/// Isi dialognya. Mengembalikan sisi bawahnya.
pub fn draw(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let kinds = KINDS.map(|(_, key)| words.t(key).to_owned());
    let by = words.t("bubbles.by");
    if let Some(index) = ui.segmented("isi gelembung", by, x, y, &kinds, Some(state.bubbles.kind)) {
        (state.bubbles.kind, state.bubbles.pinned) = (index, None);
        (state.bubbles.step, state.bubbles.is_playing) = (None, false);
    }
    let target = KINDS[state.bubbles.kind].0;
    let is_timed = matches!(target, Target::Project | Target::Model);
    let player = if is_timed { 40.0 } else { 0.0 };
    let high = (ui.size.1 * 0.88 - 222.0).clamp(300.0, 560.0) - player;
    let room = Rect::new(x, y + 48.0, w, high);
    let Some(items) = items(ui, state, target) else {
        list_skeleton(ui, room, 5, false);
        return room.bottom();
    };
    if items.is_empty() {
        return empty_state(ui, room, Cat::Curious, words.t("bubbles.empty"), "", &[], true).0;
    }
    let mut slices = slices(ui, items);
    let replay = if is_timed { state.current_replay().filter(|replay| replay.steps.len() > 1) } else { None };
    if let Some(replay) = &replay {
        let at = play(ui, &mut state.bubbles, replay, Rect::new(x, room.bottom() + 8.0, w, 32.0));
        if let Some(at) = at {
            let tracks = if target == Target::Model { &replay.models } else { &replay.projects };
            rewind(&mut slices, tracks, at);
        }
    }
    let total: i64 = slices.iter().map(|slice| slice.tokens).sum();
    let tokens = words.fill("context.tokens", &[("tokens", &words.compact(total))]);
    // Sesi dan memori tidak mengikuti rentang tanggal.
    let note = match target {
        _ if !is_timed => tokens,
        _ => match replay.as_ref().and_then(|replay| replay.steps.get(state.bubbles.step?)) {
            Some(at) => format!("{tokens} · {}", words.fill("bubbles.until", &[("day", &words.day(*at))])),
            None => format!("{tokens} · {}", period(words, state)),
        },
    };
    let line = Rect::new(x, y, w, 32.0);
    ui.right(&note, line, BODY, ui.theme.muted);
    ui.status("jumlah peta", &note, line);

    let mut picked = state.bubbles.pinned.filter(|index| *index < slices.len());
    let (mut left, top) = (x, room.bottom() + 12.0 + player);
    for (index, slice) in slices.iter().enumerate() {
        let share = words.percent(slice.tokens as f64 / total.max(1) as f64);
        let (name, count) = (ui.width(&slice.name, SMALL).ceil(), ui.width(&share, SMALL_STRONG).ceil());
        let chip = Rect::new(left, top, name + count + 40.0, 28.0);
        left = chip.right() + 4.0;
        let node = Node::new(Role::Button, format!("{}, {share}", slice.name));
        let press = ui.press(id(("alat peta", index)), chip, 6.0, node);
        let is_pinned = state.bubbles.pinned == Some(index);
        ui.wash(chip, 6.0, ui.theme.sunken, if is_pinned { 1.0 } else { press.glow });
        ui.fill(Rect::new(chip.x + 10.0, chip.y + 11.0, 6.0, 6.0), 3.0, slice.color);
        ui.left(&slice.name, Rect::new(chip.x + 22.0, chip.y, name + 1.0, 28.0), SMALL, ui.theme.ink);
        let place = Rect::new(chip.x + 28.0 + name, chip.y, count + 1.0, 28.0);
        ui.left(&share, place, SMALL_STRONG, ui.theme.muted);
        if press.hovered || press.focused && ui.focus_visible {
            picked = Some(index);
        }
        if press.clicked {
            state.bubbles.pinned = if is_pinned { None } else { Some(index) };
        }
    }
    let time = ui.scene(id("peta gelembung"), state.bubbles.kind);
    if let Some(item) = map(ui, &mut state.bubbles, &slices, picked, room, time) {
        open(state, target, item);
    }
    top + 28.0
}

fn open(state: &mut State, target: Target, item: Item) {
    state.open(None);
    match target {
        Target::Project => open_project(state, item.name, item.tool),
        Target::Model => {
            state.show_view(View::Tokens);
            state.tool = Some(item.tool);
            state.show_model(Some(item.name));
        }
        Target::Session => state.show_session(item.name, item.tool),
        Target::Memory => {
            // Daftarnya disaring ke nama itu, supaya barisnya langsung terlihat.
            (state.memory_kind, state.memory_query) = (0, item.title.clone());
            state.send(Command::SearchMemory(item.title));
            if state.memory_open.as_ref().is_none_or(|(path, _)| *path != item.name) {
                state.toggle_memory(&item.name);
            }
        }
    }
}

struct Bubble {
    key: Id,
    slice: usize,
    home: Circle,
    item: Item,
}

impl Bubble {
    /// Pekerjaan yang sama, dikerjakan alat lain.
    fn is_linked(&self, other: &Self) -> bool {
        !self.item.link.is_empty() && self.item.link == other.item.link && self.key != other.key
    }
}

fn is_same(bubbles: &[Bubble], a: usize, b: usize) -> bool {
    a == b || bubbles[a].is_linked(&bubbles[b])
}

/// Pasangan yang diberi garis: hanya gelembung terbesar dari tiap alat, supaya garisnya tidak menjadi kusut.
fn links(bubbles: &[Bubble]) -> Vec<(usize, usize)> {
    let mut largest: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut found = Vec::new();
    for (index, one) in bubbles.iter().enumerate().filter(|(_, one)| !one.item.link.is_empty()) {
        let same = largest.entry(&one.item.link).or_default();
        if same.iter().all(|other| bubbles[*other].slice != one.slice) {
            found.extend(same.iter().map(|other| (*other, index)));
            same.push(index);
        }
    }
    found
}

/// Menggerakkan semua gelembung ke tempatnya. Yang digenggam menarik kelompok dan pasangannya.
fn advance(ui: &mut Ui, map: &mut Bubbles, bubbles: &[Bubble], hand: Option<(f32, f32)>) {
    let held = map.grab.and_then(|grab| {
        let at = bubbles.iter().position(|one| one.key == grab.key)?;
        let (x, y) = hand?;
        Some((at, (x + grab.offset.0, y + grab.offset.1)))
    });
    let (still, passed) = (ui.still, ui.passed.min(0.05));
    for (index, one) in bubbles.iter().enumerate() {
        let body = map.bodies.entry(one.key).or_insert([one.home.x, one.home.y, 0.0, 0.0]);
        if let Some((_, to)) = held.filter(|(at, _)| *at == index) {
            *body = [to.0, to.1, 0.0, 0.0];
            continue;
        }
        let pull = held.map_or((0.0, 0.0), |(at, to)| {
            let other = &bubbles[at];
            let part = match other.slice == one.slice {
                _ if other.is_linked(one) => 0.4,
                true => 0.14,
                false => 0.0,
            };
            ((to.0 - other.home.x) * part, (to.1 - other.home.y) * part)
        });
        let goal = (one.home.x + pull.0, one.home.y + pull.1);
        // Langkahnya dipecah supaya pegasnya tetap tenang saat gambarnya tersendat.
        for _ in 0..4 {
            let step = passed / 4.0;
            let slowed = (-SPRING.1 * step).exp();
            body[2] = (body[2] + (goal.0 - body[0]) * SPRING.0 * step) * slowed;
            body[3] = (body[3] + (goal.1 - body[1]) * SPRING.0 * step) * slowed;
            (body[0], body[1]) = (body[0] + body[2] * step, body[1] + body[3] * step);
        }
        let is_near = (body[0] - goal.0).hypot(body[1] - goal.1) < 0.1 && body[2].hypot(body[3]) < 2.0;
        if is_near || still {
            *body = [goal.0, goal.1, 0.0, 0.0];
        } else {
            ui.moving = true;
        }
    }
    let Some((held, _)) = held else { return };
    ui.moving = true;
    // Selama ada yang digeser, semuanya saling mendorong.
    for a in 0..bubbles.len() {
        for b in a + 1..bubbles.len() {
            let (one, two) = (map.bodies[&bubbles[a].key], map.bodies[&bubbles[b].key]);
            let (dx, dy) = (two[0] - one[0], two[1] - one[1]);
            let far = dx.hypot(dy).max(0.01);
            let inside = bubbles[a].home.r + bubbles[b].home.r + 2.0 - far;
            if inside <= 0.0 {
                continue;
            }
            let share = if a == held {
                0.0
            } else if b == held {
                1.0
            } else {
                0.5
            };
            for (key, part) in [(bubbles[a].key, -share), (bubbles[b].key, 1.0 - share)] {
                let body = map.bodies.get_mut(&key).unwrap();
                body[0] += dx / far * inside * part;
                body[1] += dy / far * inside * part;
            }
        }
    }
}

/// Mengembalikan isi gelembung yang diklik.
fn map(
    ui: &mut Ui,
    map: &mut Bubbles,
    slices: &[Slice],
    picked: Option<usize>,
    area: Rect,
    time: f64,
) -> Option<Item> {
    let tokens: Vec<Vec<i64>> =
        slices.iter().map(|slice| slice.items.iter().map(|one| one.total).collect()).collect();
    // Sisi atasnya disisakan untuk nama alat.
    let room = Rect::new(area.x + 16.0, area.y + 14.0, area.w - 32.0, area.h - 28.0);
    let (halos, homes) = layout(&tokens, (room.w, room.h));
    let mut bubbles = Vec::new();
    for (slice, homes) in homes.into_iter().enumerate() {
        for (item, home) in slices[slice].items.iter().zip(homes) {
            let key = id(("gelembung", map.kind, slice, &item.tool, &item.name, item.merged));
            bubbles.push(Bubble { key, slice, home, item: item.clone() });
        }
    }
    map.bodies.retain(|key, _| bubbles.iter().any(|one| one.key == *key));

    // Alat yang disorot didekati, dan yang lain menyingkir.
    let halo = picked.filter(|_| slices.len() > 1).map(|index| halos[index]);
    let whole = (room.w / 2.0, room.h / 2.0);
    let focus = halo.map_or(whole, |halo| (halo.x, halo.y));
    let near = halo.map_or(1.0, |halo| (room.w.min(room.h) / (2.0 * halo.r)).clamp(1.0, 2.2));
    let zoom = ui.ease(id("dekat peta"), near, 7.0);
    let from = (ui.ease(id("peta x"), focus.0, 7.0), ui.ease(id("peta y"), focus.1, 7.0));
    let middle = (room.x + whole.0, room.y + whole.1);
    let place = |x: f32, y: f32| (middle.0 + (x - from.0) * zoom, middle.1 + (y - from.1) * zoom);

    let over = ui.over(area);
    let mouse = ui.mouse();
    let hand = ((mouse.0 - middle.0) / zoom + from.0, (mouse.1 - middle.1) / zoom + from.1);
    advance(ui, map, &bubbles, ui.input.mouse.map(|_| hand));
    let seats: Vec<Circle> = bubbles
        .iter()
        .map(|one| {
            let [x, y, ..] = map.bodies[&one.key];
            // Luasnya mengikuti token sampai langkah yang sedang tampil.
            let grown = (one.item.tokens as f32 / one.item.total.max(1) as f32).sqrt();
            let grown = ui.ease(id((one.key, "tumbuh")), grown, 12.0);
            Circle { x, y, r: one.home.r * grown }
        })
        .collect();
    let under = || seats.iter().position(|one| over && one.away(hand.0, hand.1) < one.r.max(5.0 / zoom));
    let mut hovered = under();
    let mut clicked = None;
    if let Some(index) = hovered.filter(|_| ui.input.pressed) {
        let offset = (seats[index].x - hand.0, seats[index].y - hand.1);
        map.grab = Some(Grab { key: bubbles[index].key, from: mouse, offset, moved: false });
    }
    if let Some(grab) = &mut map.grab {
        hovered = bubbles.iter().position(|one| one.key == grab.key);
        grab.moved |= (mouse.0 - grab.from.0).hypot(mouse.1 - grab.from.1) >= CLICK;
        if ui.input.released && !grab.moved {
            clicked = hovered;
        }
        if hovered.is_none() || ui.input.mouse.is_none() || !ui.input.down {
            map.grab = None;
            ui.moving = true;
        }
    }
    ui.hand |= hovered.is_some();

    let strengths: Vec<f32> = (0..slices.len())
        .map(|index| {
            let goal = if picked.is_none_or(|one| one == index) { 1.0 } else { 0.28 };
            ui.ease(id(("redup peta", index)), goal, 10.0)
        })
        .collect();
    let links = links(&bubbles);
    let is_lit =
        |index: usize| hovered.is_none_or(|one| one == index || bubbles[one].is_linked(&bubbles[index]));
    ui.clipped(area, |ui| {
        for (index, halo) in halos.iter().enumerate() {
            let (x, y) = place(halo.x, halo.y);
            let r = halo.r * zoom * ui.entered(time, 2);
            let ring = Rect::new(x - r, y - r, 2.0 * r, 2.0 * r);
            ui.wash(ring, r, slices[index].color, 0.05 * strengths[index]);
            ui.faded(0.3 * strengths[index], |ui| ui.stroke(ring, r, slices[index].color));
        }
        for (a, b) in links {
            let shown = ui.entered(time, 6);
            let is_near = hovered.is_some_and(|one| is_same(&bubbles, one, a));
            let strong = if is_near {
                1.0
            } else if hovered.is_some() {
                0.15
            } else {
                0.55
            };
            let color = if is_near { ui.theme.ink } else { ui.theme.muted };
            let ends = between(seats[a], seats[b]).map(|(x, y)| place(x, y));
            ui.faded(strong * shown, |ui| ui.line(&ends, if is_near { 2.0 } else { 1.2 }, color));
        }
        for (index, bubble) in bubbles.iter().enumerate() {
            let (x, y) = place(seats[index].x, seats[index].y);
            let glow = if hovered == Some(index) { 1.0 } else { 0.0 };
            let glow = ui.ease(id((bubble.key, "sorot")), glow, 16.0);
            if seats[index].r < 0.2 {
                continue;
            }
            let r = seats[index].r * zoom * ui.entered(time, index % 8) + 1.5 * glow;
            let goal = if is_lit(index) { 1.0 } else { 0.3 };
            let lit = ui.ease(id((bubble.key, "redup")), goal, 14.0) * strengths[bubble.slice];
            let (disc, color) = (Rect::new(x - r, y - r, 2.0 * r, 2.0 * r), slices[bubble.slice].color);
            ui.fill(disc, r, ui.theme.raised);
            let busy = ui.ease(id((bubble.key, "ramai")), bubble.item.busy, 14.0);
            ui.wash(disc, r, color, (0.26 + 0.18 * glow + 0.5 * busy) * lit);
            ui.faded(lit, |ui| {
                ui.stroke(disc, r, color);
                caption(ui, bubble, (x, y, r));
            });
        }
        fade_edges(ui, area, zoom);
        for (index, slice) in slices.iter().enumerate() {
            let halo = halos[index];
            // Kelompok kecil cukup dikenali dari warnanya, supaya namanya tidak menutupi tetangganya.
            let is_named = picked.map_or(halo.r * zoom > 52.0, |one| one == index);
            let shown = if is_named && hovered.is_none() { 1.0 } else { 0.0 };
            let shown = ui.ease(id(("nama kelompok", index)), shown, 14.0) * ui.entered(time, 4);
            let (x, y) = place(halo.x, halo.y - halo.r);
            label(ui, (&slice.name, slice.tokens, slice.color), x, y, shown, area);
        }
    });
    if let Some(one) = hovered.map(|index| &bubbles[index]) {
        let mut others: Vec<&str> = Vec::new();
        for two in bubbles.iter().filter(|two| one.is_linked(two) && two.slice != one.slice) {
            let tool = slices[two.slice].name.as_str();
            if !others.contains(&tool) {
                others.push(tool);
            }
        }
        let mut text = one.item.title.clone();
        if !others.is_empty() {
            let tools = others.join(", ");
            text = ui.words.fill("bubbles.alsoIn", &[("name", &text), ("tools", &tools)]);
        }
        let seat = seats[bubbles.iter().position(|two| two.key == one.key)?];
        let (x, y) = place(seat.x, seat.y - seat.r);
        label(ui, (&text, one.item.tokens, slices[one.slice].color), x, y - 16.0, 1.0, area);
    }
    clicked.map(|index| bubbles.swap_remove(index).item).filter(|item| item.merged == 0)
}

/// Saat didekati, gelembung di tepi memudar ke warna kartunya, bukan terpotong.
fn fade_edges(ui: &mut Ui, area: Rect, zoom: f32) {
    if zoom <= 1.01 {
        return;
    }
    let color = ui.theme.raised;
    for index in 0..EDGE {
        let (at, shown) = (index as f32 * 2.0, (1.0 - index as f32 / EDGE as f32).powi(2));
        ui.wash(Rect { x: area.x + at, w: 2.0, ..area }, 0.0, color, shown);
        ui.wash(Rect { x: area.right() - at - 2.0, w: 2.0, ..area }, 0.0, color, shown);
        ui.wash(Rect { y: area.y + at, h: 2.0, ..area }, 0.0, color, shown);
    }
}

/// Garis dari tepi ke tepi, bukan dari pusat ke pusat.
fn between(a: Circle, b: Circle) -> [(f32, f32); 2] {
    let far = a.away(b.x, b.y).max(0.01);
    let (x, y) = ((b.x - a.x) / far, (b.y - a.y) / far);
    [(a.x + x * a.r, a.y + y * a.r), (b.x - x * b.r, b.y - y * b.r)]
}

/// Nama dan token di dalam gelembung yang cukup besar.
fn caption(ui: &mut Ui, bubble: &Bubble, (x, y, r): (f32, f32, f32)) {
    if r < 24.0 {
        return;
    }
    let ink = ui.theme.ink;
    let line = |top: f32, wide: f32| Rect::new(x - wide / 2.0, y + top, wide, 16.0);
    let title = &bubble.item.title;
    let is_tall = r >= 32.0;
    ui.text(title, line(if is_tall { -16.0 } else { -8.0 }, r * 1.7), SMALL_STRONG, ink, Align::Center);
    if is_tall {
        let tokens = ui.words.compact(bubble.item.tokens);
        ui.text(&tokens, line(1.0, r * 1.6), SMALL, ui.theme.muted, Align::Center);
    }
}

fn label(ui: &mut Ui, what: (&str, i64, u32), x: f32, y: f32, shown: f32, area: Rect) {
    let (title, tokens, color) = what;
    if shown <= 0.0 {
        return;
    }
    let tokens = ui.words.compact(tokens);
    let count = ui.width(&tokens, SMALL_STRONG).ceil();
    let name = ui.width(title, SMALL).ceil().min(area.w - count - 60.0);
    let wide = name + count + 36.0;
    let left = (x - wide / 2.0).clamp(area.x + 8.0, area.right() - wide - 12.0);
    let pill = Rect::new(left, (y - 12.0).max(area.y + 2.0), wide, 24.0);
    ui.faded(shown, |ui| {
        ui.fill(pill, 6.0, ui.theme.raised);
        ui.stroke(pill, 6.0, ui.theme.line);
        ui.fill(Rect::new(left + 9.0, pill.y + 9.0, 6.0, 6.0), 3.0, color);
        ui.left(title, Rect::new(left + 20.0, pill.y, name + 1.0, 24.0), SMALL, ui.theme.muted);
        let place = Rect::new(left + 26.0 + name, pill.y, count + 1.0, 24.0);
        ui.left(&tokens, place, SMALL_STRONG, ui.theme.ink);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubbles_never_overlap_and_their_areas_follow_the_tokens() {
        let many: Vec<i64> = (1..=20).map(|one| one * one * 1_000).rev().collect();
        for slices in [vec![vec![5]], vec![many, vec![900_000, 40_000, 3], vec![80_000], vec![1]]] {
            let (halos, inner) = layout(&slices, (520.0, 240.0));
            let all: Vec<Circle> = inner.iter().flatten().copied().collect();
            for group in [&halos, &all] {
                for (index, a) in group.iter().enumerate() {
                    assert!(a.x - a.r > -0.1 && a.x + a.r < 520.1 && a.y - a.r > -0.1 && a.y + a.r < 240.1);
                    let is_apart = |b: &Circle| a.away(b.x, b.y) > a.r + b.r;
                    assert!(group[index + 1..].iter().all(is_apart), "bertumpuk: {a:?}");
                }
            }
            for (halo, circles) in halos.iter().zip(&inner) {
                assert!(circles.iter().all(|one| halo.away(one.x, one.y) + one.r < halo.r));
            }
            if let [_, second, third, _] = inner.as_slice() {
                let ratio = (second[0].r / third[0].r).powi(2);
                assert!((ratio - 900.0 / 80.0).abs() < 0.01, "{ratio}");
            }
        }
    }

    #[test]
    fn lines_join_only_the_largest_bubble_of_each_tool() {
        let bubble = |slice, link: &str| Bubble {
            key: 0,
            slice,
            home: Circle::default(),
            item: Item {
                name: String::new(),
                title: String::new(),
                tool: String::new(),
                tokens: 1,
                total: 1,
                busy: 0.0,
                parts: Vec::new(),
                link: link.into(),
                merged: 0,
            },
        };
        let all =
            [bubble(0, "a"), bubble(0, "a"), bubble(0, ""), bubble(1, "a"), bubble(1, ""), bubble(2, "a")];
        assert_eq!(links(&all), [(0, 3), (0, 5), (3, 5)]);
    }
}
