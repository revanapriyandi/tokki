//! Kanvas transparan kecil. Bentuk digambar sendiri dengan tepi halus, dan hurufnya oleh GDI.
//!
//! GDI sudah dimuat Windows untuk setiap program, jadi cara ini tidak memuat driver grafis.

use std::collections::HashMap;
use std::ffi::c_void;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Once;

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, AddFontMemResourceEx, BITMAPINFO, BITMAPINFOHEADER,
    BLENDFUNCTION, BitBlt, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW,
    DEFAULT_CHARSET, DIB_RGB_COLORS, DRAW_TEXT_FORMAT, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_NOPREFIX,
    DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, DeleteDC, DeleteObject, DrawTextW, GdiFlush,
    GetStockObject, HBITMAP, HDC, HFONT, HGDIOBJ, OUT_DEFAULT_PRECIS, SRCCOPY, SYSTEM_FONT, SelectObject,
    SetBkMode, SetTextCharacterExtra, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{PCWSTR, Result, w};

use super::icons::{self, Icon};
use super::logos;

/// Hanken Grotesk, dipasang hanya untuk proses ini. Lisensinya ada di `assets/OFL.txt`.
const FONTS: [&[u8]; 3] = [
    include_bytes!("assets/tokki-sans-400.ttf"),
    include_bytes!("assets/tokki-sans-500.ttf"),
    include_bytes!("assets/tokki-sans-600.ttf"),
];
static INSTALL: Once = Once::new();

/// Ukuran dan letak dalam piksel logis, sebelum dikalikan skala layar.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn moved(self, x: f32, y: f32) -> Self {
        Self { x: self.x + x, y: self.y + y, ..self }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    /// Bagian yang dimiliki keduanya. Lebar atau tingginya nol bila tidak bersinggungan.
    pub fn overlap(self, other: Self) -> Self {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let (right, bottom) = (self.right().min(other.right()), self.bottom().min(other.bottom()));
        Self::new(x, y, (right - x).max(0.0), (bottom - y).max(0.0))
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }

    pub fn grown(self, by: f32) -> Self {
        Self::new(self.x - by, self.y - by, self.w + 2.0 * by, self.h + 2.0 * by)
    }
}

/// Warna `0xRRGGBB` dengan kepekatan 0 sampai 1.
#[derive(Debug, Clone, Copy)]
pub struct Ink(pub u32, pub f32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Font {
    pub size: f32,
    pub weight: i32,
}

pub struct Canvas {
    width: i32,
    height: i32,
    scale: f32,
    pixels: Vec<u32>,
    device: HDC,
    bitmap: HBITMAP,
    original: HGDIOBJ,
    /// Penampung GDI: tempat huruf ditulis, lalu tempat hasil akhirnya dikirim ke jendela.
    surface: *mut u32,
    fonts: Vec<(Font, HFONT)>,
    face: PCWSTR,
    /// Hanya bagian ini yang bisa digambari, dalam piksel layar: kiri, atas, kanan, bawah.
    clip: [i32; 4],
    /// Tulisan yang sudah digambar GDI, supaya bingkai berikutnya tinggal menempelkannya.
    written: HashMap<u64, Written>,
    /// Lebar dan tinggi tulisan yang sudah diukur.
    measured: HashMap<u64, (f32, f32)>,
    turn: u32,
    /// Ikon yang sudah digambar, menurut ukurannya di layar.
    icons: HashMap<(Icon, i32), Vec<u8>>,
    logos: HashMap<(usize, i32), Vec<u8>>,
    /// Gambar yang sudah disesuaikan ukurannya, menurut kunci dan ukurannya di layar.
    pictures: HashMap<(u64, i32, i32), Vec<u8>>,
}

/// Kepekatan setiap piksel sebuah tulisan, dipotong pas di sekeliling hurufnya.
struct Written {
    x: i32,
    y: i32,
    width: i32,
    cover: Vec<u8>,
    turn: u32,
}

/// Simpanan yang lebih banyak dari ini dibersihkan dari tulisan yang tidak lagi terlihat.
const MOST_WRITTEN: usize = 700;
const MOST_MEASURED: usize = 4000;

fn key(text: &str, font: Font, numbers: [i32; 3]) -> u64 {
    let mut hasher = DefaultHasher::new();
    (text, font.size.to_bits(), font.weight, numbers).hash(&mut hasher);
    hasher.finish()
}

/// Gambar BGRA yang warnanya sudah dikalikan transparansinya.
pub struct Picture<'a> {
    /// Pembeda di dalam simpanan.
    pub key: u64,
    pub pixels: &'a [u8],
    pub width: usize,
    pub height: usize,
}

impl Canvas {
    /// Ukurannya dalam piksel layar.
    pub fn new(width: i32, height: i32, scale: f32) -> Result<Self> {
        let (width, height) = (width.max(1), height.max(1));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let device = CreateCompatibleDC(None);
            let mut surface: *mut c_void = std::ptr::null_mut();
            let bitmap = match CreateDIBSection(Some(device), &info, DIB_RGB_COLORS, &mut surface, None, 0) {
                Ok(bitmap) => bitmap,
                Err(error) => {
                    DeleteDC(device).ok().ok();
                    return Err(error);
                }
            };
            let original = SelectObject(device, bitmap.into());
            SetBkMode(device, TRANSPARENT);
            SetTextColor(device, COLORREF(0x00FF_FFFF));
            Ok(Self {
                width,
                height,
                scale,
                pixels: vec![0; (width * height) as usize],
                device,
                bitmap,
                original,
                surface: surface.cast(),
                fonts: Vec::new(),
                face: w!("Segoe UI"),
                clip: [0, 0, width, height],
                written: HashMap::new(),
                measured: HashMap::new(),
                turn: 0,
                icons: HashMap::new(),
                logos: HashMap::new(),
                pictures: HashMap::new(),
            })
        }
    }

    /// Memakai huruf Tokki. Tanpa ini hurufnya mengikuti Windows, seperti teks lain di taskbar.
    pub fn with_app_font(mut self) -> Self {
        INSTALL.call_once(|| {
            for font in FONTS {
                let mut count = 0;
                unsafe {
                    AddFontMemResourceEx(
                        font.as_ptr().cast(),
                        font.len() as u32,
                        None,
                        std::ptr::from_mut(&mut count),
                    );
                }
            }
        });
        self.face = w!("Tokki Sans");
        self
    }

    /// Mengganti ukuran tanpa memuat ulang huruf dan ikon.
    pub fn resized(mut self, width: i32, height: i32, scale: f32) -> Result<Self> {
        if (width.max(1), height.max(1), scale) == (self.width, self.height, self.scale) {
            return Ok(self);
        }
        let mut next = Self::new(width, height, scale)?;
        next.face = self.face;
        if scale == self.scale {
            next.fonts = std::mem::take(&mut self.fonts);
            next.measured = std::mem::take(&mut self.measured);
            next.icons = std::mem::take(&mut self.icons);
            next.logos = std::mem::take(&mut self.logos);
            next.pictures = std::mem::take(&mut self.pictures);
            // Huruf yang terpilih di perangkat lama tidak boleh ikut dilepas bersamanya.
            unsafe { SelectObject(self.device, GetStockObject(SYSTEM_FONT)) };
        }
        Ok(next)
    }

    /// Dipanggil di awal setiap bingkai.
    pub fn begin(&mut self) {
        self.turn = self.turn.wrapping_add(1);
        if self.written.len() > MOST_WRITTEN {
            let turn = self.turn;
            self.written.retain(|_, written| turn.wrapping_sub(written.turn) < 3);
        }
        if self.measured.len() > MOST_MEASURED {
            self.measured.clear();
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn set_clip(&mut self, area: Rect) {
        let bounds = self.to_pixels(area);
        self.clip = [
            bounds.left.clamp(0, self.width),
            bounds.top.clamp(0, self.height),
            bounds.right.clamp(0, self.width),
            bounds.bottom.clamp(0, self.height),
        ];
    }

    /// Mengisi seluruh bagian yang bisa digambari dengan satu warna pekat.
    pub fn flood(&mut self, color: u32) {
        let [left, top, right, bottom] = self.clip;
        for row in top..bottom {
            let start = (row * self.width) as usize;
            self.pixels[start + left as usize..start + right.max(left) as usize].fill(0xFF00_0000 | color);
        }
    }

    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    pub fn pixels_mut(&mut self) -> &mut [u32] {
        &mut self.pixels
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Mengembalikan gambar yang disimpan dari `pixels`, misalnya latar yang tidak pernah berubah.
    pub fn restore(&mut self, pixels: &[u32]) {
        self.pixels.copy_from_slice(pixels);
    }

    /// Persegi bersudut lengkung. Lingkaran adalah persegi yang lengkungnya setengah lebarnya.
    pub fn fill(&mut self, area: Rect, radius: f32, ink: Ink) {
        self.shape(area, 1.0, ink, |distance| (0.5 - distance).clamp(0.0, 1.0), radius, (0.5, true));
    }

    /// Garis tepi di sisi dalam persegi.
    pub fn stroke(&mut self, area: Rect, radius: f32, thickness: f32, ink: Ink) {
        let thickness = thickness * self.scale;
        let cover = move |distance: f32| {
            (0.5 - distance).clamp(0.0, 1.0) * (distance + thickness + 0.5).clamp(0.0, 1.0)
        };
        self.shape(area, 1.0, ink, cover, radius, (thickness + 0.5, false));
    }

    /// Bayangan yang memudar sejauh `blur` di luar persegi. Bagian tengahnya dilewati karena tertutup panelnya.
    pub fn shadow(&mut self, area: Rect, radius: f32, blur: f32, ink: Ink) {
        let reach = blur * self.scale;
        let cover = move |distance: f32| {
            let near = (1.0 - distance.max(0.0) / reach).clamp(0.0, 1.0);
            near * near
        };
        self.shape(area, reach, ink, cover, radius, (12.0 * self.scale, false));
    }

    /// `cover` menerima jarak ke tepi dalam piksel layar, negatif di dalam bentuk.
    /// `inner` menyebut kedalaman yang nilainya sudah pasti: terisi penuh, atau kosong.
    fn shape(
        &mut self,
        area: Rect,
        reach: f32,
        ink: Ink,
        cover: impl Fn(f32) -> f32,
        radius: f32,
        inner: (f32, bool),
    ) {
        let s = self.scale;
        let (x, y, w, h) = (area.x * s, area.y * s, area.w * s, area.h * s);
        if w <= 0.0 || h <= 0.0 || ink.1 <= 0.0 {
            return;
        }
        let radius = (radius * s).min(w / 2.0).min(h / 2.0);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let (hx, hy) = (w / 2.0 - radius, h / 2.0 - radius);
        let [left, top, right, bottom] = self.clip;
        let columns = ((x - reach).floor() as i32).max(left)..((x + w + reach).ceil() as i32).min(right);
        let rows = ((y - reach).floor() as i32).max(top)..((y + h + reach).ceil() as i32).min(bottom);
        let (depth, filled) = inner;
        let strength = (ink.1 * 255.0).round() as u32;
        for row in rows {
            let from_middle = (row as f32 + 0.5 - cy).abs();
            let dy = from_middle - hy;
            // Bagian tengah baris ini nilainya sudah pasti, jadi tidak dihitung piksel demi piksel.
            let half = if from_middle > h / 2.0 - depth || depth > radius && dy > 0.0 {
                -1.0
            } else if dy > 0.0 {
                hx + ((radius - depth).powi(2) - dy * dy).max(0.0).sqrt()
            } else {
                w / 2.0 - depth
            };
            let sure = if half > 0.0 {
                let start =
                    ((cx - half + 0.5).ceil() as i32).clamp(columns.start, columns.end.max(columns.start));
                start..((cx + half - 0.5).floor() as i32).clamp(start, columns.end.max(start))
            } else {
                columns.start..columns.start
            };
            if filled && !sure.is_empty() {
                let start = (row * self.width) as usize;
                let span = &mut self.pixels[start + sure.start as usize..start + sure.end as usize];
                if strength >= 255 {
                    span.fill(0xFF00_0000 | ink.0);
                } else {
                    span.iter_mut().for_each(|pixel| *pixel = over(*pixel, ink.0, strength));
                }
            }
            for column in (columns.start..sure.start).chain(sure.end..columns.end) {
                let dx = (column as f32 + 0.5 - cx).abs() - hx;
                let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
                let share = cover(outside + dx.max(dy).min(0.0) - radius) * ink.1;
                if share > 0.0 {
                    let pixel = &mut self.pixels[(row * self.width + column) as usize];
                    *pixel = over(*pixel, ink.0, (share * 255.0).round() as u32);
                }
            }
        }
    }

    /// Gambar yang disesuaikan ke `area`. Pengecilannya merata-ratakan piksel, jadi tepinya halus.
    pub fn picture(&mut self, picture: &Picture, area: Rect, alpha: f32) {
        let bounds = self.to_pixels(area);
        let (w, h) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
        if w <= 0 || h <= 0 || alpha <= 0.0 || picture.pixels.len() < picture.width * picture.height * 4 {
            return;
        }
        let key = (picture.key, w, h);
        let fitted = self.pictures.remove(&key).unwrap_or_else(|| fit(picture, w as usize, h as usize));
        let strength = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        let [left, top, right, bottom] = self.clip;
        for row in bounds.top.max(top)..bounds.bottom.min(bottom) {
            for column in bounds.left.max(left)..bounds.right.min(right) {
                let index = (((row - bounds.top) * w + column - bounds.left) * 4) as usize;
                let part = |offset: usize| u32::from(fitted[index + offset]) * strength / 255;
                let pixel = &mut self.pixels[(row * self.width + column) as usize];
                let keep = 255 - part(3);
                let mix = |shift: u32, offset: usize| {
                    ((*pixel >> shift & 0xFF) * keep / 255 + part(offset)) << shift
                };
                *pixel = mix(0, 0) | mix(8, 1) | mix(16, 2) | mix(24, 3);
            }
        }
        self.pictures.insert(key, fitted);
    }

    /// Ikon garis berukuran `size` di tengah `area`.
    pub fn icon(&mut self, icon: Icon, area: Rect, size: f32, ink: Ink) {
        let side = (size * self.scale).round() as i32;
        let cover = self.icons.remove(&(icon, side)).unwrap_or_else(|| {
            let ratio = side as f32 / icons::SIDE;
            let lines: Vec<Vec<(f32, f32)>> = icons::lines(icon)
                .into_iter()
                .map(|line| line.into_iter().map(|(x, y)| (x * ratio, y * ratio)).collect())
                .collect();
            let mut mask = Mask::new([0, 0, side, side]);
            lines.iter().for_each(|line| mask.line(line, icons::STROKE * ratio));
            mask.cover.iter().map(|value| (value * 255.0) as u8).collect()
        });
        self.stamp(&cover, side, area, ink);
        self.icons.insert((icon, side), cover);
    }

    /// Logo ke-`index` dari `logos::NAMES`, di tengah `area`.
    pub fn logo(&mut self, index: usize, area: Rect, size: f32, ink: Ink) {
        let side = (size * self.scale).round().max(1.0) as i32;
        let cover = self.logos.remove(&(index, side)).unwrap_or_else(|| logos::cover(index, side as usize));
        self.stamp(&cover, side, area, ink);
        self.logos.insert((index, side), cover);
    }

    /// Topeng persegi di tengah `area`.
    fn stamp(&mut self, cover: &[u8], side: i32, area: Rect, ink: Ink) {
        let at = |start: f32, length: f32| {
            (start * self.scale + (length * self.scale - side as f32) / 2.0).round() as i32
        };
        let (x, y) = (at(area.x, area.w), at(area.y, area.h));
        let [left, top, right, bottom] = self.clip;
        for row in y.max(top)..(y + side).min(bottom) {
            for column in x.max(left)..(x + side).min(right) {
                let share = f32::from(cover[((row - y) * side + column - x) as usize]) * ink.1;
                if share > 0.0 {
                    let pixel = &mut self.pixels[(row * self.width + column) as usize];
                    *pixel = over(*pixel, ink.0, share.round() as u32);
                }
            }
        }
    }

    /// Garis bersudut bulat yang melewati semua titik.
    pub fn line(&mut self, points: &[(f32, f32)], thickness: f32, ink: Ink) {
        let s = self.scale;
        let points: Vec<_> = points.iter().map(|(x, y)| (x * s, y * s)).collect();
        let reach = thickness * s / 2.0 + 1.0;
        let edge = |pick: fn(&(f32, f32)) -> f32, start: f32, choose: fn(f32, f32) -> f32| {
            points.iter().map(pick).fold(start, choose)
        };
        let [left, top, right, bottom] = self.clip;
        let bounds = [
            left.max((edge(|at| at.0, f32::MAX, f32::min) - reach).floor() as i32),
            top.max((edge(|at| at.1, f32::MAX, f32::min) - reach).floor() as i32),
            right.min((edge(|at| at.0, f32::MIN, f32::max) + reach).ceil() as i32),
            bottom.min((edge(|at| at.1, f32::MIN, f32::max) + reach).ceil() as i32),
        ];
        if points.is_empty() || bounds[0] >= bounds[2] || bounds[1] >= bounds[3] {
            return;
        }
        let mut mask = Mask::new(bounds);
        mask.line(&points, thickness * s);
        self.blend(&mask, ink);
    }

    fn blend(&mut self, mask: &Mask, ink: Ink) {
        let [left, top, right, bottom] = mask.bounds;
        let mut covers = mask.cover.iter();
        for row in top..bottom {
            for column in left..right {
                let share = covers.next().copied().unwrap_or(0.0) * ink.1;
                if share > 0.0 {
                    let pixel = &mut self.pixels[(row * self.width + column) as usize];
                    *pixel = over(*pixel, ink.0, (share * 255.0).round() as u32);
                }
            }
        }
    }

    /// Bidang di antara kurva dan garis dasar `base`. Titiknya urut dari kiri ke kanan.
    pub fn area(&mut self, points: &[(f32, f32)], base: f32, ink: Ink) {
        let s = self.scale;
        let [left, top, right, bottom] = self.clip;
        let strength = |share: f32| (share.clamp(0.0, 1.0) * ink.1 * 255.0).round() as u32;
        for pair in points.windows(2) {
            let ((x0, y0), (x1, y1)) = ((pair[0].0 * s, pair[0].1 * s), (pair[1].0 * s, pair[1].1 * s));
            for column in (x0.round() as i32).max(left)..(x1.round() as i32).min(right) {
                let part = ((column as f32 + 0.5 - x0) / (x1 - x0).max(0.001)).clamp(0.0, 1.0);
                let height = y0 + (y1 - y0) * part;
                for row in (height.floor() as i32).max(top)..((base * s).round() as i32).min(bottom) {
                    let pixel = &mut self.pixels[(row * self.width + column) as usize];
                    *pixel = over(*pixel, ink.0, strength(row as f32 + 1.0 - height));
                }
            }
        }
    }

    pub fn text(&mut self, text: &str, area: Rect, font: Font, ink: Ink, align: Align) {
        let align = match align {
            Align::Left => DRAW_TEXT_FORMAT(0),
            Align::Center => DT_CENTER,
            Align::Right => DT_RIGHT,
        };
        self.write(text, area, font, ink, align | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    /// Satu baris teks di tengah tinggi `area`.
    pub fn label(&mut self, text: &str, area: Rect, font: Font, ink: Ink, align: Align) {
        let align = match align {
            Align::Left => DRAW_TEXT_FORMAT(0),
            Align::Center => DT_CENTER,
            Align::Right => DT_RIGHT,
        };
        self.write(text, area, font, ink, align | DT_SINGLELINE | DT_END_ELLIPSIS | DT_VCENTER);
    }

    /// Teks yang turun ke baris berikutnya bila tidak muat.
    pub fn paragraph(&mut self, text: &str, area: Rect, font: Font, ink: Ink) {
        self.write(text, area, font, ink, DT_WORDBREAK);
    }

    fn write(&mut self, text: &str, area: Rect, font: Font, ink: Ink, format: DRAW_TEXT_FORMAT) {
        let bounds = self.to_pixels(area);
        let size = (bounds.right - bounds.left, bounds.bottom - bounds.top);
        let [left, top, right, bottom] = self.clip;
        let hidden =
            bounds.left >= right || bounds.right <= left || bounds.top >= bottom || bounds.bottom <= top;
        if text.is_empty() || hidden || size.0 <= 0 || size.1 <= 0 {
            return;
        }
        let key = key(text, font, [size.0, size.1, format.0 as i32]);
        let mut written = self.written.remove(&key).unwrap_or_else(|| self.trace(text, size, font, format));
        written.turn = self.turn;
        let start = (bounds.left + written.x, bounds.top + written.y);
        let height = written.cover.len() as i32 / written.width.max(1);
        let strength = (ink.1.clamp(0.0, 1.0) * 256.0) as u32;
        let columns = start.0.max(left)..(start.0 + written.width).min(right);
        for row in start.1.max(top)..(start.1 + height).min(bottom) {
            if columns.is_empty() {
                break;
            }
            let from = ((row - start.1) * written.width + columns.start - start.0) as usize;
            let covers = &written.cover[from..from + columns.len()];
            let begin = (row * self.width + columns.start) as usize;
            for (pixel, cover) in self.pixels[begin..begin + columns.len()].iter_mut().zip(covers) {
                if *cover > 0 {
                    *pixel = over(*pixel, ink.0, (u32::from(*cover) * strength) >> 8);
                }
            }
        }
        self.written.insert(key, written);
    }

    /// Menulis sekali dengan GDI di sudut penampungnya, lalu menyalin kepekatannya.
    fn trace(&mut self, text: &str, size: (i32, i32), font: Font, format: DRAW_TEXT_FORMAT) -> Written {
        self.select(font);
        let (wide, high) = (size.0.min(self.width) as usize, size.1.min(self.height) as usize);
        let width = self.width as usize;
        // Aman: penampungnya sebesar kanvas, dan GDI sudah selesai menulis setelah `GdiFlush`.
        let surface = unsafe { std::slice::from_raw_parts_mut(self.surface, self.pixels.len()) };
        for row in 0..high {
            surface[row * width..][..wide].fill(0);
        }
        let mut letters: Vec<u16> = text.encode_utf16().collect();
        let mut bounds = RECT { left: 0, top: 0, right: size.0, bottom: size.1 };
        unsafe {
            DrawTextW(self.device, &mut letters, &mut bounds, format | DT_NOPREFIX);
            GdiFlush().ok().ok();
        }
        // Huruf putih di atas hitam: terangnya sama dengan seberapa penuh piksel itu terisi.
        let lit = |row: usize, column: usize| surface[row * width + column] as u8;
        let (mut x, mut y, mut right, mut bottom) = (wide, high, 0, 0);
        for row in 0..high {
            let line = &surface[row * width..][..wide];
            let Some(first) = line.iter().position(|pixel| pixel & 0xFF > 0) else { continue };
            let last = line.iter().rposition(|pixel| pixel & 0xFF > 0).unwrap_or(first);
            (x, right) = (x.min(first), right.max(last + 1));
            (y, bottom) = (y.min(row), row + 1);
        }
        let (x, right) = (x.min(right), right);
        let cover = (y..bottom).flat_map(|row| (x..right).map(move |column| (row, column)));
        Written {
            x: x as i32,
            y: y.min(bottom) as i32,
            width: (right - x) as i32,
            cover: cover.map(|(row, column)| lit(row, column)).collect(),
            turn: self.turn,
        }
    }

    /// Lebar dan tinggi satu baris teks, dalam piksel logis.
    pub fn measure(&mut self, text: &str, font: Font) -> (f32, f32) {
        self.bounds(text, font, 0.0, DT_SINGLELINE)
    }

    pub fn paragraph_height(&mut self, text: &str, font: Font, width: f32) -> f32 {
        self.bounds(text, font, width, DT_WORDBREAK).1
    }

    fn bounds(&mut self, text: &str, font: Font, width: f32, format: DRAW_TEXT_FORMAT) -> (f32, f32) {
        // GDI membaca di luar batas bila teksnya kosong.
        if text.is_empty() {
            return (0.0, 0.0);
        }
        let key = key(text, font, [(width * self.scale) as i32, format.0 as i32, 0]);
        if let Some(known) = self.measured.get(&key) {
            return *known;
        }
        self.select(font);
        let mut area = RECT { right: (width * self.scale) as i32, ..Default::default() };
        let mut letters: Vec<u16> = text.encode_utf16().collect();
        unsafe { DrawTextW(self.device, &mut letters, &mut area, format | DT_CALCRECT | DT_NOPREFIX) };
        let size = (area.right as f32 / self.scale, area.bottom as f32 / self.scale);
        self.measured.insert(key, size);
        size
    }

    fn to_pixels(&self, area: Rect) -> RECT {
        let at = |value: f32| (value * self.scale).round() as i32;
        RECT { left: at(area.x), top: at(area.y), right: at(area.x + area.w), bottom: at(area.y + area.h) }
    }

    fn select(&mut self, font: Font) {
        let known = self.fonts.iter().find(|(one, _)| *one == font).map(|(_, handle)| *handle);
        let handle = known.unwrap_or_else(|| {
            let height = -(font.size * self.scale).round() as i32;
            let handle = unsafe {
                CreateFontW(
                    height,
                    0,
                    0,
                    0,
                    font.weight,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    ANTIALIASED_QUALITY,
                    0,
                    self.face,
                )
            };
            self.fonts.push((font, handle));
            handle
        });
        // Huruf besar sedikit dirapatkan, seperti judul di versi web.
        let tighter = if font.size >= 24.0 { -(font.size * self.scale * 0.012).round() as i32 } else { 0 };
        unsafe {
            SelectObject(self.device, handle.into());
            SetTextCharacterExtra(self.device, tighter);
        }
    }

    /// Mengirim gambarnya ke jendela biasa.
    pub fn show(&self, target: HDC) -> Result<()> {
        unsafe {
            std::ptr::copy_nonoverlapping(self.pixels.as_ptr(), self.surface, self.pixels.len());
            GdiFlush().ok().ok();
            BitBlt(target, 0, 0, self.width, self.height, Some(self.device), 0, 0, SRCCOPY)
        }
    }

    /// Mengirim gambarnya ke jendela berlapis. `at` kosong berarti letaknya tidak berubah.
    pub fn present(&self, window: HWND, at: Option<(i32, i32)>, alpha: f32) -> Result<()> {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        let position = at.map(|(x, y)| POINT { x, y });
        let size = SIZE { cx: self.width, cy: self.height };
        unsafe {
            std::ptr::copy_nonoverlapping(self.pixels.as_ptr(), self.surface, self.pixels.len());
            UpdateLayeredWindow(
                window,
                None,
                position.as_ref().map(std::ptr::from_ref),
                Some(&size),
                Some(self.device),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.device, self.original);
            DeleteObject(self.bitmap.into()).ok().ok();
            DeleteDC(self.device).ok().ok();
            // Huruf yang masih terpilih tidak bisa dihapus, jadi dihapus setelah perangkatnya.
            for (_, font) in &self.fonts {
                DeleteObject((*font).into()).ok().ok();
            }
        }
    }
}

/// Seberapa penuh setiap piksel terisi garis, dihitung sekali sebelum diwarnai supaya sambungannya tidak menebal.
struct Mask {
    bounds: [i32; 4],
    cover: Vec<f32>,
}

impl Mask {
    fn new(bounds: [i32; 4]) -> Self {
        let size = (bounds[2] - bounds[0]) as usize * (bounds[3] - bounds[1]) as usize;
        Self { bounds, cover: vec![0.0; size] }
    }

    fn line(&mut self, points: &[(f32, f32)], thickness: f32) {
        let half = thickness / 2.0;
        let [left, top, right, bottom] = self.bounds;
        let single = [points[0], points[0]];
        let pairs = if points.len() == 1 { single.windows(2) } else { points.windows(2) };
        for pair in pairs {
            let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let length = (dx * dx + dy * dy).max(1e-6);
            let reach = half + 1.0;
            let span = |a: f32, b: f32, least: i32, most: i32| {
                ((a.min(b) - reach).floor() as i32).max(least)..((a.max(b) + reach).ceil() as i32).min(most)
            };
            for row in span(ay, by, top, bottom) {
                for column in span(ax, bx, left, right) {
                    let (px, py) = (column as f32 + 0.5 - ax, row as f32 + 0.5 - ay);
                    let along = ((px * dx + py * dy) / length).clamp(0.0, 1.0);
                    let distance = ((px - along * dx).powi(2) + (py - along * dy).powi(2)).sqrt();
                    let share = (half + 0.5 - distance).clamp(0.0, 1.0);
                    let at = ((row - top) * (right - left) + column - left) as usize;
                    self.cover[at] = self.cover[at].max(share);
                }
            }
        }
    }
}

/// Merata-ratakan piksel asal yang tertutup setiap piksel tujuan.
fn fit(picture: &Picture, width: usize, height: usize) -> Vec<u8> {
    let mut result = Vec::with_capacity(width * height * 4);
    let range = |at: usize, count: usize, source: usize| {
        let start = at * source / count;
        start..((at + 1) * source).div_ceil(count).clamp(start + 1, source)
    };
    for row in 0..height {
        for column in 0..width {
            let mut sum = [0u32; 4];
            let mut count = 0;
            for y in range(row, height, picture.height) {
                for x in range(column, width, picture.width) {
                    let index = (y * picture.width + x) * 4;
                    for (total, part) in sum.iter_mut().zip(&picture.pixels[index..index + 4]) {
                        *total += u32::from(*part);
                    }
                    count += 1;
                }
            }
            result.extend(sum.map(|total| (total / count) as u8));
        }
    }
    result
}

/// Menumpuk warna di atas piksel yang warnanya sudah dikalikan transparansinya.
#[inline]
fn over(below: u32, color: u32, alpha: u32) -> u32 {
    let alpha = alpha.min(255);
    let keep = 255 - alpha;
    let color = 0xFF00_0000 | color;
    // Dua kanal dihitung sekaligus. Hasilnya sama persis dengan pembagian 255 yang dibulatkan.
    let mix = |below: u32, above: u32| {
        let sum = (below & 0x00FF_00FF) * keep + (above & 0x00FF_00FF) * alpha + 0x0080_0080;
        (sum + (sum >> 8 & 0x00FF_00FF)) >> 8 & 0x00FF_00FF
    };
    mix(below >> 8, color >> 8) << 8 | mix(below, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_mix_like_glass() {
        assert_eq!(over(0, 0xFF_FFFF, 255), 0xFFFF_FFFF);
        assert_eq!(over(0xFF00_0000, 0xFF_FFFF, 128), 0xFF80_8080);
        assert_eq!(over(0, 0xFF_0000, 0), 0);
        for (below, above, alpha) in [(0u32, 255u32, 77u32), (200, 13, 128), (255, 0, 1), (90, 91, 254)] {
            let exact = ((below * (255 - alpha) + above * alpha) as f32 / 255.0).round() as u32;
            assert_eq!(over(0xFF00_0000 | below, above, alpha) & 0xFF, exact);
        }
        // Satu tingkat transparansi tetap menerima klik di jendela berlapis.
        assert_eq!(over(0, 0, 1) >> 24, 1);
    }

    #[test]
    fn shapes_have_round_corners_and_stay_inside_the_canvas() {
        let mut canvas = Canvas::new(40, 20, 1.0).unwrap();
        canvas.fill(Rect::new(0.0, 0.0, 40.0, 20.0), 6.0, Ink(0xFF_FFFF, 1.0));
        let at = |canvas: &Canvas, x: usize, y: usize| canvas.pixels()[y * 40 + x] >> 24;
        assert_eq!((at(&canvas, 0, 0), at(&canvas, 20, 10), at(&canvas, 20, 0)), (0, 255, 255));
        canvas.clear();
        canvas.fill(Rect::new(-50.0, -50.0, 500.0, 500.0), 0.0, Ink(0, 1.0));
        assert!(canvas.pixels().iter().all(|pixel| pixel >> 24 == 255));
    }

    #[test]
    fn text_is_drawn_and_measured_at_the_screen_scale() {
        let font = Font { size: 14.0, weight: 400 };
        let mut canvas = Canvas::new(200, 60, 2.0).unwrap();
        let (wide, high) = canvas.measure("339M token", font);
        assert!(wide > 50.0 && wide < 100.0 && high > 14.0 && high < 24.0, "{wide} {high}");
        canvas.text("339M token", Rect::new(0.0, 0.0, 100.0, 30.0), font, Ink(0xFF_FFFF, 1.0), Align::Left);
        assert!(canvas.pixels().iter().any(|pixel| pixel >> 24 > 200));
        assert_eq!(canvas.measure("", font), (0.0, 0.0));
        let one = canvas.paragraph_height("satu dua tiga empat lima", font, 1000.0);
        assert!(canvas.paragraph_height("satu dua tiga empat lima", font, 60.0) > 2.0 * one);
    }
}
