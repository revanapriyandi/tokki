//! Wajah maskot, sama dengan `paint.ts` dan `expressions.ts` di antarmuka web.

use std::f32::consts::PI;

use super::pen::{FACE, Fill, Path, Pen, Rgba, ink, mixed};
use super::{Emotion, Kind, Mood};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Eyes {
    Open,
    Arc,
    Shut,
    Cross,
    Heart,
    Half,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mouth {
    Cat,
    Grin,
    Small,
    Wave,
    Frown,
    Open,
    Pout,
    Smirk,
    Deadpan,
}

#[derive(Debug, Clone, Copy)]
struct Expression {
    eyes: Eyes,
    mouth: Mouth,
    /// Besar pupil dibanding iris.
    pupil: f32,
    size: f32,
    /// Kemiringan alis: positif cemas, negatif marah, nol tanpa alis.
    brow: f32,
    blush: f32,
    tear: bool,
}

struct Style {
    eye_x: f32,
    eye_y: f32,
    line: u32,
    /// Meme punya hidung 3D sendiri.
    nose: Option<u32>,
    whiskers: bool,
}

fn style(kind: Kind, coat: &str) -> Style {
    let (line, nose) = match coat {
        "white" => (0x4a3640, 0xff8fa3),
        "gray" => (0x2f2a3a, 0xff9db0),
        "orange" => (0x54281c, 0xff8f8f),
        _ => (0xf7dfe4, 0xff9db0),
    };
    let (eye_x, eye_y) = match kind {
        Kind::Boss => (118.0, 228.0),
        Kind::Meme => (128.0, 196.0),
        Kind::Rabbit => (118.0, 240.0),
        _ => (116.0, 236.0),
    };
    let is_meme = kind == Kind::Meme;
    Style {
        eye_x,
        eye_y,
        line: if is_meme { 0x5b3527 } else { line },
        nose: (!is_meme).then_some(nose),
        whiskers: matches!(kind, Kind::Cool | Kind::Cute),
    }
}

fn expression(kind: Kind, emotion: Emotion) -> Expression {
    use Emotion::*;
    let base = |mouth, pupil, blush| Expression {
        eyes: Eyes::Open,
        mouth,
        pupil,
        size: 1.0,
        brow: 0.0,
        blush,
        tear: false,
    };
    match kind {
        // Gaya keren menahan diri: matanya tajam, mulutnya hemat, dan tidak ada pipi merona.
        Kind::Cool => {
            let cool = base(Mouth::Smirk, 0.3, 0.0);
            match emotion {
                Calm => cool,
                Happy => Expression { mouth: Mouth::Grin, pupil: 0.5, ..cool },
                Love => Expression { eyes: Eyes::Arc, blush: 0.55, ..cool },
                Curious => Expression { pupil: 0.55, size: 1.08, mouth: Mouth::Small, ..cool },
                Surprised => Expression { pupil: 0.16, size: 1.16, mouth: Mouth::Open, ..cool },
                Worried => Expression { pupil: 0.45, brow: 0.28, mouth: Mouth::Wave, ..cool },
                Panic => Expression { pupil: 0.14, size: 1.16, brow: 0.36, mouth: Mouth::Open, ..cool },
                Angry => Expression { pupil: 0.16, brow: -0.5, mouth: Mouth::Pout, ..cool },
                Sad => Expression { pupil: 0.6, brow: 0.4, mouth: Mouth::Frown, ..cool },
                Dizzy => Expression { eyes: Eyes::Cross, mouth: Mouth::Wave, ..cool },
                Bored => Expression { eyes: Eyes::Half, mouth: Mouth::Small, ..cool },
                Sleep => Expression { eyes: Eyes::Shut, mouth: Mouth::Small, ..cool },
            }
        }
        // Bos jarang menunjukkan perasaan, jadi perubahan kecil pun terasa berarti.
        Kind::Boss => {
            let boss = base(Mouth::Deadpan, 0.09, 0.0);
            match emotion {
                Calm => boss,
                Happy => Expression { eyes: Eyes::Arc, mouth: Mouth::Smirk, ..boss },
                Love => Expression { eyes: Eyes::Arc, blush: 0.7, ..boss },
                Curious => Expression { pupil: 0.4, ..boss },
                Surprised => Expression { pupil: 0.62, size: 1.12, mouth: Mouth::Open, ..boss },
                Worried => Expression { pupil: 0.3, brow: 0.26, mouth: Mouth::Wave, ..boss },
                Panic => Expression { pupil: 0.16, size: 1.14, brow: 0.36, mouth: Mouth::Open, ..boss },
                Angry => Expression { pupil: 0.12, brow: -0.5, mouth: Mouth::Pout, ..boss },
                Sad => Expression { pupil: 0.5, brow: 0.38, mouth: Mouth::Frown, tear: true, ..boss },
                Dizzy => Expression { eyes: Eyes::Cross, mouth: Mouth::Wave, ..boss },
                Bored => Expression { eyes: Eyes::Half, ..boss },
                Sleep => Expression { eyes: Eyes::Shut, ..boss },
            }
        }
        // Wajahnya hampir tidak berubah, dan di situlah lucunya.
        Kind::Meme => {
            let meme = base(Mouth::Deadpan, 0.84, 0.0);
            match emotion {
                Calm => meme,
                Happy => Expression { eyes: Eyes::Arc, mouth: Mouth::Grin, ..meme },
                Love => Expression { eyes: Eyes::Heart, mouth: Mouth::Small, ..meme },
                Curious => Expression { pupil: 0.94, size: 1.12, ..meme },
                Surprised => Expression { pupil: 0.5, size: 1.25, mouth: Mouth::Open, ..meme },
                Worried => Expression { brow: 0.3, mouth: Mouth::Wave, ..meme },
                Panic => {
                    Expression { pupil: 0.4, size: 1.3, brow: 0.36, mouth: Mouth::Open, tear: true, ..meme }
                }
                Angry => Expression { pupil: 0.6, brow: -0.5, mouth: Mouth::Pout, ..meme },
                Sad => Expression { pupil: 0.95, brow: 0.42, mouth: Mouth::Frown, tear: true, ..meme },
                Dizzy => Expression { eyes: Eyes::Cross, mouth: Mouth::Wave, ..meme },
                Bored => Expression { eyes: Eyes::Half, ..meme },
                Sleep => Expression { eyes: Eyes::Shut, mouth: Mouth::Small, ..meme },
            }
        }
        _ => {
            let calm = base(Mouth::Cat, 0.72, 0.45);
            match emotion {
                Calm => calm,
                Happy => Expression { eyes: Eyes::Arc, mouth: Mouth::Grin, blush: 1.0, ..calm },
                Love => Expression { eyes: Eyes::Heart, blush: 1.0, ..calm },
                Curious => Expression { pupil: 0.86, size: 1.1, mouth: Mouth::Small, ..calm },
                Surprised => Expression { pupil: 0.42, size: 1.14, mouth: Mouth::Open, ..calm },
                Worried => Expression { pupil: 0.8, brow: 0.32, mouth: Mouth::Wave, blush: 0.3, ..calm },
                Panic => Expression {
                    pupil: 0.34,
                    size: 1.14,
                    brow: 0.42,
                    mouth: Mouth::Open,
                    blush: 0.2,
                    tear: true,
                    ..calm
                },
                Angry => Expression {
                    pupil: 0.55,
                    size: 0.96,
                    brow: -0.62,
                    mouth: Mouth::Pout,
                    blush: 0.8,
                    ..calm
                },
                Sad => Expression {
                    pupil: 0.88,
                    size: 1.05,
                    brow: 0.46,
                    mouth: Mouth::Frown,
                    tear: true,
                    ..calm
                },
                Dizzy => Expression { eyes: Eyes::Cross, mouth: Mouth::Wave, ..calm },
                Bored => Expression { eyes: Eyes::Half, mouth: Mouth::Small, ..calm },
                Sleep => Expression { eyes: Eyes::Shut, mouth: Mouth::Small, blush: 0.7, ..calm },
            }
        }
    }
}

fn iris(kind: Kind, mood: Mood) -> u32 {
    match (kind, mood) {
        (Kind::Boss, _) => 0xefdcd6,
        (Kind::Meme, _) => 0xa59a62,
        (Kind::Rabbit, _) => 0xc2607f,
        (Kind::Cool, Mood::Calm | Mood::Sleep) => 0x39e6a0,
        (Kind::Cool, Mood::Warn) => 0xffb02e,
        (Kind::Cool, Mood::Critical) => 0xff3d4f,
        (_, Mood::Calm | Mood::Sleep) => 0xffc93d,
        (_, Mood::Warn) => 0xff9a3d,
        (_, Mood::Critical) => 0xff6b78,
    }
}

/// Yang menentukan isi wajah. Dilukis ulang hanya bila salah satunya berubah.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shown {
    emotion: Emotion,
    iris: u32,
    gaze: (f32, f32),
    open: f32,
    tear: f32,
}

pub struct Face {
    kind: Kind,
    style: Style,
    shown: Option<Shown>,
    pub pen: Pen,
}

impl Face {
    pub fn new(kind: Kind, coat: &str, side: usize) -> Self {
        Self { kind, style: style(kind, coat), shown: None, pen: Pen::new(side) }
    }

    /// Mengembalikan benar bila wajahnya dilukis ulang.
    pub fn update(&mut self, emotion: Emotion, mood: Mood, look: (f32, f32), open: f32, time: f32) -> bool {
        let steps = |value: f32, count: f32| (value * count).round() / count;
        let expression = expression(self.kind, emotion);
        let shown = Shown {
            emotion,
            iris: iris(self.kind, mood),
            gaze: (steps(look.0, 24.0), steps(look.1, 24.0)),
            open: steps(open, 8.0),
            tear: if expression.tear { steps(time, 30.0) } else { 0.0 },
        };
        if self.shown == Some(shown) {
            return false;
        }
        self.shown = Some(shown);
        self.pen.clear();
        paint(&mut self.pen, self.kind, &self.style, expression, &shown);
        true
    }
}

fn paint(pen: &mut Pen, kind: Kind, style: &Style, expression: Expression, shown: &Shown) {
    let middle = FACE / 2.0;
    let line = ink(style.line, 1.0);
    for side in [-1.0, 1.0] {
        let x = middle + side * style.eye_x;
        blush(pen, x + side * 34.0, style.eye_y + 78.0, expression.blush);
        if style.whiskers {
            whiskers(pen, middle + side * 148.0, style.eye_y + 74.0, side, line);
        }
        eye(pen, (x, style.eye_y), side, kind, line, expression, shown);
        if expression.brow != 0.0 {
            let high = if expression.brow < 0.0 { 66.0 } else { 82.0 } * expression.size;
            pen.within((x, style.eye_y - high), side * expression.brow, (1.0, 1.0), |pen| {
                pen.stroke(&Path::from(-20.0, 0.0).curve(0.0, -7.0, 20.0, 0.0), 9.0, line);
            });
        }
        if expression.tear {
            tear(pen, x + side * 26.0, style.eye_y + 48.0, shown.tear + side * 0.4);
        }
    }
    if let Some(color) = style.nose {
        let (x, y) = (middle, style.eye_y + 58.0);
        let path = Path::from(x - 11.0, y - 6.0)
            .curve(x, y - 11.0, x + 11.0, y - 6.0)
            .curve(x + 7.0, y + 7.0, x, y + 8.0)
            .curve(x - 7.0, y + 7.0, x - 11.0, y - 6.0);
        pen.fill(&path, &Fill::Solid(ink(color, 1.0)), None);
    }
    pen.within((middle, style.eye_y + 74.0), 0.0, (1.0, 1.0), |pen| mouth(pen, expression.mouth, line));
}

fn eye(
    pen: &mut Pen,
    at: (f32, f32),
    side: f32,
    kind: Kind,
    line: Rgba,
    expression: Expression,
    shown: &Shown,
) {
    let Expression { eyes, size, pupil, .. } = expression;
    let plain = (1.0, 1.0);
    match eyes {
        Eyes::Arc => pen.within(at, 0.0, plain, |pen| {
            pen.stroke(&Path::arc(0.0, 20.0, 40.0, PI * 1.13, PI * 1.87), 11.0, line);
        }),
        Eyes::Shut => pen.within(at, 0.0, plain, |pen| {
            pen.stroke(&Path::arc(0.0, -14.0, 40.0, PI * 0.14, PI * 0.86), 11.0, line);
        }),
        Eyes::Cross => pen.within(at, 0.0, plain, |pen| {
            for lean in [-27.0, 27.0] {
                pen.stroke(&Path::from(-27.0, -lean).line(27.0, lean), 11.0, line);
            }
        }),
        Eyes::Heart => pen.within(at, 0.0, plain, |pen| heart(pen, 58.0)),
        Eyes::Open | Eyes::Half => {
            let half = eyes == Eyes::Half;
            pen.within(at, 0.0, (size, size * shown.open.max(0.05)), |pen| {
                match kind {
                    Kind::Cool => sharp_eye(pen, side, shown.iris, pupil, shown.gaze),
                    Kind::Boss => return lounge_eye(pen, side, shown.iris, pupil, shown.gaze, half),
                    Kind::Meme => pen.within((0.0, 0.0), 0.0, (0.82, 0.66), |pen| {
                        open_eye(pen, side, shown.iris, pupil, shown.gaze);
                    }),
                    _ => open_eye(pen, side, shown.iris, pupil, shown.gaze),
                }
                if half {
                    let shrink = if kind == Kind::Meme { (0.82, 0.66) } else { plain };
                    pen.within((0.0, 0.0), 0.0, shrink, |pen| {
                        pen.erase(&Path::rect(-70.0, -80.0, 140.0, 76.0));
                        pen.stroke(&Path::from(-47.0, -3.0).line(47.0, -3.0), 10.0, line);
                    });
                }
            });
        }
    }
}

fn oval(pen: &mut Pen, x: f32, y: f32, wide: f32, high: f32, color: Rgba, clip: Option<&Path>) {
    pen.fill(&Path::ellipse(x, y, wide, high, 0.0), &Fill::Solid(color), clip);
}

fn white(alpha: f32) -> Rgba {
    ink(0xffffff, alpha)
}

/// Mata besar berkilau: iris terang di bawah, pupil bulat, dan dua pantulan cahaya.
fn open_eye(pen: &mut Pen, side: f32, iris: u32, pupil: f32, look: (f32, f32)) {
    let (wide, high) = (50.0, 58.0);
    oval(pen, 0.0, 0.0, wide + 5.0, high + 5.0, ink(0x120d14, 1.0), None);
    let stops =
        [(0.0, mixed(iris, 0.52, 0x2a1420)), (0.5, ink(iris, 1.0)), (1.0, mixed(iris, 0.45, 0xffffff))];
    let inside = Path::ellipse(0.0, 0.0, wide, high, 0.0);
    pen.fill(&inside, &Fill::Down(-high, high, stops), None);
    let (x, y) = (look.0 * 13.0, look.1 * 11.0);
    oval(pen, x, y, wide * pupil, high * pupil, ink(0x0d090f, 1.0), Some(&inside));
    // Pendar di bagian bawah membuat mata terlihat basah.
    let low = high * 0.72;
    let glow = Fill::Around((x, low), 4.0, 44.0, [white(0.5), white(0.0)]);
    pen.fill(&Path::ellipse(x, low, 44.0, 30.0, 0.0), &glow, Some(&inside));
    oval(pen, -15.0 + x * 0.35, -23.0 + y * 0.35, 17.0, 20.0, white(1.0), None);
    oval(pen, 19.0 + x * 0.35, 21.0 + y * 0.35, 8.0, 9.0, white(0.9), None);
    oval(pen, 22.0 - side * 4.0, -14.0, 4.5, 5.0, white(0.75), None);
}

/// Mata almon yang sudut luarnya naik, dengan kelopak tebal dan pendar di sekelilingnya.
fn sharp_eye(pen: &mut Pen, side: f32, iris: u32, pupil: f32, look: (f32, f32)) {
    let outline = Path::from(-side * 50.0, 17.0)
        .curve(-side * 14.0, -29.0, side * 58.0, -33.0)
        .curve(side * 56.0, 26.0, side * 6.0, 34.0)
        .curve(-side * 28.0, 36.0, -side * 50.0, 17.0);
    pen.glow(&outline, ink(iris, 1.0), 26.0);
    let stops =
        [(0.0, mixed(iris, 0.58, 0x2a0f10)), (0.45, ink(iris, 1.0)), (1.0, mixed(iris, 0.4, 0xffffff))];
    pen.fill(&outline, &Fill::Down(-34.0, 36.0, stops), None);
    let (x, y) = (side * 5.0 + look.0 * 15.0, 2.0 + look.1 * 7.0);
    oval(pen, x, y, 34.0 * pupil, 36.0, ink(0x0b070c, 1.0), Some(&outline));
    oval(pen, -8.0 + look.0 * 5.0, -7.0, 8.0, 9.0, white(0.95), None);
    let lid = Path::from(-side * 53.0, 17.0).curve(-side * 14.0, -32.0, side * 64.0, -38.0);
    pen.stroke(&lid, 11.0, ink(0x08060a, 1.0));
}

/// Tatapan malas: iris pucat, celah pupil tipis, dan kelopak yang memotong separuh mata.
fn lounge_eye(pen: &mut Pen, side: f32, iris: u32, pupil: f32, look: (f32, f32), sleepy: bool) {
    let lid = if sleepy { 6.0 } else { -14.0 };
    let outline = Path::from(-side * 50.0, lid + 9.0)
        .curve(0.0, lid - 5.0, side * 54.0, lid - 3.0)
        .curve(side * 50.0, 38.0, side * 4.0, 40.0)
        .curve(-side * 42.0, 38.0, -side * 50.0, lid + 9.0);
    let stops =
        [(0.0, mixed(iris, 0.62, 0x3a2530)), (0.35, ink(iris, 1.0)), (1.0, mixed(iris, 0.7, 0xffffff))];
    pen.fill(&outline, &Fill::Down(lid, 40.0, stops), None);
    let (x, y) = (look.0 * 17.0, 10.0 + look.1 * 6.0);
    oval(pen, x, y, 40.0 * pupil, 34.0, ink(0x1b1218, 1.0), Some(&outline));
    oval(pen, look.0 * 10.0 + 19.0, lid + 17.0, 10.0, 6.0, white(0.95), Some(&outline));
    let upper = Path::from(-side * 55.0, lid + 11.0).curve(0.0, lid - 7.0, side * 60.0, lid - 5.0);
    pen.stroke(&upper, 9.0, ink(0x08060a, 1.0));
}

fn heart(pen: &mut Pen, size: f32) {
    let path = Path::from(0.0, size * 0.72)
        .bezier((-size * 1.35, -size * 0.12), (-size * 0.62, -size * 1.02), (0.0, -size * 0.34))
        .bezier((size * 0.62, -size * 1.02), (size * 1.35, -size * 0.12), (0.0, size * 0.72));
    pen.fill(&path, &Fill::Solid(ink(0xff5d86, 1.0)), None);
    let shine = Path::ellipse(-size * 0.36, -size * 0.32, size * 0.15, size * 0.2, 0.5);
    pen.fill(&shine, &Fill::Solid(white(0.85)), None);
}

fn blush(pen: &mut Pen, x: f32, y: f32, strength: f32) {
    if strength > 0.0 {
        let pink = |alpha: f32| ink(0xff7896, alpha);
        let fill = Fill::Around((x, y), 2.0, 40.0, [pink(0.62 * strength), pink(0.0)]);
        pen.fill(&Path::rect(x - 40.0, y - 40.0, 80.0, 80.0), &fill, None);
    }
}

fn whiskers(pen: &mut Pen, x: f32, y: f32, side: f32, color: Rgba) {
    for (offset, rise) in [(-12.0, -5.0), (12.0, 6.0)] {
        let top = y + offset;
        let path = Path::from(x, top).curve(x + side * 24.0, top + rise * 0.2, x + side * 48.0, top + rise);
        pen.stroke(&path, 5.0, color);
    }
}

fn mouth(pen: &mut Pen, shape: Mouth, line: Rgba) {
    let solid = |color: u32| Fill::Solid(ink(color, 1.0));
    match shape {
        Mouth::Cat => {
            let path = Path::from(-26.0, -1.0).curve(-14.0, 17.0, 0.0, 0.0).curve(14.0, 17.0, 26.0, -1.0);
            pen.stroke(&path, 7.0, line);
        }
        Mouth::Grin => {
            let path = Path::from(-25.0, 0.0)
                .curve(0.0, 9.0, 25.0, 0.0)
                .curve(21.0, 36.0, 0.0, 37.0)
                .curve(-21.0, 36.0, -25.0, 0.0);
            pen.fill(&path, &solid(0x8e2a45), None);
            pen.fill(&Path::ellipse(0.0, 28.0, 13.0, 8.0, 0.0), &solid(0xff8fa3), None);
            // Gigi taring kecil, dengan garis tepi seperti di versi web.
            let tooth = Path::from(9.0, 4.0).line(20.0, 2.0).line(14.0, 14.0);
            pen.fill(&tooth, &solid(0xffffff), None);
            pen.stroke(&tooth, 7.0, line);
        }
        Mouth::Open => {
            let path = Path::ellipse(0.0, 16.0, 12.0, 16.0, 0.0);
            pen.fill(&path, &solid(0x8e2a45), None);
            pen.within((0.0, 16.0), 0.0, (1.0, 1.0), |pen| {
                let around = (0..=48).fold(Path::from(12.0, 0.0), |path, step| {
                    let (sin, cos) = (step as f32 / 48.0 * PI * 2.0).sin_cos();
                    path.line(cos * 12.0, sin * 16.0)
                });
                pen.stroke(&around, 7.0, line);
            });
        }
        Mouth::Deadpan => {
            let path = Path::from(0.0, -4.0)
                .line(0.0, 7.0)
                .jump(-27.0, 15.0)
                .curve(-9.0, 15.0, 0.0, 7.0)
                .curve(9.0, 15.0, 25.0, 12.0);
            pen.stroke(&path, 5.5, line);
        }
        Mouth::Smirk => {
            pen.stroke(&Path::from(-20.0, 7.0).curve(2.0, 17.0, 28.0, -5.0), 7.0, line);
            pen.fill(&Path::from(8.0, 11.0).line(18.0, 7.0).line(15.0, 21.0), &solid(0xffffff), None);
        }
        Mouth::Small => pen.stroke(&Path::from(-9.0, 6.0).curve(0.0, 14.0, 9.0, 6.0), 7.0, line),
        Mouth::Wave => {
            let path = Path::from(-24.0, 10.0).curve(-12.0, 0.0, 0.0, 9.0).curve(12.0, 18.0, 24.0, 8.0);
            pen.stroke(&path, 7.0, line);
        }
        Mouth::Frown => pen.stroke(&Path::from(-17.0, 18.0).curve(0.0, 0.0, 17.0, 18.0), 7.0, line),
        Mouth::Pout => pen.stroke(&Path::from(-13.0, 14.0).curve(0.0, 4.0, 13.0, 14.0), 7.0, line),
    }
}

fn tear(pen: &mut Pen, x: f32, y: f32, time: f32) {
    let fall = (time * 0.55).rem_euclid(1.0);
    let size = 11.0 * (fall * 4.0).min(1.0) * ((1.0 - fall) * 5.0).min(1.0);
    let top = y + fall * 66.0;
    let path = Path::from(x, top - size * 1.9).curve(x + size * 1.3, top, x, top + size).curve(
        x - size * 1.3,
        top,
        x,
        top - size * 1.9,
    );
    pen.fill(&path, &Fill::Solid(ink(0x9adcff, 1.0)), None);
}
