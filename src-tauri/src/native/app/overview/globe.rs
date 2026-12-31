//! Bola titik. Tokki tidak mengenal lokasi, jadi letaknya tidak berarti: satu gugus adalah satu alat,
//! dan jumlah titiknya sebanding dengan tokennya. Hitungannya sama dengan `src/lib/globe.ts`.

use std::f32::consts::{PI, TAU};

use super::super::super::canvas::Rect;
use super::super::super::theme::{SMALL, SMALL_STRONG};
use super::super::super::ui::{Ui, id};
use super::super::super::words::folder_name;
use super::super::model::Globe;
use super::share::{Project, Slice, strength};

/// Titik untuk seluruh token.
const DOTS: f32 = 300.0;
/// Proyek terbesar tiap alat yang mendapat kelompok titiknya sendiri.
const PROJECTS: usize = 24;
const GOLDEN: f32 = 2.399_963;
/// Lintang pusat gugus dan kemiringan bolanya ke arah pengamat, dalam radian.
const LATITUDE: f32 = 0.72;
const TILT: f32 = 0.34;
/// Jarak bujur antargugus terbesar.
const APART: f32 = 1.4;
/// Jarak kursor terjauh ke titik yang ditunjuknya.
const REACH: f32 = 12.0;
/// Geseran yang lebih pendek dari ini tetap dianggap klik.
const CLICK: f32 = 4.0;

pub struct Dot {
    slice: usize,
    /// Urutan proyeknya di dalam alat itu.
    order: usize,
    latitude: f32,
    longitude: f32,
    size: f32,
}

/// Acak yang selalu sama untuk masukan yang sama, 0 sampai 1.
fn noise(seed: usize) -> f32 {
    ((seed as f32 * 12.9898).sin() * 43_758.547).fract().abs()
}

fn apart(count: usize) -> f32 {
    (TAU / count.max(1) as f32).min(APART)
}

pub fn dots(slices: &[Vec<i64>]) -> Vec<Dot> {
    let total: i64 = slices.iter().flatten().sum();
    let mut found = Vec::new();
    for (slice, projects) in slices.iter().enumerate() {
        let shown = projects.len().min(PROJECTS);
        for (order, tokens) in projects.iter().take(PROJECTS).enumerate() {
            let share = *tokens as f32 / total.max(1) as f32;
            let count = ((share * DOTS).round() as usize).max(1);
            // Proyek terbesar di tengah, yang lain mengelilinginya.
            let away = 0.34 * (order as f32 / shown as f32).sqrt();
            let turn = order as f32 * GOLDEN + slice as f32;
            let spread = 0.07 + 0.36 * share.sqrt();
            for index in 0..count {
                let seed = slice * 7919 + order * 613 + index * 3 + 1;
                let far = spread * ((index as f32 + 0.5) / count as f32).sqrt() * (0.6 + 0.8 * noise(seed));
                let angle = index as f32 * GOLDEN + noise(seed + 1);
                let up = away * turn.sin() + far * angle.sin();
                let side = away * turn.cos() + far * angle.cos();
                found.push(Dot {
                    slice,
                    order,
                    latitude: LATITUDE + up,
                    // Garis bujur merapat ke arah kutub, jadi lebarnya dikembalikan.
                    longitude: slice as f32 * apart(slices.len()) + side / LATITUDE.cos(),
                    size: 1.2 + 3.0 * noise(seed + 2).powi(3),
                });
            }
        }
    }
    found
}

/// Letak di layar dari -1 sampai 1, dan kedalamannya: positif berarti menghadap pengamat.
fn project(latitude: f32, longitude: f32) -> (f32, f32, f32) {
    let (up, flat) = latitude.sin_cos();
    let (x, z) = (flat * longitude.sin(), flat * longitude.cos());
    let (sin, cos) = TILT.sin_cos();
    (x, up * cos - z * sin, up * sin + z * cos)
}

/// Putaran terdekat dari `now` yang menampilkan bujur `goal` di tengah.
fn nearest_turn(now: f32, goal: f32) -> f32 {
    goal + ((now - goal) / TAU).round() * TAU
}

/// Menggeser bola dengan kursor. Mengembalikan benar bila baru saja diklik, bukan digeser.
fn grab(ui: &mut Ui, globe: &mut Globe, turn: f32, radius: f32, ball: Rect) -> bool {
    let (x, y) = ui.mouse();
    let (dx, dy) = (x - ball.x - radius, y - ball.y - radius);
    let over = ui.over(ball) && dx * dx + dy * dy < radius * radius;
    if over && ui.input.pressed {
        globe.grab = Some((x, turn));
    }
    ui.hand |= over;
    let mut clicked = false;
    if let Some((from, start)) = globe.grab {
        let moved = x - from;
        let held = ui.input.mouse.is_some() && ui.input.down;
        if held && (moved.abs() >= CLICK || globe.turn.is_some()) {
            globe.turn = Some(start - moved / (radius * LATITUDE.cos()));
        }
        clicked = ui.input.released && over && moved.abs() < CLICK;
        if !held {
            globe.grab = None;
        }
    }
    // Dibiarkan di tempatnya selama kursor masih di bola, lalu kembali mengikuti sorotan.
    if globe.grab.is_none() && !over {
        globe.turn = None;
    }
    clicked
}

/// Mengembalikan proyek yang titiknya diklik.
pub fn draw(
    ui: &mut Ui,
    globe: &mut Globe,
    slices: &[Slice],
    picked: Option<usize>,
    area: Rect,
    time: f64,
) -> Option<Project> {
    let radius = (area.w * 0.48).min(area.h * 0.86);
    let (cx, cy) = (area.x + area.w * 0.5, area.y + 16.0 + radius);
    let step = apart(slices.len());
    // Tanpa sorotan, dua alat terbesar terlihat bersama.
    let rest = if slices.len() > 1 { step / 2.0 } else { 0.0 };
    let key = id("putaran bola");
    let now = ui.remembered(key, rest);
    let ball = Rect::new(cx - radius, cy - radius, 2.0 * radius, 2.0 * radius);
    let clicked = ui.clipped(area, |ui| grab(ui, globe, now, radius, ball));
    let goal = nearest_turn(now, picked.map_or(rest, |index| index as f32 * step));
    // Selama digeser, bolanya menempel pada kursor.
    let (goal, speed) = globe.turn.map_or((goal, 4.5), |turn| (turn, 40.0));
    let turn = ui.ease_from(key, rest - 0.9, goal, speed);
    let opened = ui.entered(time, 3);
    let place = |latitude: f32, longitude: f32| {
        let (x, y, z) = project(latitude, longitude - turn);
        (cx + x * radius, cy - y * radius, z)
    };
    let strengths: Vec<f32> = (0..slices.len()).map(|index| strength(ui, index, picked)).collect();
    ui.clipped(area, |ui| {
        ui.wash(ball, radius, ui.theme.sunken, 0.5);
        ui.stroke(ball, radius, ui.theme.line);
        grid(ui, &place);
        let tokens = |slice: &Slice| slice.projects.iter().map(|project| project.tokens).collect();
        let points: Vec<(Dot, (f32, f32, f32))> = dots(&slices.iter().map(tokens).collect::<Vec<_>>())
            .into_iter()
            .map(|dot| {
                let at = place(dot.latitude, dot.longitude);
                (dot, at)
            })
            .collect();
        let mouse = ui.mouse();
        let away = |(x, y, _): (f32, f32, f32)| (x - mouse.0).hypot(y - mouse.1);
        let pointed = points
            .iter()
            .filter(|(_, at)| at.2 > 0.1 && away(*at) < REACH && globe.grab.is_none() && ui.over(area))
            .min_by(|a, b| away(a.1).total_cmp(&away(b.1)))
            .map(|(dot, _)| (dot.slice, dot.order));
        for (dot, (x, y, z)) in points {
            let same = pointed.is_none_or(|one| one == (dot.slice, dot.order));
            let shown = (z * 3.0).clamp(0.0, 1.0) * if same { strengths[dot.slice] } else { 0.28 };
            if shown > 0.0 {
                let size = dot.size * opened * (0.6 + 0.4 * z);
                let area = Rect::new(x - size, y - size, 2.0 * size, 2.0 * size);
                ui.wash(area, size, slices[dot.slice].color, shown);
            }
        }
        for (index, slice) in slices.iter().enumerate() {
            let (x, y, z) = place(LATITUDE + 0.42, index as f32 * step);
            let shown = ((z - 0.35) * 4.0).clamp(0.0, 1.0) * opened;
            let shown = if picked.is_none_or(|one| one == index) { shown } else { 0.0 };
            let shown = if pointed.is_some() { 0.0 } else { shown };
            label(ui, (&slice.name, slice.tokens, slice.color), x, y, shown, area);
        }
        let (slice, order) = pointed?;
        let project = &slices[slice].projects[order];
        let folder = folder_name(&project.path);
        let name = if folder.is_empty() { ui.words.t("breakdown.noProject") } else { folder };
        label(ui, (name, project.tokens, slices[slice].color), mouse.0, mouse.1 - 24.0, 1.0, area);
        clicked.then(|| project.clone())
    })
}

/// Jaring titik tipis yang memperlihatkan bentuk dan putarannya.
fn grid(ui: &mut Ui, place: &impl Fn(f32, f32) -> (f32, f32, f32)) {
    for row in -9..20 {
        let latitude = row as f32 * 0.075;
        let count = (latitude.cos() * 84.0).round().max(1.0);
        for column in 0..count as usize {
            let (x, y, z) = place(latitude, column as f32 * 2.0 * PI / count);
            if z > 0.0 {
                ui.wash(Rect::new(x - 0.6, y - 0.6, 1.2, 1.2), 0.6, ui.theme.edge, 0.8 * z);
            }
        }
    }
}

fn label(ui: &mut Ui, what: (&str, i64, u32), x: f32, y: f32, shown: f32, area: Rect) {
    let (title, tokens, color) = what;
    if shown <= 0.0 {
        return;
    }
    let tokens = ui.words.compact(tokens);
    let (name, count) = (ui.width(title, SMALL).ceil(), ui.width(&tokens, SMALL_STRONG).ceil());
    let wide = name + count + 36.0;
    let left = (x - wide / 2.0).clamp(area.x + 8.0, area.right() - wide - 12.0);
    let pill = Rect::new(left, (y - 12.0).max(area.y + 10.0), wide, 24.0);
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
    fn a_bigger_tool_gets_more_dots_and_the_smallest_is_still_there() {
        let all = dots(&[vec![700, 200], vec![99], vec![1]]);
        let count = |slice| all.iter().filter(|dot| dot.slice == slice).count();
        assert_eq!((count(0), count(1), count(2)), (270, 30, 1));
    }

    #[test]
    fn the_ball_takes_the_short_way_round_and_faces_the_tool() {
        assert!((nearest_turn(0.1, 6.0) - (6.0 - TAU)).abs() < 1e-4);
        let (x, _, depth) = project(LATITUDE, 0.0);
        assert!(x.abs() < 1e-6 && depth > 0.9);
        assert!(project(LATITUDE, PI).2 < 0.0);
    }
}
