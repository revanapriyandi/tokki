//! Kanvas transparan kecil. Bentuk digambar sendiri dengan tepi halus, dan hurufnya oleh GDI.
//!
//! GDI sudah dimuat Windows untuk setiap program, jadi cara ini tidak memuat driver grafis.

use std::ffi::c_void;

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS,
    DRAW_TEXT_FORMAT, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_WORDBREAK, DeleteDC, DeleteObject, DrawTextW, GdiFlush, HBITMAP, HDC, HFONT, HGDIOBJ,
    OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{Result, w};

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
            })
        }
    }

    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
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
        self.shape(area, 1.0, ink, |distance| (0.5 - distance).clamp(0.0, 1.0), radius);
    }

    /// Garis tepi di sisi dalam persegi.
    pub fn stroke(&mut self, area: Rect, radius: f32, thickness: f32, ink: Ink) {
        let thickness = thickness * self.scale;
        let cover = move |distance: f32| {
            (0.5 - distance).clamp(0.0, 1.0) * (distance + thickness + 0.5).clamp(0.0, 1.0)
        };
        self.shape(area, 1.0, ink, cover, radius);
    }

    /// Bayangan yang memudar sejauh `blur` di luar persegi.
    pub fn shadow(&mut self, area: Rect, radius: f32, blur: f32, ink: Ink) {
        let reach = blur * self.scale;
        let cover = move |distance: f32| {
            let near = (1.0 - distance.max(0.0) / reach).clamp(0.0, 1.0);
            near * near
        };
        self.shape(area, reach, ink, cover, radius);
    }

    /// `cover` menerima jarak ke tepi dalam piksel layar, negatif di dalam bentuk.
    fn shape(&mut self, area: Rect, reach: f32, ink: Ink, cover: impl Fn(f32) -> f32, radius: f32) {
        let s = self.scale;
        let (x, y, w, h) = (area.x * s, area.y * s, area.w * s, area.h * s);
        if w <= 0.0 || h <= 0.0 || ink.1 <= 0.0 {
            return;
        }
        let radius = (radius * s).min(w / 2.0).min(h / 2.0);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let (hx, hy) = (w / 2.0 - radius, h / 2.0 - radius);
        let bound = |value: f32, most: i32| (value as i32).clamp(0, most);
        let (left, right) =
            (bound((x - reach).floor(), self.width), bound((x + w + reach).ceil(), self.width));
        let (top, bottom) =
            (bound((y - reach).floor(), self.height), bound((y + h + reach).ceil(), self.height));
        for row in top..bottom {
            let dy = (row as f32 + 0.5 - cy).abs() - hy;
            for column in left..right {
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

    /// Gambar persegi berpiksel BGRA yang warnanya sudah dikalikan transparansinya.
    pub fn image(&mut self, source: &[u8], side: usize, area: Rect, alpha: f32) {
        let s = self.scale;
        let (x, y) = ((area.x * s).round() as i32, (area.y * s).round() as i32);
        let (w, h) = ((area.w * s).round() as i32, (area.h * s).round() as i32);
        let strength = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        for row in (y.max(0)..(y + h).min(self.height)).map(|row| row - y) {
            for column in (x.max(0)..(x + w).min(self.width)).map(|column| column - x) {
                let from = |at: i32, length: i32| (at as usize * side / length as usize).min(side - 1);
                let index = (from(row, h) * side + from(column, w)) * 4;
                let part = |offset: usize| u32::from(source[index + offset]) * strength / 255;
                let pixel = &mut self.pixels[((y + row) * self.width + x + column) as usize];
                let keep = 255 - part(3);
                let mix = |shift: u32, offset: usize| {
                    ((*pixel >> shift & 0xFF) * keep / 255 + part(offset)) << shift
                };
                *pixel = mix(0, 0) | mix(8, 1) | mix(16, 2) | mix(24, 3);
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

    /// Teks yang turun ke baris berikutnya bila tidak muat.
    pub fn paragraph(&mut self, text: &str, area: Rect, font: Font, ink: Ink) {
        self.write(text, area, font, ink, DT_WORDBREAK);
    }

    fn write(&mut self, text: &str, area: Rect, font: Font, ink: Ink, format: DRAW_TEXT_FORMAT) {
        let mut bounds = self.to_pixels(area);
        let shown = RECT {
            left: bounds.left.clamp(0, self.width),
            top: bounds.top.clamp(0, self.height),
            right: bounds.right.clamp(0, self.width),
            bottom: bounds.bottom.clamp(0, self.height),
        };
        if text.is_empty() || shown.left >= shown.right || shown.top >= shown.bottom {
            return;
        }
        self.select(font);
        let columns = shown.left as usize..shown.right as usize;
        let width = self.width as usize;
        // Aman: penampungnya sebesar kanvas, dan GDI sudah selesai menulis setelah `GdiFlush`.
        let surface = unsafe { std::slice::from_raw_parts_mut(self.surface, self.pixels.len()) };
        for row in shown.top as usize..shown.bottom as usize {
            surface[row * width..][columns.clone()].fill(0);
        }
        let mut letters: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            DrawTextW(self.device, &mut letters, &mut bounds, format | DT_NOPREFIX);
            GdiFlush().ok().ok();
        }
        for row in shown.top as usize..shown.bottom as usize {
            for column in columns.clone() {
                // Huruf putih di atas hitam: terangnya sama dengan seberapa penuh piksel itu terisi.
                let cover = surface[row * width + column] & 0xFF;
                if cover > 0 {
                    let pixel = &mut self.pixels[row * width + column];
                    *pixel = over(*pixel, ink.0, (cover as f32 * ink.1).round() as u32);
                }
            }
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
        self.select(font);
        let mut area = RECT { right: (width * self.scale) as i32, ..Default::default() };
        let mut letters: Vec<u16> = text.encode_utf16().collect();
        unsafe { DrawTextW(self.device, &mut letters, &mut area, format | DT_CALCRECT | DT_NOPREFIX) };
        (area.right as f32 / self.scale, area.bottom as f32 / self.scale)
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
                    w!("Segoe UI"),
                )
            };
            self.fonts.push((font, handle));
            handle
        });
        unsafe { SelectObject(self.device, handle.into()) };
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

/// Menumpuk warna di atas piksel yang warnanya sudah dikalikan transparansinya.
fn over(below: u32, color: u32, alpha: u32) -> u32 {
    let alpha = alpha.min(255);
    let keep = 255 - alpha;
    let mix = |shift: u32| {
        let old = below >> shift & 0xFF;
        let new = color >> shift & 0xFF;
        ((old * keep + new * alpha + 127) / 255) << shift
    };
    let opacity = alpha + ((below >> 24) * keep + 127) / 255;
    opacity << 24 | mix(16) | mix(8) | mix(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_mix_like_glass() {
        assert_eq!(over(0, 0xFF_FFFF, 255), 0xFFFF_FFFF);
        assert_eq!(over(0xFF00_0000, 0xFF_FFFF, 128), 0xFF80_8080);
        assert_eq!(over(0, 0xFF_0000, 0), 0);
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
        let one = canvas.paragraph_height("satu dua tiga empat lima", font, 1000.0);
        assert!(canvas.paragraph_height("satu dua tiga empat lima", font, 60.0) > 2.0 * one);
    }
}
