//! Menandai berkas memori yang perlu dirapikan. Tokki tidak pernah mengubah atau menghapusnya.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use serde::Serialize;

use super::memory::MemoryFile;

/// Berkas sebesar ini memakan bagian konteks yang terasa setiap kali dibaca.
const LARGE_TOKENS: u64 = 10_000;
const STALE_MS: i64 = 90 * 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Issue {
    Large,
    /// Isinya sama persis dengan berkas lain.
    Copy,
    Stale,
}

pub fn mark(files: &mut [MemoryFile], now: i64) {
    let copies = copies(files);
    for (index, file) in files.iter_mut().enumerate() {
        let found = [
            (Issue::Large, file.tokens >= LARGE_TOKENS),
            (Issue::Copy, copies.contains(&index)),
            (Issue::Stale, now - file.modified >= STALE_MS),
        ];
        file.issues = found.into_iter().filter(|(_, is_true)| *is_true).map(|(issue, _)| issue).collect();
    }
}

/// Hanya berkas yang ukurannya sama yang isinya dibandingkan.
fn copies(files: &[MemoryFile]) -> Vec<usize> {
    let mut sizes: HashMap<u64, Vec<usize>> = HashMap::new();
    for (index, file) in files.iter().enumerate() {
        sizes.entry(file.bytes).or_default().push(index);
    }
    let mut contents: HashMap<u64, Vec<usize>> = HashMap::new();
    for index in sizes.into_values().filter(|same| same.len() > 1).flatten() {
        let Ok(bytes) = std::fs::read(&files[index].path) else { continue };
        let mut hasher = DefaultHasher::new();
        bytes.hash(&mut hasher);
        contents.entry(hasher.finish()).or_default().push(index);
    }
    contents.into_values().filter(|same| same.len() > 1).flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_copied_and_forgotten_files_are_marked() {
        let folder = std::env::temp_dir().join(format!("tokki-periksa-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = |name: &str, text: &str, tokens, modified| {
            let path = folder.join(name);
            std::fs::write(&path, text).unwrap();
            MemoryFile {
                path: path.to_string_lossy().into_owned(),
                bytes: text.len() as u64,
                tokens,
                modified,
                ..Default::default()
            }
        };
        let now = 2 * STALE_MS;
        let mut files = [
            file("a", "sama", 1, now),
            file("b", "sama", 1, 0),
            file("c", "beda", LARGE_TOKENS, now),
            file("d", "lain sekali", 1, now),
        ];
        mark(&mut files, now);
        std::fs::remove_dir_all(&folder).unwrap();
        let found: Vec<_> = files.iter().map(|file| file.issues.as_slice()).collect();
        assert_eq!(found, [&[Issue::Copy][..], &[Issue::Copy, Issue::Stale], &[Issue::Large], &[]]);
    }
}
