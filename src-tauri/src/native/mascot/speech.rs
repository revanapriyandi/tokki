//! Balon ucapan kecil di atas maskot. Tidak merebut fokus, dan hilang sendiri setelah sempat dibaca.

use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

use super::super::canvas::{Align, Canvas, Ink, Rect};
use super::super::theme::{BODY, HEAD, STRONG, Theme};
use super::super::ui::{Input, Ui};
use super::super::view::{MARGIN, spring};
use super::super::words::Words;
use super::bubble::{Beside, spot};

pub const CLASS: PCWSTR = w!("TokkiMascotSpeech");
/// Diklik: pengguna ingin membalas.
pub const WM_ANSWER: u32 = WM_APP + 9;
/// Salah satu tombol pengingat ditekan. Nomornya ada di `CHOSEN`.
pub const WM_CHOICE: u32 = WM_APP + 10;
pub static CHOSEN: AtomicUsize = AtomicUsize::new(0);
const CARD: f32 = 268.0;
const WIDEST: f32 = 236.0;
const PAD: (f32, f32) = (14.0, 10.0);
const RADIUS: f32 = 14.0;
const FADE: f32 = 0.18;

thread_local! {
    static SPEECH: RefCell<Option<Speech>> = const { RefCell::new(None) };
}

struct Speech {
    window: HWND,
    canvas: Canvas,
    opened: Instant,
    /// Kosong selama menunggu jawaban AI.
    seconds: Option<f32>,
    at: Option<(i32, i32)>,
    shown: f32,
    /// Tombol pengingatnya, dalam piksel jendela.
    buttons: Vec<Rect>,
}

/// Cukup lama untuk membaca dengan santai.
fn reading_time(text: &str) -> f32 {
    (2.4 + text.chars().count() as f32 * 0.065).min(16.0)
}

pub fn paint(text: &str, theme: &'static Theme, words: Words, scale: f32) -> Result<Canvas> {
    let mut ui = Ui::new(Canvas::new(1, 1, scale)?.with_app_font(), theme, words);
    ui.still = true;
    let mut size = (0.0, 0.0);
    ui.frame(Input::default(), 0.0, |ui| {
        let wide = ui.width(text, BODY).ceil().min(WIDEST);
        size = (wide + 1.0, ui.paragraph(text, 0.0, 0.0, wide + 1.0, BODY, theme.ink));
    });
    let panel = Rect::new(MARGIN, MARGIN, size.0 + 2.0 * PAD.0, size.1 + 2.0 * PAD.1);
    let pixels = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
    let empty = Canvas::new(1, 1, scale)?;
    let canvas = std::mem::replace(&mut ui.canvas, empty);
    ui.canvas = canvas.resized(pixels(panel.w), pixels(panel.h), scale)?;
    ui.frame(Input::default(), 1.0, |ui| {
        ui.canvas.clear();
        let dark = if theme.is_dark { 0.45 } else { 0.2 };
        ui.canvas.shadow(panel.moved(0.0, 2.0), RADIUS, MARGIN - 2.0, Ink(0, dark));
        ui.canvas.fill(panel, RADIUS, Ink(theme.raised, 1.0));
        ui.canvas.stroke(panel, RADIUS, 1.0, Ink(theme.line, 1.0));
        ui.paragraph(text, panel.x + PAD.0, panel.y + PAD.1, size.0, BODY, theme.ink);
    });
    let empty = Canvas::new(1, 1, scale)?;
    Ok(std::mem::replace(&mut ui.canvas, empty))
}

/// Kartu pengingat: kabarnya, ucapan maskotnya, dan dua tombol. Tombolnya dalam piksel gambar.
pub fn card(
    (title, text): (&str, &str),
    labels: [&str; 2],
    theme: &'static Theme,
    words: Words,
    scale: f32,
) -> Result<(Canvas, Vec<Rect>)> {
    let wide = CARD - 2.0 * PAD.0;
    let mut ui = Ui::new(Canvas::new(1, 1, scale)?.with_app_font(), theme, words);
    ui.still = true;
    let mut high = 0.0;
    let draw = |ui: &mut Ui, x: f32, y: f32| {
        let title = ui.paragraph(title, x, y, wide, HEAD, theme.ink);
        title + 4.0 + ui.paragraph(text, x, y + title + 4.0, wide, BODY, theme.muted)
    };
    ui.frame(Input::default(), 0.0, |ui| high = draw(ui, 0.0, 0.0));
    let panel = Rect::new(MARGIN, MARGIN, CARD, high + 12.0 + 32.0 + 2.0 * PAD.1 + 4.0);
    let pixels = |value: f32| ((value + 2.0 * MARGIN) * scale).round() as i32;
    let empty = Canvas::new(1, 1, scale)?;
    let canvas = std::mem::replace(&mut ui.canvas, empty);
    ui.canvas = canvas.resized(pixels(panel.w), pixels(panel.h), scale)?;
    let half = (wide - 8.0) / 2.0;
    let top = panel.bottom() - PAD.1 - 2.0 - 32.0;
    let buttons = [0.0, half + 8.0].map(|left| Rect::new(panel.x + PAD.0 + left, top, half, 32.0));
    ui.frame(Input::default(), 1.0, |ui| {
        ui.canvas.clear();
        let dark = if theme.is_dark { 0.45 } else { 0.2 };
        ui.canvas.shadow(panel.moved(0.0, 2.0), RADIUS, MARGIN - 2.0, Ink(0, dark));
        ui.canvas.fill(panel, RADIUS, Ink(theme.raised, 1.0));
        ui.canvas.stroke(panel, RADIUS, 1.0, Ink(theme.line, 1.0));
        draw(ui, panel.x + PAD.0, panel.y + PAD.1 + 2.0);
        ui.fill(buttons[0], 8.0, theme.ink);
        ui.text(labels[0], buttons[0], STRONG, theme.raised, Align::Center);
        ui.stroke(buttons[1], 8.0, theme.edge);
        ui.text(labels[1], buttons[1], STRONG, theme.ink, Align::Center);
    });
    let empty = Canvas::new(1, 1, scale)?;
    let area = |one: Rect| Rect::new(one.x * scale, one.y * scale, one.w * scale, one.h * scale);
    Ok((std::mem::replace(&mut ui.canvas, empty), buttons.map(area).to_vec()))
}

/// Menggantikan ucapan sebelumnya. `waits` membuatnya bertahan sampai diganti.
pub fn say(text: &str, theme: &'static Theme, words: Words, beside: Beside, waits: bool) -> Result<()> {
    let canvas = paint(text, theme, words, beside.scale)?;
    open(canvas, Vec::new(), (!waits).then(|| reading_time(text)), beside)
}

/// Pengingat yang bertahan sampai dijawab atau ditutup maskotnya.
pub fn remind(
    news: (&str, &str),
    labels: [&str; 2],
    theme: &'static Theme,
    words: Words,
    beside: Beside,
) -> Result<()> {
    let (canvas, buttons) = card(news, labels, theme, words, beside.scale)?;
    open(canvas, buttons, None, beside)
}

fn open(canvas: Canvas, buttons: Vec<Rect>, seconds: Option<f32>, beside: Beside) -> Result<()> {
    close();
    let window = unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(handle),
            hCursor: LoadCursorW(None, IDC_HAND)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        // Pendaftaran kedua gagal tanpa akibat, karena kelasnya sudah ada.
        RegisterClassW(&class);
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
        CreateWindowExW(style, CLASS, w!("Tokki"), WS_POPUP, 0, 0, 1, 1, None, None, None, None)?
    };
    let speech = Speech { window, canvas, opened: Instant::now(), seconds, at: None, shown: 0.0, buttons };
    SPEECH.with(|slot| *slot.borrow_mut() = Some(speech));
    follow(beside);
    unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) }.ok().ok();
    Ok(())
}

pub fn is_open() -> bool {
    SPEECH.with(|slot| slot.try_borrow().is_ok_and(|slot| slot.is_some()))
}

/// Mengikuti kepala maskot dan memudar saat waktunya habis.
pub fn follow(beside: Beside) {
    let is_over = SPEECH.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else { return false };
        let Some(speech) = slot.as_mut() else { return false };
        let age = speech.opened.elapsed().as_secs_f32();
        let left = speech.seconds.map_or(f32::INFINITY, |seconds| seconds - age);
        if left <= 0.0 {
            return true;
        }
        let shown = spring((age / FADE).min(1.0)).min(left / FADE).clamp(0.0, 1.0);
        let at = spot(beside, speech.canvas.size());
        if speech.at != Some(at) || (speech.shown - shown).abs() > 0.004 {
            (speech.at, speech.shown) = (Some(at), shown);
            speech.canvas.present(speech.window, Some(at), shown).ok();
        }
        false
    });
    if is_over {
        close();
    }
}

pub fn close() {
    // Dilepas dulu, karena menghancurkan jendela langsung memanggil penangannya.
    if let Some(speech) = SPEECH.with(|slot| slot.try_borrow_mut().ok()?.take()) {
        unsafe { DestroyWindow(speech.window) }.ok();
    }
}

extern "system" fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONUP => {
            let (x, y) = (f32::from(lparam.0 as u16 as i16), f32::from((lparam.0 >> 16) as u16 as i16));
            let chosen = SPEECH.with(|slot| {
                let slot = slot.try_borrow().ok()?;
                let buttons = &slot.as_ref()?.buttons;
                // Kartu pengingat hanya menanggapi tombolnya.
                (!buttons.is_empty()).then(|| buttons.iter().position(|one| one.contains(x, y)))
            });
            match chosen {
                None => super::window::notice(WM_ANSWER),
                Some(Some(index)) => {
                    CHOSEN.store(index, Ordering::Relaxed);
                    super::window::notice(WM_CHOICE);
                }
                Some(None) => {}
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

#[cfg(test)]
pub fn picture(text: &str, theme: &'static Theme, scale: f32) -> (Vec<u32>, (i32, i32)) {
    let canvas = paint(text, theme, Words::new("id"), scale).unwrap();
    (canvas.pixels().to_vec(), canvas.size())
}
