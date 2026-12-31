//! Ikon garis dari Lucide (lisensi ISC), ditulis sebagai jalur SVG dan digambar oleh kanvas sendiri.

/// Sisi kotak gambar setiap ikon.
pub const SIDE: f32 = 24.0;
pub const STROKE: f32 = 2.0;
/// Jumlah potongan garis untuk satu lengkungan.
const STEPS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Search,
    RefreshCw,
    Keyboard,
    Settings,
    Minus,
    Square,
    Copy,
    X,
    Sparkles,
    ArrowDown,
    ArrowUp,
    Download,
    Check,
    Plus,
    Circle,
    CircleCheck,
    CircleDashed,
    CircleOff,
    Hourglass,
    AlarmClock,
    Ban,
    CloudOff,
    KeyRound,
    UserPlus,
    Unplug,
    Trash,
    ArrowRightLeft,
    SlidersHorizontal,
    UsersRound,
    Bell,
    CircleDollarSign,
    Cat,
    ShieldCheck,
    CircleAlert,
    Sun,
    Moon,
    FolderOpen,
    Bubbles,
    Play,
    Pause,
    Info,
    ArrowLeft,
    ArrowRight,
    ArrowUpRight,
    ArrowDownRight,
    PanelBottom,
}

/// Bagian-bagiannya dipisah dengan `|`.
fn path(icon: Icon) -> &'static str {
    match icon {
        Icon::Search => "m21 21-4.34-4.34|M3 11a8 8 0 1 0 16 0a8 8 0 1 0 -16 0",
        Icon::RefreshCw => {
            "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8|M21 3v5h-5|M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16|M8 16H3v5"
        }
        Icon::Keyboard => {
            "M10 8h.01|M12 12h.01|M14 8h.01|M16 12h.01|M18 8h.01|M6 8h.01|M7 16h10|M8 12h.01|M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2z"
        }
        Icon::Settings => {
            "M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915|M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0"
        }
        Icon::Minus => "M5 12h14",
        Icon::Square => "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2z",
        Icon::Copy => {
            "M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2z|M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"
        }
        Icon::X => "M18 6 6 18|m6 6 12 12",
        Icon::Sparkles => {
            "M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z|M20 2v4|M22 4h-4|M2 20a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"
        }
        Icon::ArrowDown => "M12 5v14|m19 12-7 7-7-7",
        Icon::ArrowUp => "m5 12 7-7 7 7|M12 19V5",
        Icon::Download => "M12 15V3|M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4|m7 10 5 5 5-5",
        Icon::Check => "M20 6 9 17l-5-5",
        Icon::Plus => "M5 12h14|M12 5v14",
        Icon::Circle => "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0",
        Icon::CircleCheck => "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0|m16 9-5.5 5.5L8 12",
        Icon::CircleDashed => {
            "M10.1 2.182a10 10 0 0 1 3.8 0|M13.9 21.818a10 10 0 0 1-3.8 0|M17.609 3.721a10 10 0 0 1 2.69 2.7|M2.182 13.9a10 10 0 0 1 0-3.8|M20.279 17.609a10 10 0 0 1-2.7 2.69|M21.818 10.1a10 10 0 0 1 0 3.8|M3.721 6.391a10 10 0 0 1 2.7-2.69|M6.391 20.279a10 10 0 0 1-2.69-2.7"
        }
        Icon::CircleOff => "m2 2 20 20|M8.35 2.69A10 10 0 0 1 21.3 15.65|M19.08 19.08A10 10 0 1 1 4.92 4.92",
        Icon::Hourglass => {
            "M5 22h14|M5 2h14|M17 22v-4.172a2 2 0 0 0-.586-1.414L12 12l-4.414 4.414A2 2 0 0 0 7 17.828V22|M7 2v4.172a2 2 0 0 0 .586 1.414L12 12l4.414-4.414A2 2 0 0 0 17 6.172V2"
        }
        Icon::Ban => "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0|M4.929 4.929 19.07 19.071",
        Icon::CloudOff => {
            "M10.94 5.274A7 7 0 0 1 15.71 10h1.79a4.5 4.5 0 0 1 4.222 6.057|M18.796 18.81A4.5 4.5 0 0 1 17.5 19H9A7 7 0 0 1 5.79 5.78|m2 2 20 20"
        }
        Icon::KeyRound => {
            "M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4z|M16 7.5a0.5 0.5 0 1 0 1 0a0.5 0.5 0 1 0 -1 0"
        }
        Icon::UserPlus => {
            "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2|M5 7a4 4 0 1 0 8 0a4 4 0 1 0 -8 0|M19 8L19 14|M22 11L16 11"
        }
        Icon::Trash => {
            "M10 11v6|M14 11v6|M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6|M3 6h18|M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"
        }
        Icon::Unplug => {
            "m19 5 3-3|m2 22 3-3|M6.3 20.3a2.4 2.4 0 0 0 3.4 0L12 18l-6-6-2.3 2.3a2.4 2.4 0 0 0 0 3.4Z|M7.5 13.5 10 11|M10.5 16.5 13 14|m12 6 6 6 2.3-2.3a2.4 2.4 0 0 0 0-3.4l-2.6-2.6a2.4 2.4 0 0 0-3.4 0Z"
        }
        Icon::ArrowRightLeft => "m16 3 4 4-4 4|M20 7H4|m8 21-4-4 4-4|M4 17h16",
        Icon::SlidersHorizontal => {
            "M10 5H3|M12 19H3|M14 3v4|M16 17v4|M21 12h-9|M21 19h-5|M21 5h-7|M8 10v4|M8 12H3"
        }
        Icon::UsersRound => {
            "M18 21a8 8 0 0 0-16 0|M5 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0|M22 20c0-3.37-2-6.5-4-8a5 5 0 0 0-.45-8.3"
        }
        Icon::Bell => {
            "M10.268 21a2 2 0 0 0 3.464 0|M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"
        }
        Icon::CircleDollarSign => {
            "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0|M16 8h-6a2 2 0 1 0 0 4h4a2 2 0 1 1 0 4H8|M12 18V6"
        }
        Icon::PanelBottom => {
            "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z|M3 15h18"
        }
        Icon::Cat => {
            "M12 5c.67 0 1.35.09 2 .26 1.78-2 5.03-2.84 6.42-2.26 1.4.58-.42 7-.42 7 .57 1.07 1 2.24 1 3.44C21 17.9 16.97 21 12 21s-9-3-9-7.56c0-1.25.5-2.4 1-3.44 0 0-1.89-6.42-.5-7s4.72.23 6.5 2.23A9 9 0 0 1 12 5|M8 14v.5|M16 14v.5|M11.25 16.25h1.5L12 17z"
        }
        Icon::ShieldCheck => {
            "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z|m9 12 2 2 4-4"
        }
        Icon::Sun => {
            "M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0|M12 2v2|M12 20v2|M4.93 4.93l1.41 1.41|M17.66 17.66l1.41 1.41|M2 12h2|M20 12h2|M6.34 17.66l-1.41 1.41|M19.07 4.93l-1.41 1.41"
        }
        Icon::Info => "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0|M12 16v-4|M12 8h.01",
        Icon::Play => "M6 4l13 8-13 8z",
        Icon::Pause => "M14 5h4v14h-4z|M6 5h4v14h-4z",
        Icon::AlarmClock => {
            "M4 13a8 8 0 1 0 16 0 8 8 0 1 0-16 0|M12 9v4l2 2|M5 3l-3 3|M22 6l-3-3|M6.38 18.7l-2.38 2.3|M17.64 18.67l2.36 2.33"
        }
        Icon::Bubbles => {
            "M7 15.09a1.5 1.5 0 0 1 2 1.41|M15 8.5a3.5 3.5 0 1 0 7 0 3.5 3.5 0 1 0-7 0|M2 16.5a5.5 5.5 0 1 0 11 0 5.5 5.5 0 1 0-11 0|M5 4.5a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0"
        }
        Icon::FolderOpen => {
            "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"
        }
        Icon::Moon => "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9z",
        Icon::ArrowRight => "M5 12h14|m12 5 7 7-7 7",
        Icon::ArrowUpRight => "M7 7h10v10|M7 17 17 7",
        Icon::ArrowDownRight => "m7 7 10 10|M17 7v10H7",
        Icon::ArrowLeft => "M12 19l-7-7 7-7|M19 12H5",
        Icon::CircleAlert => "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0|M12 8v4|M12 16h.01",
    }
}

/// Garis-garis sebuah ikon, masing-masing berupa titik yang dilewatinya.
pub fn lines(icon: Icon) -> Vec<Vec<(f32, f32)>> {
    let mut reader = Reader { text: path(icon).as_bytes(), at: 0 };
    let mut lines: Vec<Vec<(f32, f32)>> = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    let mut command = b'M';
    let mut control = (0.0, 0.0);
    while let Some(next) = reader.peek() {
        // Setiap bagian ikon dimulai lagi dari sudut kotaknya.
        if next == b'|' {
            reader.at += 1;
            (x, y) = (0.0, 0.0);
            continue;
        }
        if next.is_ascii_alphabetic() {
            command = next;
            reader.at += 1;
        }
        let relative = command.is_ascii_lowercase();
        let (left, top) = if relative { (x, y) } else { (0.0, 0.0) };
        match command.to_ascii_uppercase() {
            b'M' => {
                (x, y) = (left + reader.number(), top + reader.number());
                lines.push(vec![(x, y)]);
                // Pasangan angka berikutnya setelah M berarti garis lurus.
                command = if relative { b'l' } else { b'L' };
                continue;
            }
            b'Z' => {
                if let Some(line) = lines.last_mut() {
                    (x, y) = line[0];
                    line.push((x, y));
                }
                continue;
            }
            _ => {}
        }
        let Some(line) = lines.last_mut() else { break };
        match command.to_ascii_uppercase() {
            b'L' => (x, y) = (left + reader.number(), top + reader.number()),
            b'H' => x = left + reader.number(),
            b'V' => y = top + reader.number(),
            // S melanjutkan lengkungan sebelumnya, jadi titik kendali pertamanya adalah cerminannya.
            b'C' | b'S' => {
                let smooth = command.eq_ignore_ascii_case(&b'S');
                let mut point = || (left + reader.number(), top + reader.number());
                let from = (x, y);
                let a = if smooth { (2.0 * x - control.0, 2.0 * y - control.1) } else { point() };
                let (b, to) = (point(), point());
                control = b;
                for step in 1..STEPS {
                    let t = step as f32 / STEPS as f32;
                    let u = 1.0 - t;
                    let mix = |p: f32, a: f32, b: f32, q: f32| {
                        u * u * u * p + 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * q
                    };
                    line.push((mix(from.0, a.0, b.0, to.0), mix(from.1, a.1, b.1, to.1)));
                }
                (x, y) = to;
            }
            b'A' => {
                let radius = reader.number();
                reader.number();
                reader.number();
                let (large, sweep) = (reader.flag(), reader.flag());
                let to = (left + reader.number(), top + reader.number());
                arc(line, (x, y), to, radius, large, sweep);
                (x, y) = to;
            }
            other => unreachable!("perintah jalur {}", other as char),
        }
        line.push((x, y));
    }
    lines
}

/// Semua lengkungan Lucide berasal dari lingkaran, jadi satu jari-jari sudah cukup.
fn arc(line: &mut Vec<(f32, f32)>, from: (f32, f32), to: (f32, f32), radius: f32, large: bool, sweep: bool) {
    let (hx, hy) = ((to.0 - from.0) / 2.0, (to.1 - from.1) / 2.0);
    let half = (hx * hx + hy * hy).sqrt();
    let radius = radius.max(half);
    let rise = (radius * radius - half * half).max(0.0).sqrt() / half.max(1e-6);
    let side = if large == sweep { -1.0 } else { 1.0 };
    let (cx, cy) = (from.0 + hx - side * hy * rise, from.1 + hy + side * hx * rise);
    let start = (from.1 - cy).atan2(from.0 - cx);
    let mut turn = (to.1 - cy).atan2(to.0 - cx) - start;
    let full = std::f32::consts::TAU;
    if sweep && turn < 0.0 {
        turn += full;
    } else if !sweep && turn > 0.0 {
        turn -= full;
    }
    let count = STEPS * 2;
    for step in 1..count {
        let angle = start + turn * step as f32 / count as f32;
        line.push((cx + radius * angle.cos(), cy + radius * angle.sin()));
    }
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<u8> {
        while matches!(self.text.get(self.at), Some(b' ' | b',')) {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }

    /// Angka bisa menempel tanpa spasi, misalnya `.5-.5` atau `2.3.4`.
    fn number(&mut self) -> f32 {
        self.peek();
        let start = self.at;
        let mut dotted = false;
        while let Some(&byte) = self.text.get(self.at) {
            match byte {
                b'-' if self.at == start => {}
                b'.' if !dotted => dotted = true,
                b'0'..=b'9' => {}
                _ => break,
            }
            self.at += 1;
        }
        std::str::from_utf8(&self.text[start..self.at]).ok().and_then(|text| text.parse().ok()).unwrap_or(0.0)
    }

    /// Penanda lengkungan selalu satu angka dan bisa menempel dengan angka berikutnya.
    fn flag(&mut self) -> bool {
        let on = self.peek() == Some(b'1');
        self.at += 1;
        on
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curve_stays_inside_the_box() {
        let all = [
            Icon::Settings,
            Icon::Cat,
            Icon::PanelBottom,
            Icon::X,
            Icon::KeyRound,
            Icon::Unplug,
            Icon::Trash,
            Icon::CircleCheck,
            Icon::RefreshCw,
        ];
        assert_eq!(lines(Icon::X), [[(18.0, 6.0), (6.0, 18.0)], [(6.0, 6.0), (18.0, 18.0)]]);
        for icon in all {
            let lines = lines(icon);
            assert!(lines.len() > 1, "{icon:?}");
            for (x, y) in lines.into_iter().flatten() {
                assert!((0.0..=SIDE).contains(&x) && (0.0..=SIDE).contains(&y), "{icon:?} {x} {y}");
            }
        }
    }
}
