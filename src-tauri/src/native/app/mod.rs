//! Jendela utama native di Windows. Setiap tab hanya membaca `State` dan menitipkan `Command`,
//! jadi seluruh antarmuka bisa diuji tanpa jendela, database, atau internet.

pub mod access;
mod accounts;
mod breakdown;
mod bubbles;
mod chart;
mod compare;
mod connect;
mod context;
mod dialogs;
pub mod header;
mod insights;
pub mod limit_math;
mod limits;
pub mod mascot_image;
pub mod model;
mod overview;
pub mod parts;
mod prices;
mod project_budget;
mod reminders;
mod session;
mod settings;
#[cfg(test)]
mod tests;
mod usage;
pub mod window;
mod work;

use model::{Command, Dialog, State, View};

use super::canvas::Rect;
use super::ui::{Ui, keys};

const FOOTER: f32 = 36.0;
/// Lebar isi terbesar, supaya barisnya tetap nyaman dibaca di layar lebar.
const WIDEST: f32 = 1280.0;

/// Menggambar seluruh jendela dan mengerjakan masukannya.
pub fn draw(ui: &mut Ui, state: &mut State) {
    let theme = ui.theme;
    ui.canvas.flood(theme.bg);
    let top = header::draw(ui, state);
    let view = Rect::new(0.0, top, ui.size.0, ui.size.1 - top - FOOTER);
    if state.in_settings() {
        settings::page(ui, state, view);
        header::footer(ui, state, Rect::new(0.0, ui.size.1 - FOOTER, ui.size.0, FOOTER));
        dialogs::draw(ui, state);
        shortcuts(ui, state);
        return;
    }
    ui.scroll(("halaman", state.scroll_key()), view, |ui, area| {
        let wide = area.w.min(WIDEST);
        let inner = Rect::new(area.x + (area.w - wide) / 2.0 + 32.0, area.y + 20.0, wide - 64.0, area.h);
        let bottom = match state.view {
            View::Overview | View::Tokens | View::Cost => usage::draw(ui, state, inner),
            View::Limits => limits::draw(ui, state, inner),
            View::Connections => accounts::draw(ui, state, inner),
            View::Context => context::draw(ui, state, inner),
        };
        bottom - area.y + 28.0
    });
    header::footer(ui, state, Rect::new(0.0, ui.size.1 - FOOTER, ui.size.0, FOOTER));
    dialogs::draw(ui, state);
    shortcuts(ui, state);
}

/// Pintasan satu tombol. Tidak berlaku saat mengetik atau saat ada dialog.
fn shortcuts(ui: &mut Ui, state: &mut State) {
    let palette = ui.take_key(|key| key.ctrl && key.code == u16::from(b'K')).is_some();
    if palette && matches!(state.dialog, None | Some(Dialog::Palette | Dialog::Settings)) {
        let next = if state.dialog == Some(Dialog::Palette) { None } else { Some(Dialog::Palette) };
        state.open(next);
        ui.dirty = true;
    }
    if ui.take_key(|key| key.ctrl && key.code == u16::from(b'W')).is_some() {
        state.send(Command::Close);
    }
    if ui.is_covered() {
        return;
    }
    // Esc meninggalkan Pengaturan, juga saat sedang mengetik di salah satu isiannya.
    if state.dialog == Some(Dialog::Settings) && ui.key(keys::ESCAPE) {
        if state.price_edit.is_some() {
            state.price_edit = None;
        } else {
            state.open(None);
        }
        ui.dirty = true;
    }
    if ui.is_typing() || state.dialog.is_some() && state.dialog != Some(Dialog::Settings) {
        return;
    }
    if ui.key(keys::ESCAPE) && state.day.is_some() {
        state.show_day(None);
        ui.dirty = true;
    }
    for letter in std::mem::take(&mut ui.input.text).chars() {
        match letter {
            '1'..='6' => state.show_view(View::ALL[letter as usize - '1' as usize]),
            'r' | 'R' => state.refresh(),
            'n' | 'N' => state.open(Some(Dialog::Connect)),
            'c' | 'C' => state.send(Command::Check(None)),
            'e' | 'E' => state.send(Command::Export(state.filter())),
            'm' | 'M' => state.send(Command::ToggleMascot),
            't' | 'T' => state.change(|settings| settings.taskbar = !settings.taskbar),
            'u' | 'U' => state.seek_update(),
            '[' | ']' => state.step_range(letter == ']'),
            '/' => state.open(Some(Dialog::Palette)),
            ',' => state.open(Some(Dialog::Settings)),
            '?' => state.open(Some(Dialog::Shortcuts)),
            _ => continue,
        }
        ui.focus = None;
        ui.dirty = true;
    }
}
