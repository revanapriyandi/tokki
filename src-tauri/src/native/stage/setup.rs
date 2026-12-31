//! Sisi installer: NSIS menjalankan `tokki --setup`, lalu keduanya bertukar kabar lewat berkas di folder sementara.
//! NSIS tetap yang memasang, jadi pembaruan dan pencopotannya sama dengan installer biasa.

use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use windows::Win32::Foundation::{HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

use super::super::words::Words;
use super::folder;
use super::show::{About, Choice, Form, Phase};
use super::{Host, Scene, perform};

const INSTALL: &str = "--setup";
const REMOVE: &str = "--remove";

/// Arti kode keluarnya, dibaca `installer/hooks.nsh`.
const LAUNCH: i32 = 10;
const CLOSED: i32 = 11;
const CANCELLED: i32 = 12;
/// Panggungnya tidak bisa tampil, jadi halaman biasa mengambil alih.
const FALLBACK: i32 = 13;

struct Installer {
    folder: PathBuf,
    /// Nama aplikasinya di folder tujuan. Kosong saat mencopot.
    product: String,
    /// Proses NSIS. Bila berhenti sebelum memberi kabar, pemasangannya gagal.
    parent: Option<HANDLE>,
}

impl Host for Installer {
    fn start(&mut self, form: &Form) -> bool {
        let mut target = Vec::new();
        if !self.product.is_empty() {
            let Some(path) = folder::usable(&form.folder, &self.product) else { return false };
            target = path.as_os_str().encode_wide().flat_map(u16::to_le_bytes).collect();
        }
        let mark = |name: &str, on: bool| !on || std::fs::write(self.folder.join(name), "").is_ok();
        // `go` ditulis paling akhir, karena NSIS langsung bekerja begitu melihatnya.
        let is_noted =
            mark("plain", !self.product.is_empty() && !form.shortcut) && mark("forget", form.forget);
        let draft = self.folder.join("draft");
        is_noted
            && std::fs::write(&draft, target).is_ok()
            && std::fs::rename(draft, self.folder.join("go")).is_ok()
    }

    fn progress(&mut self) -> Option<bool> {
        if self.folder.join("done").exists() {
            return Some(true);
        }
        let is_alive =
            self.parent.is_none_or(|parent| unsafe { WaitForSingleObject(parent, 0) } == WAIT_TIMEOUT);
        (!is_alive).then_some(false)
    }
}

/// Kosong bila aplikasinya dibuka seperti biasa. Urutan isinya:
/// `--setup <folder> <pid> <bahasa> <tujuan> <nama aplikasi> <pintasan> <versi terpasang>`, atau
/// `--remove <folder> <pid> <bahasa>`.
pub fn run(arguments: &[String]) -> Option<i32> {
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let (folder, parent, language, product, scene) = match words.as_slice() {
        [INSTALL, folder, parent, language, target, product, shortcut, existing] => {
            let size = std::env::current_exe().and_then(std::fs::metadata).map_or(0, |about| about.len());
            let about = About {
                version: env!("CARGO_PKG_VERSION").into(),
                existing: Some((*existing).to_owned()).filter(|version| !version.is_empty()),
                needs: size,
            };
            let form = Form { folder: (*target).into(), shortcut: *shortcut != "0", ..Default::default() };
            (*folder, *parent, *language, *product, Scene { first: Phase::Ask, about, form, recap: None })
        }
        [REMOVE, folder, parent, language] => {
            let scene =
                Scene { first: Phase::Part, about: About::default(), form: Form::default(), recap: None };
            (*folder, *parent, *language, "", scene)
        }
        _ => return None,
    };
    let parent =
        parent.parse().ok().and_then(|id| unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, id) }.ok());
    let mut host = Installer { folder: folder.into(), product: product.into(), parent };
    let words = Words::new(if language == "1057" { "id" } else { "en" });
    Some(match perform(words, scene, &mut host) {
        Ok(Choice::Launch) => LAUNCH,
        Ok(Choice::Cancel) => CANCELLED,
        Ok(_) => CLOSED,
        Err(error) => {
            eprintln!("panggung tidak bisa tampil: {error}");
            FALLBACK
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ordinary_launch_is_not_a_setup() {
        for list in [&[][..], &["--hidden"], &["--hidden", "a", "b", "c"], &[INSTALL, "a"], &[REMOVE]] {
            let words: Vec<String> = list.iter().map(|one| (*one).into()).collect();
            assert_eq!(run(&words), None);
        }
    }

    #[test]
    fn the_installer_hears_the_choices_and_answers() {
        let base = std::env::temp_dir().join(format!("tokki-setup-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let mut host = Installer { folder: base.clone(), product: "Tokki".into(), parent: None };
        let mut form = Form { folder: "bukan folder".into(), ..Default::default() };
        assert!(!host.start(&form) && !base.join("go").exists());
        form.folder = base.join("Tujuan é").to_string_lossy().into_owned();
        assert!(host.start(&form));
        // Alamatnya ditulis sebagai UTF-16, seperti yang dibaca NSIS.
        let bytes = std::fs::read(base.join("go")).unwrap();
        let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|two| u16::from_le_bytes(*two)).collect();
        assert_eq!(
            String::from_utf16(&units).unwrap(),
            base.join("Tujuan é").join("Tokki").to_string_lossy()
        );
        assert!(base.join("plain").exists() && !base.join("forget").exists());
        assert_eq!(host.progress(), None);
        std::fs::write(base.join("done"), "").unwrap();
        assert_eq!(host.progress(), Some(true));
        std::fs::remove_dir_all(base).unwrap();
    }
}
