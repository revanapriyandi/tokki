//! Pratinjau pemakaian hari ini di dekat taskbar atau menu bar. Hanya ada selama terbuka.

pub mod web;

use tauri::AppHandle;

use crate::tray;

/// Tempat yang diklik: titik tengah mendatar, tepi atas, dan tepi bawahnya.
#[derive(Debug, Clone, Copy)]
pub struct Anchor {
    pub x: f64,
    pub top: f64,
    pub bottom: f64,
}

/// `anchor` kosong berarti di dekat ikon tray. Di Windows pratinjaunya digambar langsung, tanpa WebView2.
pub fn toggle(app: &AppHandle, anchor: Option<Anchor>) {
    #[cfg(windows)]
    crate::native::window::toggle(app, anchor);
    #[cfg(not(windows))]
    web::toggle(app, anchor);
}

/// Sebagian panel Linux tidak memberi tahu letak ikonnya, jadi kursor dipakai sebagai gantinya.
pub fn beside_icon(app: &AppHandle) -> Option<Anchor> {
    let icon = app.tray_by_id(tray::ID).and_then(|tray| tray.rect().ok().flatten()).map(|rect| {
        let (position, size) = (rect.position.to_physical::<f64>(1.0), rect.size.to_physical::<f64>(1.0));
        Anchor { x: position.x + size.width / 2.0, top: position.y, bottom: position.y + size.height }
    });
    icon.or_else(|| {
        app.cursor_position().ok().map(|cursor| Anchor { x: cursor.x, top: cursor.y, bottom: cursor.y })
    })
}

/// Letak pratinjau di area kerja, dan apakah ia terbuka ke atas. Taskbar di bawah membuka ke atas, menu bar di atas
/// membuka ke bawah.
pub fn spot(at: Anchor, start: (f64, f64), space: (f64, f64), size: (f64, f64)) -> (f64, f64, bool) {
    let left = place(at.x - size.0 / 2.0, start.0, space.0, size.0);
    // Taskbar yang bersembunyi otomatis tidak mengurangi area kerja, jadi tepinya sendiri ikut dihitung.
    let upward = at.top > start.1 + space.1 / 2.0;
    let top = if upward { (start.1 + space.1).min(at.top) - size.1 } else { start.1.max(at.bottom) };
    (left, top, upward)
}

fn place(value: f64, start: f64, length: f64, own: f64) -> f64 {
    value.min(start + length - own).max(start)
}

#[cfg(test)]
mod tests {
    use super::place;

    #[test]
    fn the_preview_never_leaves_the_screen() {
        assert_eq!(place(1800.0, 0.0, 1920.0, 360.0), 1560.0);
        assert_eq!(place(-50.0, 0.0, 1920.0, 360.0), 0.0);
        assert_eq!(place(700.0, 0.0, 1920.0, 360.0), 700.0);
    }
}
