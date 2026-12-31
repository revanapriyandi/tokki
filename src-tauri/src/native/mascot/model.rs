//! Membaca model yang diekspor dari Three.js: susunan benda, bentuk, dan bahannya.

use super::{Kind, Mood};

/// Matriks 4 kali 4 yang ditulis kolom demi kolom, seperti Three.js.
pub type Mat = [f32; 16];

const MAGIC: i32 = 0x4d4f_4b54;
/// Ukuran satu titik: letak 16 bit, arah 8 bit, letak gambar 16 bit, dan warna corak.
pub const POINT: usize = 20;

#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub at: [f32; 3],
    pub turn: [f32; 4],
    pub scale: [f32; 3],
}

pub struct Node {
    parent: Option<usize>,
    pub rest: Place,
    pub name: String,
}

pub struct Shape {
    pub middle: [f32; 3],
    pub reach: f32,
    pub points: Vec<u8>,
    pub corners: Vec<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Plain,
    Toon,
    Standard,
    Outline,
    Fur,
    Scarf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Map {
    None,
    Shadow,
    Face,
}

/// Warna bahan yang mengikuti limit, bukan warna bulunya.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glow {
    None,
    /// Warna keadaan, dan seberapa kuat pendarnya.
    Mood(f32),
    /// Telinga kelinci: warna tingkat pemakaian satu akun.
    Level(usize),
}

#[derive(Debug, Clone, Copy)]
pub struct Paint {
    pub color: [f32; 3],
    pub emissive: [f32; 3],
    pub tip: [f32; 3],
}

pub struct Mesh {
    pub node: usize,
    /// Kosong untuk isi gelas, yang bentuknya mengikuti sisa limit.
    pub shape: Option<usize>,
    pub material: Material,
    /// 0 depan, 1 belakang, 2 keduanya.
    pub side: usize,
    pub transparent: bool,
    pub depth_write: bool,
    pub tone: bool,
    pub map: Map,
    order: i32,
    pub opacity: f32,
    pub rough: f32,
    pub metal: f32,
    pub extra: [f32; 2],
    pub glow: Glow,
    pub paint: Paint,
}

pub struct Model {
    pub nodes: Vec<Node>,
    pub shapes: Vec<Shape>,
    pub meshes: Vec<Mesh>,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(head)
    }
    fn int(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn size(&mut self) -> Option<usize> {
        usize::try_from(self.int()?).ok()
    }
    fn floats<const N: usize>(&mut self) -> Option<[f32; N]> {
        let bytes = self.take(N * 4)?;
        Some(std::array::from_fn(|at| f32::from_le_bytes(bytes[at * 4..at * 4 + 4].try_into().unwrap())))
    }
    fn text(&mut self) -> Option<String> {
        let count = self.size()?;
        String::from_utf8(self.take(count)?.to_vec()).ok()
    }
}

fn bytes(kind: Kind) -> &'static [u8] {
    match kind {
        Kind::Cool => include_bytes!("../assets/cool.model.zst"),
        Kind::Cute => include_bytes!("../assets/cute.model.zst"),
        Kind::Meme => include_bytes!("../assets/meme.model.zst"),
        Kind::Rabbit => include_bytes!("../assets/rabbit.model.zst"),
        Kind::Boss | Kind::Sticker => include_bytes!("../assets/boss.model.zst"),
    }
}

/// Urutan warna di dalam berkas model.
fn coat_index(coat: &str) -> usize {
    ["black", "white", "gray", "orange"].iter().position(|name| *name == coat).unwrap_or(0)
}

pub fn load(kind: Kind, coat: &str) -> Option<Model> {
    let model = read(&zstd::decode_all(bytes(kind)).ok()?, coat_index(coat))?;
    if kind != Kind::Sticker {
        return Some(model);
    }
    // Stiker hanya memakai panggung dan bayangannya. Lembar gambarnya disusun sendiri oleh penggambar.
    let shadow = |mesh: &Mesh| mesh.map == Map::Shadow;
    Some(Model { meshes: model.meshes.into_iter().filter(shadow).collect(), ..model })
}

fn read(bytes: &[u8], coat: usize) -> Option<Model> {
    let mut from = Reader(bytes);
    if from.int()? != MAGIC {
        return None;
    }
    let nodes = (0..from.size()?)
        .map(|_| {
            let parent = usize::try_from(from.int()?).ok();
            let rest = Place { at: from.floats()?, turn: from.floats()?, scale: from.floats()? };
            Some(Node { parent, rest, name: from.text()? })
        })
        .collect::<Option<Vec<_>>>()?;
    let shapes = (0..from.size()?)
        .map(|_| {
            let (middle, [reach]) = (from.floats()?, from.floats()?);
            let (points, corners) = (from.size()?, from.size()?);
            let points = from.take(points * POINT)?.to_vec();
            let raw = from.take(corners.next_multiple_of(2) * 2)?;
            let corners =
                raw.as_chunks::<2>().0[..corners].iter().map(|two| u16::from_le_bytes(*two)).collect();
            Some(Shape { middle, reach, points, corners })
        })
        .collect::<Option<Vec<_>>>()?;
    let (count, coats) = (from.size()?, from.size()?);
    let mut meshes = (0..count)
        .map(|_| {
            let (node, shape) = (from.size()?, usize::try_from(from.int()?).ok());
            let material = match from.int()? {
                0 => Material::Plain,
                1 => Material::Toon,
                2 => Material::Standard,
                3 => Material::Outline,
                4 => Material::Fur,
                _ => Material::Scarf,
            };
            let side = from.size()?.min(2);
            let [transparent, depth_write, tone] = [from.int()? == 1, from.int()? == 1, from.int()? == 1];
            let map = match from.int()? {
                0 => Map::None,
                1 => Map::Shadow,
                _ => Map::Face,
            };
            let order = from.int()?;
            let [opacity, rough, metal, first, second] = from.floats()?;
            let glow = match from.text()?.as_str() {
                "mood" => Glow::Mood(0.0),
                "lamp" => Glow::Mood(1.4),
                "heart" => Glow::Mood(0.45),
                "level-1" => Glow::Level(0),
                "level1" => Glow::Level(1),
                _ => Glow::None,
            };
            let paints = (0..coats)
                .map(|_| Some(Paint { color: from.floats()?, emissive: from.floats()?, tip: from.floats()? }))
                .collect::<Option<Vec<_>>>()?;
            let paint = *paints.get(coat).or(paints.first())?;
            let extra = [first, second];
            Some(Mesh {
                node,
                shape,
                material,
                side,
                transparent,
                depth_write,
                tone,
                map,
                order,
                opacity,
                rough,
                metal,
                extra,
                glow,
                paint,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    // Yang padat dulu, lalu yang tembus pandang menurut urutannya.
    meshes.sort_by_key(|mesh| (mesh.transparent, mesh.order));
    Some(Model { nodes, shapes, meshes })
}

impl Model {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.name == name)
    }

    /// Pengecilan seluruh tubuhnya di atas panggung.
    pub fn fit(&self) -> f32 {
        let stage = self.find("group").and_then(|group| self.nodes[group].parent);
        stage.map_or(1.0, |stage| self.nodes[stage].rest.scale[0])
    }

    /// Letak akhir setiap benda. Induk selalu tersimpan sebelum anaknya.
    pub fn world(&self, places: &[Place]) -> Vec<Mat> {
        let mut world: Vec<Mat> = Vec::with_capacity(places.len());
        for (node, place) in self.nodes.iter().zip(places) {
            let own = place.matrix();
            world.push(node.parent.map_or(own, |parent| mul(&world[parent], &own)));
        }
        world
    }
}

impl Place {
    pub fn matrix(&self) -> Mat {
        let [x, y, z, w] = self.turn;
        let [a, b, c] = self.scale;
        [
            (1.0 - 2.0 * (y * y + z * z)) * a,
            2.0 * (x * y + z * w) * a,
            2.0 * (x * z - y * w) * a,
            0.0,
            2.0 * (x * y - z * w) * b,
            (1.0 - 2.0 * (x * x + z * z)) * b,
            2.0 * (y * z + x * w) * b,
            0.0,
            2.0 * (x * z + y * w) * c,
            2.0 * (y * z - x * w) * c,
            (1.0 - 2.0 * (x * x + y * y)) * c,
            0.0,
            self.at[0],
            self.at[1],
            self.at[2],
            1.0,
        ]
    }
}

/// Putaran dari tiga sudut dengan urutan XYZ, seperti `Euler` di Three.js.
pub fn turned(x: f32, y: f32, z: f32) -> [f32; 4] {
    let ((sx, cx), (sy, cy), (sz, cz)) = ((x / 2.0).sin_cos(), (y / 2.0).sin_cos(), (z / 2.0).sin_cos());
    [
        sx * cy * cz + cx * sy * sz,
        cx * sy * cz - sx * cy * sz,
        cx * cy * sz + sx * sy * cz,
        cx * cy * cz - sx * sy * sz,
    ]
}

/// Putaran `b` lalu `a`.
pub fn combined(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

pub fn mul(a: &Mat, b: &Mat) -> Mat {
    std::array::from_fn(|at| (0..4).map(|k| a[k * 4 + at % 4] * b[at / 4 * 4 + k]).sum())
}

/// Bendanya tercermin, jadi sisi depan dan belakangnya tertukar.
pub fn flipped(m: &Mat) -> bool {
    let first = m[0] * (m[5] * m[10] - m[6] * m[9]);
    let second = m[4] * (m[1] * m[10] - m[2] * m[9]);
    first - second + m[8] * (m[1] * m[6] - m[2] * m[5]) < 0.0
}

/// Gambar yang diperbesar dari telapaknya, setinggi sepersepuluh jendela dari bawah.
pub fn grown(camera: &Mat, by: f32) -> Mat {
    const SOLE: f32 = -0.8;
    let mut out = *camera;
    for row in 0..4 {
        out[row * 4] *= by;
        out[row * 4 + 1] = camera[row * 4 + 1] * by + camera[row * 4 + 3] * SOLE * (1.0 - by);
    }
    out
}

/// Kamera yang sama dengan `stage.ts`: sudut pandang 28,5 derajat dari depan, sedikit di atas.
pub fn camera(aspect: f32) -> Mat {
    let (eye, to) = ([0.0_f32, 1.38, 5.6], [0.0_f32, 1.09, 0.0]);
    let unit = |v: [f32; 3]| {
        let length = v.iter().map(|part| part * part).sum::<f32>().sqrt();
        v.map(|part| part / length)
    };
    let z = unit([eye[0] - to[0], eye[1] - to[1], eye[2] - to[2]]);
    let x = unit([z[2], 0.0, -z[0]]);
    let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
    let away = |v: [f32; 3]| -(v[0] * eye[0] + v[1] * eye[1] + v[2] * eye[2]);
    let view =
        [x[0], y[0], z[0], 0.0, x[1], y[1], z[1], 0.0, x[2], y[2], z[2], 0.0, away(x), away(y), away(z), 1.0];
    let near_far = (0.1_f32, 30.0_f32);
    let focal = 1.0 / 14.25_f32.to_radians().tan();
    let depth = near_far.1 / (near_far.0 - near_far.1);
    let mut project = [0.0; 16];
    project[0] = focal / aspect;
    project[5] = focal;
    project[10] = depth;
    project[11] = -1.0;
    project[14] = near_far.0 * depth;
    mul(&project, &view)
}

/// Satu satuan adegan dalam bagian dari tinggi gambarnya, di jarak maskot berdiri.
pub const UNIT: f32 = 0.352;

pub const fn rgb(color: u32) -> [f32; 3] {
    [(color >> 16 & 255) as f32 / 255.0, (color >> 8 & 255) as f32 / 255.0, (color & 255) as f32 / 255.0]
}

/// Warna layar menjadi terang yang sebenarnya, untuk dihitung bersama cahaya.
pub fn linear(color: u32) -> [f32; 3] {
    rgb(color).map(|part| if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) })
}

pub fn mood_color(mood: Mood) -> u32 {
    match mood {
        Mood::Calm | Mood::Sleep => 0x46d483,
        Mood::Warn => 0xffb938,
        Mood::Critical => 0xff5a5a,
    }
}

/// Lengkung mangkuk gelas, sama dengan `BOWL` di `outfit.ts`.
const BOWL: [[f32; 2]; 6] =
    [[0.012, 0.0], [0.075, 0.025], [0.125, 0.085], [0.14, 0.16], [0.13, 0.25], [0.108, 0.34]];
const LIP: f32 = 0.34;
const RINGS: usize = 16;
const TURNS: usize = 36;

fn bowl_radius(height: f32) -> f32 {
    let next = BOWL.iter().position(|[_, y]| *y >= height).unwrap_or(BOWL.len() - 1);
    if next == 0 {
        return BOWL[0][0];
    }
    let ([r0, y0], [r1, y1]) = (BOWL[next - 1], BOWL[next]);
    r0 + (height - y0) / (y1 - y0) * (r1 - r0)
}

/// Isi gelas untuk sisa limit `left`, dibulatkan ke 25 tingkat.
pub fn wine_level(left: f32) -> u32 {
    (left.clamp(0.0, 1.0) * 25.0).round() as u32
}

/// Tinggi permukaan minuman dan jari-jarinya.
pub fn wine_surface(level: u32) -> (f32, f32) {
    let height = 0.012 + level as f32 / 25.0 * LIP * 0.78;
    (height + 0.006, bowl_radius(height) * 0.94)
}

pub fn wine(level: u32) -> Shape {
    let height = wine_surface(level).0 - 0.006;
    let rings: Vec<[f32; 2]> = (0..RINGS)
        .map(|ring| {
            let y = ring as f32 / (RINGS - 1) as f32 * height;
            [bowl_radius(y) * 0.94, y + 0.006]
        })
        .collect();
    let reach = 0.4;
    let mut points = Vec::with_capacity((TURNS + 1) * RINGS * POINT);
    for turn in 0..=TURNS {
        let (sin, cos) = (turn as f32 / TURNS as f32 * std::f32::consts::TAU).sin_cos();
        for (at, [radius, y]) in rings.iter().enumerate() {
            let (below, above) = (rings[at.saturating_sub(1)], rings[(at + 1).min(RINGS - 1)]);
            let (rise, spread) = (above[1] - below[1], above[0] - below[0]);
            let length = rise.hypot(spread).max(1e-6);
            for part in [radius * sin, *y, radius * cos, 0.0] {
                points.extend(((part / reach * 32767.0).round() as i16).to_le_bytes());
            }
            for part in [rise / length * sin, -spread / length, rise / length * cos, 0.0] {
                points.push((part * 127.0).round() as i8 as u8);
            }
            points.extend([0, 0, 0, 0, 255, 255, 255, 255]);
        }
    }
    let mut corners = Vec::new();
    for turn in 0..TURNS {
        for ring in 0..RINGS - 1 {
            let a = (turn * RINGS + ring) as u16;
            let b = a + RINGS as u16;
            corners.extend([a, b, a + 1, b + 1, a + 1, b]);
        }
    }
    Shape { middle: [0.0; 3], reach, points, corners }
}
