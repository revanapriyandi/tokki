//! Tepi atas jendela aplikasi lain sebagai tempat maskot berdiri. Yang dibaca hanya letak jendelanya,
//! bukan judul atau isinya.

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, IsIconic,
    IsWindowVisible, WINDOW_EX_STYLE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use windows::core::BOOL;

/// Satu jendela yang terlihat, dari yang paling depan.
#[derive(Debug, Clone, Copy)]
pub struct Pane {
    pub window: isize,
    pub area: RECT,
}

/// Bagian tepi atas sebuah jendela yang tidak tertutup jendela lain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ledge {
    pub window: isize,
    pub left: f32,
    pub right: f32,
    pub top: f32,
}

impl Ledge {
    pub fn holds(&self, x: f32) -> bool {
        (self.left..=self.right).contains(&x)
    }
}

fn attribute<T: Default>(window: HWND, which: i32) -> Option<T> {
    let mut value = T::default();
    let size = size_of::<T>() as u32;
    unsafe {
        DwmGetWindowAttribute(
            window,
            windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(which),
            (&raw mut value).cast(),
            size,
        )
    }
    .ok()?;
    Some(value)
}

/// Letak jendela tanpa bingkai tak terlihatnya. Kosong bila ditutup, diperkecil, atau di desktop virtual lain.
pub fn area_of(window: isize) -> Option<RECT> {
    let window = HWND(window as _);
    let is_shown = unsafe { IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() };
    if !is_shown || attribute::<u32>(window, DWMWA_CLOAKED.0).unwrap_or(0) != 0 {
        return None;
    }
    attribute(window, DWMWA_EXTENDED_FRAME_BOUNDS.0)
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

fn class_of(window: HWND) -> String {
    let mut name = [0; 32];
    let length = unsafe { GetClassNameW(window, &mut name) } as usize;
    String::from_utf16_lossy(&name[..length])
}

pub fn is_desktop(window: isize) -> bool {
    ["Progman", "WorkerW"].contains(&class_of(HWND(window as _)).as_str())
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    let panes = unsafe { &mut *(list.0 as *mut Vec<Pane>) };
    let Some(area) = area_of(window.0 as isize) else { return true.into() };
    // Desktop biasanya paling belakang. Saat desktop ditampilkan, jendela di belakangnya tidak terlihat.
    if is_desktop(window.0 as isize) {
        return false.into();
    }
    let style = WINDOW_EX_STYLE(unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32);
    let is_overlay = style.contains(WS_EX_TRANSPARENT | WS_EX_LAYERED) || style.contains(WS_EX_NOACTIVATE);
    let is_empty = area.right - area.left < 2 || area.bottom - area.top < 2;
    if !is_overlay && !is_empty && !style.contains(WS_EX_TOOLWINDOW) {
        panes.push(Pane { window: window.0 as isize, area });
    }
    true.into()
}

pub fn panes() -> Vec<Pane> {
    let mut panes: Vec<Pane> = Vec::new();
    // Juga melaporkan gagal saat pencariannya sengaja dihentikan.
    unsafe { EnumWindows(Some(collect), LPARAM(&raw mut panes as isize)) }.ok();
    panes
}

/// Tepi yang cukup lebar di dalam `work` dan masih menyisakan ruang setinggi `high` di atasnya.
pub fn ledges(panes: &[Pane], work: &RECT, high: f32, least: f32) -> Vec<Ledge> {
    let mut found = Vec::new();
    for (at, pane) in panes.iter().enumerate() {
        let top = pane.area.top;
        if (top as f32) < work.top as f32 + high || top >= work.bottom - 8 {
            continue;
        }
        let mut free = vec![(pane.area.left.max(work.left), pane.area.right.min(work.right))];
        for front in panes[..at].iter().map(|pane| pane.area) {
            if front.top < top + 8 && front.bottom > top {
                free = free
                    .into_iter()
                    .flat_map(|(left, right)| [(left, right.min(front.left)), (left.max(front.right), right)])
                    .filter(|(left, right)| left < right)
                    .collect();
            }
        }
        found.extend(free.into_iter().filter(|(left, right)| (right - left) as f32 >= least).map(
            |(left, right)| Ledge {
                window: pane.window,
                left: left as f32,
                right: right as f32,
                top: top as f32,
            },
        ));
    }
    found
}

/// Tepi pertama yang dilewati kaki di `x` saat turun dari `from` ke `to`.
pub fn crossed(ledges: &[Ledge], x: f32, from: f32, to: f32) -> Option<Ledge> {
    let hits = ledges.iter().filter(|ledge| ledge.holds(x) && ledge.top >= from - 1.0 && ledge.top <= to);
    hits.min_by(|a, b| a.top.total_cmp(&b.top)).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };

    fn pane(window: isize, left: i32, top: i32, right: i32, bottom: i32) -> Pane {
        Pane { window, area: RECT { left, top, right, bottom } }
    }

    fn found(panes: &[Pane]) -> Vec<(isize, f32, f32)> {
        ledges(panes, &WORK, 200.0, 100.0).iter().map(|one| (one.window, one.left, one.right)).collect()
    }

    #[test]
    fn only_the_visible_part_of_an_edge_can_be_stood_on() {
        let back = pane(2, 100, 400, 1100, 900);
        assert_eq!(found(&[back]), [(2, 100.0, 1100.0)]);
        // Jendela di depannya menutupi bagian tengah.
        assert_eq!(found(&[pane(1, 400, 300, 700, 600), back])[1..], [(2, 100.0, 400.0), (2, 700.0, 1100.0)]);
        // Yang di belakang tidak menutupi apa pun.
        assert_eq!(found(&[back, pane(3, 0, 300, 1920, 600)])[0], (2, 100.0, 1100.0));
        // Layar penuh menutupi semuanya, dan tepinya sendiri tidak menyisakan tempat.
        assert!(found(&[pane(4, 0, 0, 1920, 1040), back]).is_empty());
        // Sisa yang terlalu sempit dilewati.
        assert_eq!(found(&[pane(1, 180, 300, 1000, 600), back]).len(), 2);
        assert_eq!(found(&[pane(5, -300, 500, 1000, 800)]), [(5, 0.0, 1000.0)]);
    }

    #[test]
    fn a_fall_stops_at_the_first_edge_below() {
        let all = ledges(&[pane(1, 0, 700, 600, 900), pane(2, 0, 500, 600, 690)], &WORK, 200.0, 100.0);
        assert_eq!(crossed(&all, 300.0, 400.0, 800.0).unwrap().window, 2);
        assert_eq!(crossed(&all, 300.0, 510.0, 800.0).unwrap().window, 1);
        assert_eq!(crossed(&all, 300.0, 400.0, 450.0), None);
        assert_eq!(crossed(&all, 900.0, 400.0, 800.0), None);
    }

    /// Waktu membaca semua jendela di layar ini: `cargo test reads_real_windows -- --ignored --nocapture`
    #[test]
    #[ignore = "membaca layar asli"]
    fn reads_real_windows() {
        let start = std::time::Instant::now();
        (1..50).for_each(|_| drop(panes()));
        let all = panes();
        println!("{} jendela, {:?} sekali baca", all.len(), start.elapsed() / 50);
        println!("{} tepi", ledges(&all, &WORK, 200.0, 160.0).len());
    }
}
