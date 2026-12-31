//! Folder tujuan: memilihnya, memeriksanya, dan menghitung sisa ruangnya.

use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};

use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, IShellItem,
    SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
};
use windows::core::HSTRING;

/// Bagian awal alamatnya yang sudah ada.
fn existing(path: &Path) -> Option<&Path> {
    path.ancestors().find(|part| part.is_dir())
}

/// Nama drive dan sisa ruangnya dalam bita.
pub fn space(path: &str) -> Option<(String, u64)> {
    let path = Path::new(path.trim());
    let Some(Component::Prefix(drive)) = path.components().next() else { return None };
    let mut free = 0;
    let place = HSTRING::from(existing(path)?.as_os_str());
    unsafe { GetDiskFreeSpaceExW(&place, Some(&mut free), None, None) }.ok()?;
    Some((drive.as_os_str().to_string_lossy().into_owned(), free))
}

/// Alamat yang benar-benar bisa ditulisi, diakhiri nama aplikasinya supaya berkasnya tidak tercecer.
pub fn usable(path: &str, product: &str) -> Option<PathBuf> {
    let path = Path::new(path.trim());
    let is_whole = path.is_absolute() && !path.components().any(|part| part == Component::ParentDir);
    if !is_whole {
        return None;
    }
    let is_own = path.file_name().is_some_and(|name| name.eq_ignore_ascii_case(product));
    let path = if is_own { path.to_owned() } else { path.join(product) };
    std::fs::create_dir_all(&path).ok()?;
    let probe = path.join(".tokki-setup");
    std::fs::write(&probe, "").ok()?;
    std::fs::remove_file(probe).ok()?;
    Some(path)
}

/// Dialog Windows dibuka di thread lain, supaya panggungnya tetap bergerak.
pub fn pick(start: &str) -> Receiver<Option<String>> {
    let (send, chosen) = channel();
    let start = existing(Path::new(start)).map(Path::to_owned);
    std::thread::spawn(move || {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok().ok();
        send.send(ask(start).ok()).ok();
        unsafe { CoUninitialize() };
    });
    chosen
}

fn ask(start: Option<PathBuf>) -> Result<String, Box<dyn std::error::Error>> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
        if let Some(start) = start {
            let place: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(start.as_os_str()), None)?;
            dialog.SetFolder(&place)?;
        }
        dialog.Show(None)?;
        let text = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = text.to_string();
        CoTaskMemFree(Some(text.0.cast_const().cast()));
        Ok(path?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_must_be_whole_and_writable() {
        let base = std::env::temp_dir().join(format!("tokki-folder-{}", std::process::id()));
        let text = |path: &Path| path.to_string_lossy().into_owned();
        let made = usable(&text(&base), "Tokki").unwrap();
        assert_eq!(made, base.join("Tokki"));
        // Yang sudah berakhir dengan namanya tidak ditambahi lagi.
        assert_eq!(usable(&text(&made), "tokki").unwrap(), made);
        assert!(std::fs::read_dir(&made).unwrap().next().is_none(), "berkas uji tertinggal");
        std::fs::remove_dir_all(&base).unwrap();
        for wrong in ["", "Tokki", "..\\Tokki", "C:\\a\\..\\b", "?:\\Tokki"] {
            assert!(usable(wrong, "Tokki").is_none(), "{wrong}");
        }
        assert!(space(&text(&base)).unwrap().1 > 0);
        assert!(space("Tokki").is_none());
    }
}
