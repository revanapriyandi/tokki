//! Pencarian di dalam isi berkas memori.

use std::io::Read;
use std::path::Path;

use serde::Serialize;

use super::memory::MemoryFile;

/// Kata yang lebih pendek cocok dengan hampir semua berkas.
pub const SHORTEST: usize = 2;
/// Bagian awal yang dibaca, supaya berkas raksasa tidak memenuhi memori.
const MOST_BYTES: u64 = 4 * 1024 * 1024;
/// Huruf yang ditampilkan di sekitar kata yang ditemukan.
const AROUND: usize = 60;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub path: String,
    /// Cuplikan di sekitar kata pertama yang ditemukan.
    pub text: String,
}

/// Berkas yang memuat semua katanya, tanpa peduli huruf besar dan urutannya.
pub fn search(files: &[MemoryFile], query: &str) -> Vec<Hit> {
    let query = query.trim().to_lowercase();
    if query.chars().count() < SHORTEST {
        return Vec::new();
    }
    let words: Vec<&str> = query.split_whitespace().collect();
    let hit = |file: &MemoryFile| {
        let text = snippet(&read(Path::new(&file.path))?, &words)?;
        Some(Hit { path: file.path.clone(), text })
    };
    files.iter().filter_map(hit).collect()
}

fn read(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(MOST_BYTES).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn snippet(text: &str, words: &[&str]) -> Option<String> {
    let lower = text.to_lowercase();
    if !words.iter().all(|word| lower.contains(word)) {
        return None;
    }
    // Huruf kecil bisa berbeda panjangnya, jadi letaknya dihitung dalam huruf dan bukan bita.
    let at = lower[..lower.find(words[0])?].chars().count();
    let from = at.saturating_sub(AROUND);
    let part: String = text.chars().skip(from).take(2 * AROUND + words[0].chars().count()).collect();
    let line = part.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(if from > 0 { format!("…{line}") } else { line })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_must_be_present_and_the_snippet_surrounds_the_first() {
        let text = format!("{}\nHarga  Mangga naik di Pasar.", "x".repeat(200));
        let found = snippet(&text, &["mangga", "pasar"]).unwrap();
        assert!(found.starts_with('…') && found.contains("Harga Mangga naik di Pasar."), "{found}");
        assert_eq!(snippet(&text, &["mangga", "jeruk"]), None);
        assert_eq!(snippet("İstanbul kota", &["kota"]).unwrap(), "İstanbul kota");
    }
}
