//! Ikon di desktop: membaca letaknya, merapikannya menurut jenis, mengembalikannya, dan membukanya.
//! Hanya letak ikon yang diubah. Berkasnya tidak pernah dipindah, diganti namanya, atau dihapus.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
    IServiceProvider,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    FWF_AUTOARRANGE, IFolderView2, IShellBrowser, IShellDispatch, IShellItem, IShellWindows,
    SID_STopLevelBrowser, SIGDN, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY, SVGIO_ALLVIEW,
    SVSI_NOTAKEFOCUS, SVSI_POSITIONITEM, SWC_DESKTOP, SWFO_NEEDDISPATCH, Shell, ShellExecuteW, ShellWindows,
};
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, SW_SHOWNORMAL};
use windows::core::{HSTRING, Interface, PWSTR, w};

use crate::paths::data_dir;

type Answer<T> = Result<T, Box<dyn std::error::Error>>;

/// Windows menata ikonnya sendiri, jadi letak apa pun akan langsung dibatalkannya.
pub const AUTO_ARRANGE: &str = "autoArrange";

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Alamat lengkapnya, atau `::{...}` untuk Recycle Bin dan sejenisnya.
    pub path: String,
    pub name: String,
    is_folder: bool,
    /// Letak di jendela desktop.
    at: (i32, i32),
    /// Bagian atas ikonnya di layar.
    pub spot: (i32, i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    System,
    Folder,
    App,
    Document,
    Picture,
    Media,
    Archive,
    Other,
}

fn kind(item: &Item) -> Kind {
    if item.path.starts_with("::") {
        return Kind::System;
    }
    if item.is_folder {
        return Kind::Folder;
    }
    let ending = Path::new(&item.path).extension().map(|end| end.to_string_lossy().to_lowercase());
    match ending.as_deref().unwrap_or("") {
        "lnk" | "url" | "exe" | "msi" | "bat" | "cmd" | "ps1" | "appref-ms" => Kind::App,
        "doc" | "docx" | "pdf" | "txt" | "md" | "rtf" | "odt" | "xls" | "xlsx" | "csv" | "ods" | "ppt"
        | "pptx" | "odp" | "epub" => Kind::Document,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "heic" | "tif" | "tiff" | "ico" | "psd"
        | "ai" => Kind::Picture,
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "mp3" | "wav" | "flac" | "m4a" | "ogg" => Kind::Media,
        "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "iso" => Kind::Archive,
        _ => Kind::Other,
    }
}

/// Letak baru setiap ikon: kolom demi kolom, dan setiap jenis mulai di kolom baru selama masih muat.
fn arranged(items: &[Item], cells: (usize, usize)) -> Vec<(usize, (usize, usize))> {
    let (columns, rows) = (cells.0.max(1), cells.1.max(1));
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_cached_key(|index| (kind(&items[*index]), items[*index].name.to_lowercase()));
    let groups: Vec<&[usize]> = order.chunk_by(|a, b| kind(&items[*a]) == kind(&items[*b])).collect();
    let needed: usize = groups.iter().map(|group| group.len().div_ceil(rows)).sum();
    let mut placed = Vec::new();
    let mut at: usize = 0;
    for group in groups {
        if needed <= columns {
            at = at.next_multiple_of(rows);
        }
        for index in group {
            placed.push((*index, (at / rows, at % rows)));
            at += 1;
        }
    }
    placed
}

#[cfg(test)]
impl Item {
    pub fn sample(name: &str) -> Self {
        Self { path: name.into(), name: name.into(), is_folder: false, at: (0, 0), spot: (0, 0) }
    }
}

/// Satu-satunya ikon yang namanya cocok. Kosong bila tidak ada, atau bila lebih dari satu.
pub fn find<'a>(items: &'a [Item], name: &str) -> Option<&'a Item> {
    let name = name.trim().to_lowercase();
    let stem = |item: &Item| item.name.to_lowercase();
    let only = |test: &dyn Fn(&String) -> bool| {
        let mut hits = items.iter().filter(|item| test(&stem(item)));
        hits.next().filter(|_| hits.next().is_none())
    };
    if name.is_empty() {
        return None;
    }
    only(&|one| *one == name).or_else(|| only(&|one| one.contains(&name)))
}

/// Shell harus dipanggil dari thread yang sudah menyiapkan COM.
struct Com;

impl Com {
    fn new() -> Self {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok().ok();
        Self
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

/// Penunjuk ikon yang dipinjamkan Shell, dan harus dikembalikan.
struct Pointer(*mut ITEMIDLIST);

impl Drop for Pointer {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0.cast())) };
    }
}

struct Desktop {
    view: IFolderView2,
    window: HWND,
}

impl Desktop {
    fn open() -> Answer<Self> {
        unsafe {
            let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
            let (place, empty, mut found) = (VARIANT::from(0), VARIANT::default(), 0);
            let desktop = windows.FindWindowSW(&place, &empty, SWC_DESKTOP, &mut found, SWFO_NEEDDISPATCH)?;
            let browser: IShellBrowser =
                desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
            let view = browser.QueryActiveShellView()?;
            Ok(Self { window: view.GetWindow()?, view: view.cast()? })
        }
    }

    fn spacing(&self) -> Answer<(i32, i32)> {
        let mut size = POINT::default();
        unsafe { self.view.GetSpacing(&mut size) }?;
        Ok((size.x.max(32), size.y.max(32)))
    }

    fn pointer(&self, index: usize) -> Answer<Pointer> {
        Ok(Pointer(unsafe { self.view.Item(index as i32) }?))
    }

    fn items(&self) -> Answer<Vec<Item>> {
        let count = unsafe { self.view.ItemCount(SVGIO_ALLVIEW) }?;
        (0..count as usize)
            .map(|index| unsafe {
                let one: IShellItem = self.view.GetItem(index as i32)?;
                let path = name(&one, SIGDN_DESKTOPABSOLUTEPARSING)?;
                let at = self.view.GetItemPosition(self.pointer(index)?.0)?;
                let mut spot = at;
                ClientToScreen(self.window, &mut spot).ok()?;
                Ok(Item {
                    name: name(&one, SIGDN_NORMALDISPLAY)?,
                    is_folder: Path::new(&path).is_dir(),
                    path,
                    at: (at.x, at.y),
                    spot: (spot.x, spot.y),
                })
            })
            .collect()
    }

    fn place(&self, index: usize, (x, y): (i32, i32)) -> Answer<()> {
        let pointer = self.pointer(index)?;
        let (list, point) = ([pointer.0.cast_const()], POINT { x, y });
        let flags = (SVSI_POSITIONITEM.0 | SVSI_NOTAKEFOCUS.0) as u32;
        unsafe { self.view.SelectAndPositionItems(1, list.as_ptr(), Some(&point), flags) }?;
        Ok(())
    }

    fn arranges_itself(&self) -> bool {
        let flags = unsafe { self.view.GetCurrentFolderFlags() }.unwrap_or(0);
        flags & FWF_AUTOARRANGE.0 as u32 != 0
    }

    /// Area kerja dalam koordinat jendela desktop, yang membentang di semua monitor.
    fn area(&self, work: RECT) -> Answer<RECT> {
        let (mut whole, mut origin) = (RECT::default(), POINT::default());
        unsafe {
            GetClientRect(self.window, &mut whole)?;
            ClientToScreen(self.window, &mut origin).ok()?;
        }
        Ok(RECT {
            left: (work.left - origin.x).max(0),
            top: (work.top - origin.y).max(0),
            right: (work.right - origin.x).min(whole.right),
            bottom: (work.bottom - origin.y).min(whole.bottom),
        })
    }
}

unsafe fn name(item: &IShellItem, form: SIGDN) -> Answer<String> {
    let text: PWSTR = unsafe { item.GetDisplayName(form) }?;
    let name = unsafe { text.to_string() };
    unsafe { CoTaskMemFree(Some(text.0.cast_const().cast())) };
    Ok(name?)
}

pub fn items() -> Answer<Vec<Item>> {
    let _com = Com::new();
    let mut items = Desktop::open()?.items()?;
    items.sort_by_key(|item| item.name.to_lowercase());
    Ok(items)
}

#[derive(Serialize, Deserialize)]
struct Saved {
    path: String,
    at: (i32, i32),
}

fn backup() -> PathBuf {
    data_dir().join("desktop-icons.json")
}

/// Letak sebelum dirapikan masih tersimpan.
pub fn can_restore() -> bool {
    backup().exists()
}

/// Letak baru semua ikon yang harus berpindah, tanpa mengubah apa pun.
fn plan(desktop: &Desktop, items: &[Item], work: RECT) -> Answer<Vec<(usize, (i32, i32))>> {
    let ((wide, high), area) = (desktop.spacing()?, desktop.area(work)?);
    let cells = ((area.right - area.left) / wide, (area.bottom - area.top) / high);
    let placed = arranged(items, (cells.0.max(1) as usize, cells.1.max(1) as usize));
    // Ikon digambar di tengah selnya. Jarak itu diambil dari ikon yang sudah ada di kisinya.
    let inset = |values: Vec<i32>, start: i32, size: i32| {
        let mut offsets: Vec<i32> = values.iter().map(|value| (value - start).rem_euclid(size)).collect();
        offsets.sort_unstable();
        offsets.get(offsets.len() / 2).copied().unwrap_or(0)
    };
    let left = inset(items.iter().map(|item| item.at.0).collect(), area.left, wide);
    let top = inset(items.iter().map(|item| item.at.1).collect(), area.top, high);
    Ok(placed
        .into_iter()
        .map(|(index, (column, row))| {
            (index, (area.left + left + column as i32 * wide, area.top + top + row as i32 * high))
        })
        .filter(|(index, goal)| items[*index].at != *goal)
        .collect())
}

/// Merapikan ikon di area kerja `work`. Letak sebelumnya disimpan dulu, dan tanpa itu tidak ada yang diubah.
pub fn tidy(work: RECT) -> Answer<()> {
    let _com = Com::new();
    let desktop = Desktop::open()?;
    if desktop.arranges_itself() {
        return Err(AUTO_ARRANGE.into());
    }
    let items = desktop.items()?;
    let goals = plan(&desktop, &items, work)?;
    if goals.is_empty() {
        return Ok(());
    }
    let saved: Vec<Saved> = items.iter().map(|item| Saved { path: item.path.clone(), at: item.at }).collect();
    std::fs::write(backup(), serde_json::to_vec(&saved)?)?;
    goals.into_iter().try_for_each(|(index, goal)| desktop.place(index, goal))
}

/// Mengembalikan letak sebelum terakhir dirapikan. Ikon yang sudah tidak ada dilewati.
pub fn restore() -> Answer<()> {
    let _com = Com::new();
    let desktop = Desktop::open()?;
    if desktop.arranges_itself() {
        return Err(AUTO_ARRANGE.into());
    }
    let saved: Vec<Saved> = serde_json::from_slice(&std::fs::read(backup())?)?;
    let saved: HashMap<String, (i32, i32)> = saved.into_iter().map(|one| (one.path, one.at)).collect();
    for (index, item) in desktop.items()?.iter().enumerate() {
        if let Some(at) = saved.get(&item.path).filter(|at| **at != item.at) {
            desktop.place(index, *at)?;
        }
    }
    std::fs::remove_file(backup())?;
    Ok(())
}

/// Memperkecil semua jendela, sama dengan `Win+M`.
pub fn show() -> Answer<()> {
    let _com = Com::new();
    let shell: IShellDispatch = unsafe { CoCreateInstance(&Shell, None, CLSCTX_ALL) }?;
    unsafe { shell.MinimizeAll() }?;
    Ok(())
}

/// Sama dengan klik ganda pada ikonnya.
pub fn open(path: &str) -> Answer<()> {
    let _com = Com::new();
    let address = if path.starts_with("::") { format!("shell:{path}") } else { path.to_owned() };
    let folder = Path::new(path).parent().map(|folder| HSTRING::from(folder.as_os_str())).unwrap_or_default();
    let answer =
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(address), None, &folder, SW_SHOWNORMAL) };
    // Angka sampai 32 adalah kode kesalahan.
    if answer.0 as isize <= 32 { Err(std::io::Error::last_os_error().into()) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, is_folder: bool) -> Item {
        let path = if name == "Recycle Bin" { "::{645FF040}".into() } else { format!("C:/d/{name}") };
        Item { path, name: name.into(), is_folder, at: (0, 0), spot: (0, 0) }
    }

    #[test]
    fn a_name_opens_an_item_only_when_it_is_certain() {
        let items = ["Laporan.docx", "Laporan lama.docx", "Foto"].map(|name| item(name, false));
        let found = |name| find(&items, name).map(|item| item.name.as_str());
        assert_eq!(found("foto"), Some("Foto"));
        assert_eq!(found("laporan.docx"), Some("Laporan.docx"));
        assert_eq!(found("lama"), Some("Laporan lama.docx"));
        assert_eq!((found("laporan"), found(""), found("musik")), (None, None, None));
    }

    #[test]
    fn every_kind_starts_a_new_column_while_there_is_room() {
        let items = [
            item("foto.PNG", false),
            item("b.docx", false),
            item("Kerja", true),
            item("a.pdf", false),
            item("Recycle Bin", false),
            item("c.txt", false),
        ];
        let names = |cells| -> Vec<(String, (usize, usize))> {
            arranged(&items, cells).into_iter().map(|(at, cell)| (items[at].name.clone(), cell)).collect()
        };
        let expect = |list: &[(&str, (usize, usize))]| -> Vec<(String, (usize, usize))> {
            list.iter().map(|(name, cell)| ((*name).into(), *cell)).collect()
        };
        assert_eq!(
            names((10, 2)),
            expect(&[
                ("Recycle Bin", (0, 0)),
                ("Kerja", (1, 0)),
                ("a.pdf", (2, 0)),
                ("b.docx", (2, 1)),
                ("c.txt", (3, 0)),
                ("foto.PNG", (4, 0)),
            ])
        );
        // Layar yang sempit diisi rapat, dan tidak ada dua ikon di sel yang sama.
        let tight = names((3, 2));
        assert_eq!(tight.last().unwrap(), &("foto.PNG".into(), (2, 1)));
        let cells: std::collections::HashSet<_> = tight.iter().map(|(_, cell)| *cell).collect();
        assert_eq!(cells.len(), items.len());
    }

    /// Menghitung rencana untuk desktop asli tanpa memindahkan ikon:
    /// `cargo test plans_a_real_desktop -- --ignored --nocapture`
    #[test]
    #[ignore = "membaca desktop asli"]
    fn plans_a_real_desktop() {
        let _com = Com::new();
        let desktop = Desktop::open().unwrap();
        let items = desktop.items().unwrap();
        let work = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let goals: HashMap<usize, (i32, i32)> = plan(&desktop, &items, work).unwrap().into_iter().collect();
        let (wide, high) = desktop.spacing().unwrap();
        let ends: Vec<(i32, i32)> =
            (0..items.len()).map(|at| goals.get(&at).copied().unwrap_or(items[at].at)).collect();
        for (at, one) in ends.iter().enumerate() {
            assert!(
                one.0 >= 0 && one.0 + wide / 2 <= 1920 && one.1 >= 0 && one.1 + high / 2 <= 1080,
                "{one:?}"
            );
            let is_apart =
                |other: &(i32, i32)| (one.0 - other.0).abs() >= wide || (one.1 - other.1).abs() >= high;
            assert!(ends[..at].iter().all(is_apart), "dua ikon di tempat yang sama");
        }
        println!("{} dari {} ikon akan berpindah, jarak {wide}x{high}", goals.len(), items.len());
    }

    /// Hanya membaca, lalu memindahkan satu ikon yang alamatnya diberikan dan mengembalikannya:
    /// `TOKKI_ICON=<alamat> cargo test moves_one_real_icon -- --ignored --nocapture`
    #[test]
    #[ignore = "memindahkan ikon di desktop asli"]
    fn moves_one_real_icon() {
        let path = std::env::var("TOKKI_ICON").unwrap();
        let _com = Com::new();
        let desktop = Desktop::open().unwrap();
        let items = desktop.items().unwrap();
        println!(
            "{} ikon, jarak {:?}, otomatis {}",
            items.len(),
            desktop.spacing(),
            desktop.arranges_itself()
        );
        let index = items.iter().position(|item| item.path == path).unwrap();
        let (before, (wide, _)) = (items[index].at, desktop.spacing().unwrap());
        let goal = (before.0 + wide, before.1);
        desktop.place(index, goal).unwrap();
        let moved = desktop.items().unwrap()[index].at;
        desktop.place(index, before).unwrap();
        let after = desktop.items().unwrap();
        println!("{before:?} -> {moved:?} (diminta {goal:?}) -> {:?}", after[index].at);
        assert!((moved.0 - goal.0).abs() < wide / 2 && moved != before);
        for (old, new) in items.iter().zip(&after) {
            assert_eq!(old, new, "ikon lain ikut bergeser");
        }
    }
}
