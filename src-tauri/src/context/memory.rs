//! Berkas instruksi dan memori milik alat AI. Hanya dibaca, dan isinya tidak pernah keluar dari komputer ini.

use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use rusqlite::{Connection, Result};
use serde::Serialize;

use super::checkup::Issue;
use crate::paths::home;

/// Perkiraan umum untuk teks biasa. Jumlah pastinya bergantung pada tiap model.
const BYTES_PER_TOKEN: u64 = 4;
/// Bagian awal yang ditampilkan. Sebagian memori berukuran beberapa megabita.
const PREVIEW_BYTES: u64 = 4000;

/// Berkas instruksi di folder rumah.
const HOME_FILES: [(&str, &str); 5] = [
    ("claude", ".claude/CLAUDE.md"),
    ("codex", ".codex/AGENTS.md"),
    ("gemini", ".gemini/GEMINI.md"),
    ("opencode", ".config/opencode/AGENTS.md"),
    ("qwen", ".qwen/QWEN.md"),
];
/// Folder memori yang ditulis alatnya sendiri. Hanya berkas di tingkat pertamanya yang dibaca.
const HOME_FOLDERS: [(&str, &str); 3] =
    [("claude", ".claude/memory"), ("codex", ".codex/memories"), ("hermes", ".hermes/memories")];
/// Berkas instruksi di folder proyek. AGENTS.md dipakai bersama beberapa alat, jadi tidak punya pemilik.
const PROJECT_FILES: [(&str, &str); 6] = [
    ("claude", "CLAUDE.md"),
    ("claude", "CLAUDE.local.md"),
    ("", "AGENTS.md"),
    ("gemini", "GEMINI.md"),
    ("qwen", "QWEN.md"),
    ("copilot", ".github/copilot-instructions.md"),
];

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryFile {
    pub path: String,
    pub name: String,
    /// Kosong bila dipakai beberapa alat.
    pub tool: String,
    /// Kosong bila berlaku untuk semua proyek.
    pub project: String,
    /// Ditulis alatnya sendiri, bukan instruksi yang dibaca di awal sesi.
    pub is_memory: bool,
    pub bytes: u64,
    pub tokens: u64,
    pub modified: i64,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Serialize)]
pub struct Preview {
    pub text: String,
    pub truncated: bool,
}

/// Semua berkas yang ada, yang terakhir diubah di depan.
pub fn find(conn: &Connection, disabled: &[String]) -> Result<Vec<MemoryFile>> {
    let mut statement = conn.prepare("SELECT DISTINCT project FROM events WHERE project <> ''")?;
    let projects = statement.query_map([], |row| row.get(0))?.collect::<Result<Vec<String>>>()?;
    let mut found = scan(&home(), &projects);
    found.retain(|file| !disabled.contains(&file.tool));
    Ok(found)
}

fn scan(home: &Path, projects: &[String]) -> Vec<MemoryFile> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    let mut add = |path: PathBuf, tool: &str, project: &str, is_memory: bool| {
        if let Some(file) = describe(&path, tool, project, is_memory).filter(|_| seen.insert(path)) {
            found.push(file);
        }
    };
    for (tool, file) in HOME_FILES {
        add(home.join(file), tool, "", false);
    }
    for (tool, folder) in HOME_FOLDERS {
        notes(&home.join(folder)).for_each(|path| add(path, tool, "", true));
    }
    for folder in fs::read_dir(home.join(".claude/projects")).into_iter().flatten().flatten() {
        let slug = folder.file_name().to_string_lossy().into_owned();
        // Nama foldernya adalah letak proyek yang tanda bacanya diganti, jadi dicocokkan dengan yang dikenal.
        let project = projects.iter().find(|path| slug_of(path) == slug).unwrap_or(&slug);
        notes(&folder.path().join("memory")).for_each(|path| add(path, "claude", project, true));
    }
    for project in projects.iter().filter(|path| is_local(path)) {
        for (tool, file) in PROJECT_FILES {
            add(Path::new(project).join(file), tool, project, false);
        }
    }
    found.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.path.cmp(&b.path)));
    found
}

/// Letak di jaringan dilewati, karena membukanya bisa lambat dan mengirim login Windows ke komputer lain.
fn is_local(path: &str) -> bool {
    Path::new(path).is_absolute() && !path.starts_with(r"\\") && !path.starts_with("//")
}

fn slug_of(path: &str) -> String {
    path.chars().map(|one| if one.is_ascii_alphanumeric() { one } else { '-' }).collect()
}

fn notes(folder: &Path) -> impl Iterator<Item = PathBuf> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
    files.filter(|path| path.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("md")))
}

fn describe(path: &Path, tool: &str, project: &str, is_memory: bool) -> Option<MemoryFile> {
    let about = fs::metadata(path).ok().filter(|about| about.is_file() && about.len() > 0)?;
    let modified = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(MemoryFile {
        path: path.to_string_lossy().into_owned(),
        name: path.file_name()?.to_string_lossy().into_owned(),
        tool: tool.into(),
        project: project.into(),
        is_memory,
        bytes: about.len(),
        tokens: about.len().div_ceil(BYTES_PER_TOKEN),
        modified: modified.as_millis() as i64,
        issues: Vec::new(),
    })
}

/// Bagian awal sebuah berkas. Pemanggilnya memastikan berkas itu memang ada di daftar.
pub fn preview(path: &Path) -> std::io::Result<Preview> {
    let file = fs::File::open(path)?;
    let truncated = file.metadata()?.len() > PREVIEW_BYTES;
    let mut bytes = Vec::new();
    file.take(PREVIEW_BYTES).read_to_end(&mut bytes)?;
    // Potongan di tengah huruf tidak ikut ditampilkan.
    let whole = match std::str::from_utf8(&bytes) {
        Err(error) if truncated && error.error_len().is_none() => error.valid_up_to(),
        _ => bytes.len(),
    };
    let text = String::from_utf8_lossy(&bytes[..whole]);
    Ok(Preview { text: text.trim_start_matches('\u{feff}').replace("\r\n", "\n"), truncated })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructions_and_memories_are_found_with_their_owner() {
        let home = std::env::temp_dir().join(format!("tokki-memori-{}", std::process::id()));
        let project = home.join("kerja/toko");
        let slug = slug_of(&project.to_string_lossy());
        let put = |path: PathBuf, text: &str| {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        put(home.join(".claude/CLAUDE.md"), "aturan");
        put(home.join(format!(".claude/projects/{slug}/memory/catatan.md")), "abcdefghi");
        put(home.join(".codex/memories/bukan.json"), "{}");
        put(project.join("AGENTS.md"), "agen");
        put(project.join("CLAUDE.md"), "");
        let name = project.to_string_lossy().into_owned();
        let mut found = scan(&home, &[name.clone(), "relatif".into(), r"\\server\bagi".into()]);
        found.sort_by(|a, b| a.name.cmp(&b.name));
        let short: Vec<_> = found
            .iter()
            .map(|one| (&*one.name, &*one.tool, &*one.project, one.is_memory, one.tokens))
            .collect();
        assert_eq!(
            short,
            [
                ("AGENTS.md", "", &*name, false, 1),
                ("CLAUDE.md", "claude", "", false, 2),
                ("catatan.md", "claude", &*name, true, 3),
            ]
        );

        // Berkas panjang dipotong tanpa merusak huruf di batasnya.
        let long = home.join("panjang.md");
        put(long.clone(), &format!("a{}", "é".repeat(3000)));
        let shown = preview(&long).unwrap();
        assert!(shown.truncated && shown.text.ends_with('é') && !shown.text.contains('\u{fffd}'));
        fs::remove_dir_all(&home).unwrap();
    }
}
