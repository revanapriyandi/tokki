//! Isi panel di tengah panggung: logo yang tumbuh, tulisan, tombol, dan kemajuan pemasangan.

use accesskit::Role;

use super::super::canvas::{Align, Font, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, HEAD, SMALL, mix};
use super::super::ui::{Button, FieldOptions, Node, Ui, id, keys};
use super::folder;

pub const PANEL: (f32, f32) = (720.0, 560.0);
const ORANGE: u32 = 0xe76624;
const MUTED: u32 = 0xb4b4b8;
const WORDMARK: Font = Font { size: 104.0, weight: 650 };
const LINE: Font = Font { size: 19.0, weight: 400 };

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Pembukaan saja, tanpa pilihan.
    Open,
    Ask,
    Folder,
    /// Bagian yang sudah selesai, 0 sampai 1.
    Work(f32),
    Ready,
    Failed,
    /// Pencopotan: bertanya, bekerja, lalu berpamitan.
    Part,
    Undo(f32),
    Parted,
    Kept,
    /// Kilas balik setahun, dan nomor halamannya.
    Story(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Install,
    Options,
    Back,
    Browse,
    Remove,
    Cancel,
    Launch,
    Close,
    Next,
    Previous,
    Save,
}

/// Versi yang akan dipasang, dan yang sudah ada bila ini pembaruan.
#[derive(Default)]
pub struct About {
    pub version: String,
    pub existing: Option<String>,
    /// Ukuran aplikasinya setelah dipasang, dalam bita.
    pub needs: u64,
}

/// Isian pengguna.
#[derive(Default)]
pub struct Form {
    pub folder: String,
    pub shortcut: bool,
    pub forget: bool,
    pub is_bad: bool,
    /// Nama drive dan sisa ruangnya, untuk folder yang sedang tertulis.
    pub space: Option<(String, u64)>,
}

/// Memantul sedikit melewati tujuannya, seperti `spring` di Remotion.
pub fn bounce(at: f32) -> f32 {
    let at = at.max(0.0);
    1.0 - (-6.2 * at).exp() * (9.0 * at).cos()
}

pub fn smooth(at: f32) -> f32 {
    let back = 1.0 - at.clamp(0.0, 1.0);
    1.0 - back * back * back
}

/// Kelinci dari ikon Tokki. Telinga kanannya terisi setinggi `level`.
fn rabbit(ui: &mut Ui, area: Rect, time: f32, level: f32) {
    let k = area.h / 760.0;
    let at = |x: f32, y: f32| (area.x + (x - 230.0) * k, area.y + (y - 130.0) * k);
    let ink = ui.theme.ink;
    for (x, starts, color) in [(322.0, 0.18, ink), (562.0, 0.28, 0x4a4a4a)] {
        let high = 430.0 * bounce((time - starts) * 1.5);
        let (left, top) = at(x, 580.0 - high);
        let ear = Rect::new(left, top, 140.0 * k, high * k);
        ui.fill(ear, 70.0 * k, color);
        if x > 500.0 {
            let filled = 330.0 * level * k;
            let clip = Rect::new(ear.x, at(0.0, 480.0).1 - filled, ear.w, filled + 100.0 * k);
            ui.clipped(clip, |ui| ui.fill(ear, 70.0 * k, ORANGE));
        }
    }
    let grown = bounce(time * 1.5).max(0.0);
    let middle = at(512.0, 670.0);
    let part = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(
            middle.0 + (x - 512.0) * k * grown,
            middle.1 + (y - 670.0) * k * grown,
            w * k * grown,
            h * k * grown,
        )
    };
    ui.fill(part(252.0, 470.0, 520.0, 400.0), 200.0 * k * grown, ink);
    // Berkedip setiap beberapa detik.
    let phase = (time + 1.4).rem_euclid(3.6);
    let open = if time > 1.0 && phase < 0.16 { (phase - 0.08).abs() / 0.08 } else { 1.0 }.max(0.12);
    for x in [374.0, 574.0] {
        ui.fill(part(x, 660.0 - 38.0 * open, 76.0, 76.0 * open), 38.0 * k * grown, 0x111111);
    }
    let point = |x: f32, y: f32| (middle.0 + (x - 512.0) * k * grown, middle.1 + (y - 670.0) * k * grown);
    let nose = [point(486.0, 746.0), point(538.0, 746.0), point(512.0, 772.0), point(486.0, 746.0)];
    ui.line(&nose, 24.0 * k * grown, ORANGE);
}

/// Huruf demi huruf naik dari balik garisnya.
fn wordmark(ui: &mut Ui, middle: f32, top: f32, time: f32) {
    let letters = ["T", "o", "k", "k", "i"];
    let wides = letters.map(|letter| ui.width(letter, WORDMARK) - 3.0);
    let mut x = middle - wides.iter().sum::<f32>() / 2.0;
    let line = Rect::new(0.0, top, PANEL.0, 124.0);
    ui.clipped(line, |ui| {
        for (index, letter) in letters.iter().enumerate() {
            let shown = bounce((time - 0.62 - index as f32 * 0.07) * 1.35);
            let place = Rect::new(x, top + (1.0 - shown) * 130.0, wides[index] + 24.0, 120.0);
            ui.left(letter, place, WORDMARK, ui.theme.ink);
            x += wides[index];
        }
    });
    ui.say(Role::Heading, "Tokki", line);
}

/// Tombol utama yang lebih besar dari tombol biasa.
pub fn pill(ui: &mut Ui, label: &str, middle: f32, y: f32) -> bool {
    let wide = (ui.width(label, HEAD).ceil() + 64.0).max(220.0);
    let area = Rect::new(middle - wide / 2.0, y, wide, 48.0);
    let press = ui.press(id("tombol utama"), area, 24.0, Node::new(Role::Button, label));
    let grown = area.grown(press.glow * 2.0);
    ui.fill(grown, 26.0, mix(0xffffff, press.glow, ui.theme.ink));
    ui.text(label, area, HEAD, 0x111111, Align::Center);
    press.clicked
}

/// Satu baris di tengah panel.
pub fn text(ui: &mut Ui, text: &str, y: f32, font: Font, color: u32) {
    let line = Rect::new(20.0, y, PANEL.0 - 40.0, font.size * 1.5);
    ui.text(text, line, font, color, Align::Center);
    ui.say(Role::Label, text, line);
}

/// Tombol kecil berjajar di tengah. Mengembalikan yang diklik.
pub fn links(ui: &mut Ui, labels: &[&str], y: f32) -> Option<usize> {
    let buttons: Vec<Button> = labels.iter().map(|label| Button::new(label).quiet()).collect();
    let wides: Vec<f32> = buttons.iter().map(|button| ui.button_width(button)).collect();
    let all = wides.iter().sum::<f32>() + 8.0 * (wides.len() - 1) as f32;
    let mut x = (PANEL.0 - all) / 2.0;
    let mut clicked = None;
    for (index, button) in buttons.iter().enumerate() {
        if ui.button(("tautan", labels[index]), x, y, 0.0, button) {
            clicked = Some(index);
        }
        x += wides[index] + 8.0;
    }
    clicked
}

fn bar(ui: &mut Ui, share: f32, y: f32) {
    let percent = ui.words.whole_percent(f64::from(share));
    text(ui, &percent, y, HEAD, MUTED);
    let line = Rect::new(PANEL.0 / 2.0 - 160.0, y + 46.0, 320.0, 6.0);
    ui.fill(line, 3.0, 0x2c2c2e);
    ui.fill(Rect { w: (line.w * share).max(6.0), ..line }, 3.0, ORANGE);
    ui.status("kemajuan", &percent, line);
}

/// Folder tujuan, sisa ruangnya, dan pintasannya.
fn options(ui: &mut Ui, about: &About, form: &mut Form, since: f64, top: f32) -> Option<Choice> {
    let words = ui.words;
    let (left, wide) = (PANEL.0 / 2.0 - 260.0, 520.0);
    let mut choice = None;
    ui.rise(since, 0, |ui| text(ui, words.t("stage.where"), top, LINE, ui.theme.ink));
    ui.rise(since, 1, |ui| {
        let browse = Button::new(words.t("stage.browse")).icon(Icon::FolderOpen);
        let side = ui.button_width(&browse);
        let area = Rect::new(left, top + 44.0, wide - side - 8.0, 32.0);
        let label = words.t("stage.folderLabel");
        let options = FieldOptions { placeholder: label, ..Default::default() };
        let edited = ui.field("folder", label, area, &mut form.folder, &options);
        if edited.changed {
            (form.is_bad, form.space) = (false, folder::space(&form.folder));
        }
        if edited.submitted {
            choice = Some(Choice::Install);
        }
        if ui.button("telusuri", area.right() + 8.0, area.y, side, &browse) {
            choice = Some(Choice::Browse);
        }
    });
    ui.rise(since, 2, |ui| {
        let (note, color) = match &form.space {
            _ if form.is_bad => (words.t("stage.badFolder").to_owned(), 0xff8a8a),
            Some((drive, free)) => {
                let (needs, free) = (words.bytes(about.needs), words.bytes(*free));
                (words.fill("stage.space", &[("needs", &needs), ("free", &free), ("drive", drive)]), MUTED)
            }
            None => (String::new(), MUTED),
        };
        let line = Rect::new(left, top + 82.0, wide, 18.0);
        ui.left(&note, line, SMALL, color);
        ui.status("ruang", &note, line);
        let area = Rect::new(left, top + 110.0, wide, 32.0);
        let label = words.t("stage.shortcut");
        if ui.checkbox("pintasan", area, Some(form.shortcut), label) {
            form.shortcut = !form.shortcut;
        }
        ui.left(label, Rect::new(left + 34.0, area.y, wide - 34.0, 32.0), BODY, ui.theme.ink);
    });
    ui.rise(since, 3, |ui| {
        if pill(ui, words.t("stage.here"), PANEL.0 / 2.0, top + 162.0) {
            choice = Some(Choice::Install);
        }
        if links(ui, &[words.t("stage.back")], top + 218.0).is_some() || ui.key(keys::ESCAPE) {
            choice = Some(Choice::Back);
        }
    });
    choice
}

/// `time` dihitung sejak panggungnya dibuka, dan `since` sejak bagian ini mulai.
pub fn draw(
    ui: &mut Ui,
    about: &About,
    form: &mut Form,
    phase: Phase,
    (time, since): (f32, f32),
    level: f32,
) -> Option<Choice> {
    ui.canvas.clear();
    let (words, middle, ink) = (ui.words, PANEL.0 / 2.0, ui.theme.ink);
    // Logonya mulai di tengah, lalu memberi tempat untuk isinya.
    let aside = if phase == Phase::Open { 0.0 } else { smooth((time - 1.35) / 0.6) };
    let size = 190.0 - 46.0 * aside;
    let top = 92.0 - 84.0 * aside;
    rabbit(ui, Rect::new(middle - size * 0.371, top, size * 0.742, size), time, level);
    let below = top + size + 6.0;
    wordmark(ui, middle, below, time);
    let lead = below + 134.0;
    // Isi pertama menunggu logonya selesai, sedangkan yang berikutnya langsung masuk.
    let first = if phase == Phase::Open { 1.05 } else { 1.55 };
    let since = f64::from(since.min(time - first));
    let mut choice = None;
    let pair = |ui: &mut Ui, title: &str, hint: &str| {
        ui.rise(since, 0, |ui| text(ui, words.t(title), lead, LINE, ink));
        ui.rise(since, 1, |ui| text(ui, words.t(hint), lead + 32.0, BODY, MUTED));
    };
    match phase {
        Phase::Open => ui.rise(since, 0, |ui| text(ui, words.t("stage.tagline"), lead, LINE, MUTED)),
        Phase::Ask => {
            pair(ui, "stage.tagline", "stage.private");
            let label = match &about.existing {
                Some(old) if *old == about.version => words.t("stage.again").to_owned(),
                Some(_) => words.fill("stage.update", &[("version", &about.version)]),
                None => words.t("stage.install").to_owned(),
            };
            ui.rise(since, 2, |ui| {
                if pill(ui, &label, middle, lead + 74.0) {
                    choice = Some(Choice::Install);
                }
            });
            ui.rise(since, 3, |ui| {
                let labels = [words.t("stage.options"), words.t("stage.cancel")];
                if let Some(index) = links(ui, &labels, lead + 134.0) {
                    choice = Some([Choice::Options, Choice::Cancel][index]);
                }
                text(ui, &format!("{}  ·  MIT", about.version), PANEL.1 - 26.0, SMALL, 0x7c7c80);
            });
            // Diperiksa paling akhir, supaya Enter di tombol lain tidak ikut memasang.
            if ui.key(keys::ENTER) {
                choice = choice.or(Some(Choice::Install));
            }
            if ui.key(keys::ESCAPE) {
                choice = Some(Choice::Cancel);
            }
        }
        Phase::Folder => choice = options(ui, about, form, since, lead - 6.0),
        Phase::Work(share) | Phase::Undo(share) => {
            let title = if matches!(phase, Phase::Work(_)) { "stage.installing" } else { "stage.removing" };
            ui.rise(since, 0, |ui| text(ui, words.t(title), lead, LINE, ink));
            ui.rise(since, 1, |ui| bar(ui, share, lead + 32.0));
        }
        Phase::Ready => {
            pair(ui, "stage.ready", "stage.readyHint");
            ui.rise(since, 2, |ui| {
                if pill(ui, words.t("stage.launch"), middle, lead + 74.0) {
                    choice = Some(Choice::Launch);
                }
            });
            ui.rise(since, 3, |ui| {
                if links(ui, &[words.t("app.close")], lead + 134.0).is_some() || ui.key(keys::ESCAPE) {
                    choice = Some(Choice::Close);
                }
            });
            if ui.key(keys::ENTER) {
                choice = choice.or(Some(Choice::Launch));
            }
        }
        Phase::Part => {
            pair(ui, "stage.removeTitle", "stage.removeHint");
            ui.rise(since, 2, |ui| {
                let label = words.t("stage.forget");
                let wide = ui.width(label, BODY).ceil() + 34.0;
                let area = Rect::new(middle - wide / 2.0, lead + 66.0, wide, 32.0);
                if ui.checkbox("hapus data", area, Some(form.forget), label) {
                    form.forget = !form.forget;
                }
                ui.left(label, Rect::new(area.x + 34.0, area.y, wide, 32.0), BODY, ink);
            });
            // Yang menonjol adalah tidak jadi, supaya Tokki tidak tercopot karena salah tekan.
            ui.rise(since, 3, |ui| {
                if pill(ui, words.t("stage.keep"), middle, lead + 112.0) || ui.key(keys::ESCAPE) {
                    choice = Some(Choice::Cancel);
                }
                if links(ui, &[words.t("stage.remove")], lead + 172.0).is_some() {
                    choice = Some(Choice::Remove);
                }
            });
        }
        // Digambar oleh `story.rs`.
        Phase::Story(_) => {}
        Phase::Parted => pair(ui, "stage.removed", "stage.removedHint"),
        Phase::Failed | Phase::Kept => {
            let title = if phase == Phase::Failed { "stage.failed" } else { "stage.removeFailed" };
            pair(ui, title, "stage.failedHint");
            if pill(ui, words.t("app.close"), middle, lead + 74.0)
                || ui.key(keys::ESCAPE)
                || ui.key(keys::ENTER)
            {
                choice = Some(Choice::Close);
            }
        }
    }
    choice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_starts_at_nothing_and_settles_at_one() {
        assert_eq!((bounce(-1.0), smooth(-1.0), smooth(2.0)), (0.0, 0.0, 1.0));
        assert!((bounce(1.5) - 1.0).abs() < 0.01);
        assert!((0..60).any(|at| bounce(at as f32 / 40.0) > 1.02), "tidak memantul");
    }
}
