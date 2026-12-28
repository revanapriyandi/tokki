//! Membaca berkas JSONL baris demi baris, bisa dilanjutkan dari posisi terakhir.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;

const BUFFER: usize = 1 << 20;

/// Mengembalikan posisi setelah baris lengkap terakhir. Baris yang belum selesai ditulis dilewati dulu.
pub fn read(path: &Path, start: u64, mut on_line: impl FnMut(&[u8])) -> io::Result<u64> {
    let mut file = File::open(path)?;
    if path.extension().is_some_and(|ext| ext == "zst") {
        let decoder = zstd::stream::read::Decoder::new(file)?;
        each_line(BufReader::with_capacity(BUFFER, decoder), true, &mut on_line)?;
        return Ok(0);
    }
    file.seek(SeekFrom::Start(start))?;
    let read = each_line(BufReader::with_capacity(BUFFER, file), false, &mut on_line)?;
    Ok(start + read)
}

fn each_line(mut reader: impl BufRead, complete: bool, on_line: &mut impl FnMut(&[u8])) -> io::Result<u64> {
    let mut line = Vec::new();
    let mut consumed = 0;
    loop {
        line.clear();
        let count = reader.read_until(b'\n', &mut line)?;
        let finished = line.ends_with(b"\n");
        if count == 0 || (!finished && !complete) {
            return Ok(consumed);
        }
        consumed += count as u64;
        on_line(&line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfinished_line_waits_for_the_next_read() {
        let path = std::env::temp_dir().join(format!("meteran-lines-{}.jsonl", std::process::id()));
        std::fs::write(&path, "satu\ndu").unwrap();
        let mut seen = Vec::new();
        let position = read(&path, 0, |line| seen.push(line.to_vec())).unwrap();
        assert_eq!((position, seen.len()), (5, 1));

        std::fs::write(&path, "satu\ndua\n").unwrap();
        read(&path, position, |line| seen.push(line.to_vec())).unwrap();
        assert_eq!(seen[1], b"dua\n");
        std::fs::remove_file(path).unwrap();
    }
}
