//! Pena kecil untuk melukis wajah maskot: isian, garis bulat, gradasi, dan pendar dengan tepi halus.

use super::model::{linear, rgb};

/// Ukuran bidang lukis yang dipakai semua koordinat wajah.
pub const FACE: f32 = 512.0;
/// Setiap baris piksel diukur beberapa kali supaya tepinya halus.
const ROWS: usize = 4;

type Point = (f32, f32);
/// Merah, hijau, biru, dan kepekatan, masing-masing 0 sampai 1.
pub type Rgba = [f32; 4];

pub fn ink(color: u32, alpha: f32) -> Rgba {
    let [r, g, b] = rgb(color);
    [r, g, b, alpha]
}

/// Campuran dua warna di ruang OKLab, sama dengan `color-mix(in oklab, ...)`.
pub fn mixed(color: u32, share: f32, other: u32) -> Rgba {
    let lab = |color: u32| {
        let [r, g, b] = linear(color);
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        [
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        ]
    };
    let (one, two) = (lab(color), lab(other));
    let [l, a, b]: [f32; 3] = std::array::from_fn(|at| one[at] * share + two[at] * (1.0 - share));
    let x = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let y = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let z = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let shown = |part: f32| {
        let part = part.clamp(0.0, 1.0);
        if part <= 0.003_130_8 { part * 12.92 } else { 1.055 * part.powf(1.0 / 2.4) - 0.055 }
    };
    [
        shown(4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z),
        shown(-1.268_438 * x + 2.609_757_4 * y - 0.341_319_4 * z),
        shown(-0.004_196_086_3 * x - 0.703_418_6 * y + 1.707_614_7 * z),
        1.0,
    ]
}

pub enum Fill {
    Solid(Rgba),
    /// Dari atas ke bawah, dengan titik henti `(letak, warna)`.
    Down(f32, f32, [(f32, Rgba); 3]),
    /// Dari pusat ke luar: letak, jari-jari dalam dan luar, lalu kedua warnanya.
    Around(Point, f32, f32, [Rgba; 2]),
}

impl Fill {
    fn at(&self, (x, y): Point) -> Rgba {
        let mix = |a: Rgba, b: Rgba, share: f32| std::array::from_fn(|at| a[at] + (b[at] - a[at]) * share);
        match self {
            Self::Solid(color) => *color,
            Self::Down(from, to, stops) => {
                let at = ((y - from) / (to - from)).clamp(0.0, 1.0);
                let next = if at <= stops[1].0 { 1 } else { 2 };
                let (before, after) = (stops[next - 1], stops[next]);
                mix(before.1, after.1, ((at - before.0) / (after.0 - before.0)).clamp(0.0, 1.0))
            }
            Self::Around(middle, inner, outer, [first, second]) => {
                let away = (x - middle.0).hypot(y - middle.1);
                mix(*first, *second, ((away - inner) / (outer - inner)).clamp(0.0, 1.0))
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct Path(Vec<Vec<Point>>);

impl Path {
    pub fn from(x: f32, y: f32) -> Self {
        Self(vec![vec![(x, y)]])
    }

    pub fn ellipse(x: f32, y: f32, wide: f32, high: f32, turn: f32) -> Self {
        let (sin, cos) = turn.sin_cos();
        let round = |index: usize| {
            let (s, c) = (index as f32 / 48.0 * std::f32::consts::TAU).sin_cos();
            (x + c * wide * cos - s * high * sin, y + c * wide * sin + s * high * cos)
        };
        Self(vec![(0..48).map(round).collect()])
    }

    pub fn arc(x: f32, y: f32, radius: f32, from: f32, to: f32) -> Self {
        let round = |index: usize| {
            let (s, c) = (from + (to - from) * index as f32 / 24.0).sin_cos();
            (x + c * radius, y + s * radius)
        };
        Self(vec![(0..=24).map(round).collect()])
    }

    pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self(vec![vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]])
    }

    pub fn jump(mut self, x: f32, y: f32) -> Self {
        self.0.push(vec![(x, y)]);
        self
    }

    pub fn line(mut self, x: f32, y: f32) -> Self {
        if let Some(part) = self.0.last_mut() {
            part.push((x, y));
        }
        self
    }

    pub fn curve(self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        let from = self.end();
        let third = |a: f32, c: f32| a + (c - a) * 2.0 / 3.0;
        self.bezier((third(from.0, cx), third(from.1, cy)), (third(x, cx), third(y, cy)), (x, y))
    }

    pub fn bezier(mut self, one: Point, two: Point, to: Point) -> Self {
        let from = self.end();
        for step in 1..=16 {
            let t = step as f32 / 16.0;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self = self.line(
                a * from.0 + b * one.0 + c * two.0 + d * to.0,
                a * from.1 + b * one.1 + c * two.1 + d * to.1,
            );
        }
        self
    }

    fn end(&self) -> Point {
        self.0.last().and_then(|part| part.last()).copied().unwrap_or_default()
    }
}

/// Kepekatan setiap piksel di sebuah kotak.
struct Mask {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    cover: Vec<f32>,
}

impl Mask {
    fn at(&self, x: usize, y: usize) -> f32 {
        let inside = x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h;
        if inside { self.cover[(y - self.y) * self.w + x - self.x] } else { 0.0 }
    }
}

pub struct Pen {
    pub side: usize,
    /// Warna yang sudah dikalikan kepekatannya.
    pub pixels: Vec<[u8; 4]>,
    /// Pengali dan geseran menuju piksel, dengan urutan seperti kanvas web.
    place: [f32; 6],
}

impl Pen {
    pub fn new(side: usize) -> Self {
        let mut pen = Self { side, pixels: vec![[0; 4]; side * side], place: [0.0; 6] };
        pen.home();
        pen
    }

    pub fn clear(&mut self) {
        self.pixels.fill([0; 4]);
        self.home();
    }

    fn home(&mut self) {
        let scale = self.side as f32 / FACE;
        self.place = [scale, 0.0, 0.0, scale, 0.0, 0.0];
    }

    /// Menggambar dengan titik asal, putaran, dan pengecilan sendiri.
    pub fn within(&mut self, at: Point, turn: f32, scale: Point, draw: impl FnOnce(&mut Self)) {
        let before = self.place;
        let [a, b, c, d, e, f] = before;
        let (sin, cos) = turn.sin_cos();
        self.place = [
            (a * cos + c * sin) * scale.0,
            (b * cos + d * sin) * scale.0,
            (c * cos - a * sin) * scale.1,
            (d * cos - b * sin) * scale.1,
            a * at.0 + c * at.1 + e,
            b * at.0 + d * at.1 + f,
        ];
        draw(self);
        self.place = before;
    }

    fn pixel(&self, (x, y): Point) -> Point {
        let [a, b, c, d, e, f] = self.place;
        (a * x + c * y + e, b * x + d * y + f)
    }

    /// Kebalikan `pixel`, dipakai gradasi dan garis.
    fn local(&self, (x, y): Point) -> Point {
        let [a, b, c, d, e, f] = self.place;
        let area = a * d - b * c;
        let (x, y) = (x - e, y - f);
        ((d * x - c * y) / area, (a * y - b * x) / area)
    }

    fn frame(&self, points: impl Iterator<Item = Point>, spare: f32) -> (usize, usize, usize, usize) {
        let (mut left, mut top, mut right, mut bottom) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (x, y) in points {
            (left, top) = (left.min(x), top.min(y));
            (right, bottom) = (right.max(x), bottom.max(y));
        }
        let inside = |value: f32| value.clamp(0.0, self.side as f32) as usize;
        let (x, y) = (inside((left - spare).floor()), inside((top - spare).floor()));
        let (end_x, end_y) = (inside((right + spare).ceil()), inside((bottom + spare).ceil()));
        (x, y, end_x.saturating_sub(x), end_y.saturating_sub(y))
    }

    fn cover(&self, path: &Path, spare: f32) -> Mask {
        let parts: Vec<Vec<Point>> =
            path.0.iter().map(|part| part.iter().map(|point| self.pixel(*point)).collect()).collect();
        let (x, y, w, h) = self.frame(parts.iter().flatten().copied(), spare);
        let mut cover = vec![0.0; w * h];
        let mut hits: Vec<(f32, i32)> = Vec::new();
        for row in 0..h * ROWS {
            let level = y as f32 + (row as f32 + 0.5) / ROWS as f32;
            hits.clear();
            for part in &parts {
                for (index, from) in part.iter().enumerate() {
                    let to = part[(index + 1) % part.len()];
                    if (from.1 <= level) != (to.1 <= level) {
                        let at = from.0 + (level - from.1) / (to.1 - from.1) * (to.0 - from.0);
                        hits.push((at - x as f32, if to.1 > from.1 { 1 } else { -1 }));
                    }
                }
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            let line = &mut cover[row / ROWS * w..(row / ROWS + 1) * w];
            let mut wound = 0;
            for pair in hits.windows(2) {
                wound += pair[0].1;
                if wound == 0 {
                    continue;
                }
                let (from, to) = (pair[0].0.clamp(0.0, w as f32), pair[1].0.clamp(0.0, w as f32));
                let last = (to.ceil() as usize).min(w);
                for (at, part) in line[..last].iter_mut().enumerate().skip(from as usize) {
                    let width = to.min(at as f32 + 1.0) - from.max(at as f32);
                    *part += width.max(0.0) / ROWS as f32;
                }
            }
        }
        Mask { x, y, w, h, cover }
    }

    fn paint(&mut self, mask: &Mask, fill: &Fill, clip: Option<&Mask>) {
        for row in 0..mask.h {
            for column in 0..mask.w {
                let (x, y) = (mask.x + column, mask.y + row);
                let mut cover = mask.cover[row * mask.w + column].min(1.0);
                if let Some(clip) = clip {
                    cover *= clip.at(x, y).min(1.0);
                }
                if cover <= 0.0 {
                    continue;
                }
                let [r, g, b, a] = fill.at(self.local((x as f32 + 0.5, y as f32 + 0.5)));
                let alpha = a * cover;
                let pixel = &mut self.pixels[y * self.side + x];
                for (part, value) in pixel.iter_mut().zip([r, g, b, 1.0]) {
                    let now = f32::from(*part) * (1.0 - alpha) + value * alpha * 255.0;
                    *part = now.round() as u8;
                }
            }
        }
    }

    pub fn fill(&mut self, path: &Path, fill: &Fill, clip: Option<&Path>) {
        let clip = clip.map(|clip| self.cover(clip, 0.0));
        let mask = self.cover(path, 0.0);
        self.paint(&mask, fill, clip.as_ref());
    }

    /// Garis berujung dan bersudut bulat.
    pub fn stroke(&mut self, path: &Path, width: f32, color: Rgba) {
        let [a, b, c, d, ..] = self.place;
        let reach = width / 2.0;
        let spare = reach * a.hypot(b).max(c.hypot(d)) + 1.0;
        let area = a * d - b * c;
        for part in &path.0 {
            let (x, y, w, h) = self.frame(part.iter().map(|point| self.pixel(*point)), spare);
            let mut cover = vec![0.0; w * h];
            for (index, cover) in cover.iter_mut().enumerate() {
                let at = ((x + index % w) as f32 + 0.5, (y + index / w) as f32 + 0.5);
                let point = self.local(at);
                let (mut near, mut toward) = (f32::MAX, (0.0, 0.0));
                for pair in part.windows(2) {
                    let (along, from) = (
                        (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1),
                        (point.0 - pair[0].0, point.1 - pair[0].1),
                    );
                    let length = (along.0 * along.0 + along.1 * along.1).max(1e-9);
                    let t = ((from.0 * along.0 + from.1 * along.1) / length).clamp(0.0, 1.0);
                    let gap = (from.0 - along.0 * t, from.1 - along.1 * t);
                    let away = gap.0.hypot(gap.1);
                    if away < near {
                        (near, toward) = (away, gap);
                    }
                }
                // Jarak diukur sebelum dipipihkan, lalu diterjemahkan ke piksel menurut arahnya.
                let (gx, gy) = if near > 1e-6 { (toward.0 / near, toward.1 / near) } else { (0.0, 1.0) };
                let steep = ((d * gx - b * gy) / area).hypot((a * gy - c * gx) / area).max(1e-6);
                *cover = ((reach - near) / steep + 0.5).clamp(0.0, 1.0);
            }
            self.paint(&Mask { x, y, w, h, cover }, &Fill::Solid(color), None);
        }
    }

    /// Menghapus lukisan di dalam bentuk ini.
    pub fn erase(&mut self, path: &Path) {
        let mask = self.cover(path, 0.0);
        for row in 0..mask.h {
            for column in 0..mask.w {
                let keep = 1.0 - mask.cover[row * mask.w + column].min(1.0);
                let pixel = &mut self.pixels[(mask.y + row) * self.side + mask.x + column];
                *pixel = pixel.map(|part| (f32::from(part) * keep).round() as u8);
            }
        }
    }

    /// Pendar di sekeliling bentuk. `spread` adalah besar kaburnya di bidang lukis, tidak ikut dipipihkan.
    pub fn glow(&mut self, path: &Path, color: Rgba, spread: f32) {
        let sigma = spread / 2.0 * self.side as f32 / FACE;
        let mut mask = self.cover(path, sigma * 3.0);
        // Tiga kali perataan sederhana sudah menyerupai kabur Gauss.
        let radius = ((sigma * sigma * 4.0 + 1.0).sqrt() / 2.0 - 0.5).round().max(1.0) as usize;
        let (w, h) = (mask.w, mask.h);
        let mut line = Vec::new();
        for _ in 0..3 {
            for row in 0..h {
                smear(&mut mask.cover, row * w, 1, w, radius, &mut line);
            }
            for column in 0..w {
                smear(&mut mask.cover, column, w, h, radius, &mut line);
            }
        }
        self.paint(&mask, &Fill::Solid(color), None);
    }
}

/// Merata-ratakan satu baris atau kolom.
fn smear(cover: &mut [f32], start: usize, step: usize, count: usize, radius: usize, line: &mut Vec<f32>) {
    line.clear();
    line.extend((0..count).map(|at| cover[start + at * step]));
    let mut sum: f32 = line.iter().take(radius).sum();
    for at in 0..count {
        sum += line.get(at + radius).copied().unwrap_or(0.0);
        cover[start + at * step] = sum / (2 * radius + 1) as f32;
        sum -= if at >= radius { line[at - radius] } else { 0.0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_cover_the_pixels_they_should() {
        let mut pen = Pen::new(512);
        let red = ink(0xff0000, 1.0);
        pen.fill(&Path::rect(10.0, 10.0, 20.0, 20.5), &Fill::Solid(red), None);
        assert_eq!(pen.pixels[15 * 512 + 15], [255, 0, 0, 255]);
        assert_eq!(pen.pixels[30 * 512 + 15][3], 128);
        assert_eq!(pen.pixels[32 * 512 + 15][3], 0);
        pen.erase(&Path::rect(10.0, 10.0, 10.0, 40.0));
        assert_eq!((pen.pixels[15 * 512 + 15][3], pen.pixels[15 * 512 + 25][3]), (0, 255));

        pen.clear();
        pen.within((100.0, 100.0), 0.0, (1.0, 0.5), |pen| {
            pen.stroke(&Path::from(-20.0, 0.0).line(20.0, 0.0), 20.0, red);
        });
        // Garis setebal 20 yang dipipihkan separuh menjadi setebal 10.
        let tall = (0..512).filter(|y| pen.pixels[y * 512 + 100][3] > 127).count();
        assert_eq!(tall, 10);
    }

    #[test]
    fn colours_mix_like_the_browser() {
        let all = |color: Rgba| color.map(|part| (part * 255.0).round() as i32);
        let near = |a: [i32; 4], b: [i32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 1);
        assert!(near(all(mixed(0xff9a3d, 1.0, 0)), [255, 154, 61, 255]));
        // Separuh hitam dan separuh putih di OKLab adalah abu-abu 99.
        assert!(near(all(mixed(0xffffff, 0.5, 0x000000)), [99, 99, 99, 255]));
    }
}
