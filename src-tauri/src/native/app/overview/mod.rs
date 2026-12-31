//! Tab Ringkasan: angka utama, porsi tiap alat dan model, grafik batang, hal yang menunggu, sesi, anggaran, dan
//! laporan mingguan.

mod bars;
mod budget;
mod calendar;
mod figures;
mod globe;
mod models;
pub mod report;
mod sessions;
mod share;
mod waiting;

pub use sessions::open_project;

use super::super::canvas::Rect;
use super::super::theme::SMALL;
use super::super::ui::{Ui, id};
use super::super::words::Words;
use super::model::State;
use super::usage::scene_key;
use crate::usage::range;
use crate::usage::summary::Summary;

const GAP: f32 = 12.0;
const PADDING: f32 = 20.0;
const RADIUS: f32 = 12.0;

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, area: Rect) -> f32 {
    let time = ui.scene(id("ringkasan"), scene_key(summary, false));
    let top = Rect { h: figures::HEIGHT, ..area };
    ui.rise(time, 0, |ui| figures::draw(ui, summary, top, time));
    let hero = Rect::new(area.x, top.bottom() + GAP, area.w, share::HEIGHT);
    ui.rise(time, 2, |ui| share::draw(ui, state, summary, hero, time));
    let y = hero.bottom() + GAP;
    let left = ((area.w - GAP) * 0.61).round();
    let chart = Rect::new(area.x, y, left, bars::HEIGHT);
    ui.rise(time, 4, |ui| bars::draw(ui, state, summary, chart, time));
    let list = Rect::new(chart.right() + GAP, y, area.w - left - GAP, bars::HEIGHT);
    ui.rise(time, 5, |ui| waiting::draw(ui, state, summary, list));
    let used = Rect::new(area.x, chart.bottom() + GAP, area.w, models::height(state, summary));
    ui.rise(time, 6, |ui| models::draw(ui, state, summary, used, time));
    let y = used.bottom() + GAP;
    let line = Rect::new(area.x, y, left, sessions::HEIGHT);
    ui.rise(time, 6, |ui| sessions::draw(ui, state, summary, line, time));
    let budget = Rect::new(list.x, y, list.w, sessions::HEIGHT);
    ui.rise(time, 7, |ui| budget::draw(ui, state, budget));
    let year = Rect::new(area.x, line.bottom() + GAP, area.w, calendar::height(area.w));
    ui.rise(time, 7, |ui| calendar::draw(ui, state, year, time));
    let weekly = Rect::new(area.x, year.bottom() + GAP, area.w, report::HEIGHT);
    ui.rise(time, 7, |ui| report::draw(ui, state, weekly, time));
    weekly.bottom()
}

fn card(ui: &mut Ui, area: Rect) {
    ui.fill(area, RADIUS, ui.theme.raised);
    ui.stroke(area, RADIUS, ui.theme.line);
}

/// Judul kartu dengan satu baris keterangan di bawahnya.
fn title(ui: &mut Ui, text: &str, hint: &str, area: Rect, width: f32) {
    let (x, y) = (area.x + PADDING, area.y + 16.0);
    ui.heading(text, x, y, width);
    ui.paragraph(hint, x, y + 24.0, width, SMALL, ui.theme.muted);
}

/// Rentang yang sedang tampil, misalnya `30 hari` atau nama harinya.
pub fn period(words: Words, state: &State) -> String {
    match state.day {
        Some(day) => words.weekday(range::midnight(day)),
        None => words.t(&format!("range.{}", state.days)).to_owned(),
    }
}
