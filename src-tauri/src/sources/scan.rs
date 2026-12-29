//! Pemindaian inkremental: hanya bagian log yang baru yang dibaca.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::UNIX_EPOCH;

use rusqlite::Connection;

use super::{CLAUDE, CODEX, COPILOT, GEMINI, HERMES, KILO, OPENCODE, PI, QWEN};
use super::{claude, codex, copilot, gemini, hermes, lines, opencode, pi, qwen};
use crate::db::accounts::{self, Limit};
use crate::db::events::{self, UsageEvent};
use crate::db::files::{self, FileMark};

const WORKERS: usize = 4;

#[derive(Clone, Copy)]
enum Kind {
    Claude,
    Codex,
    Gemini,
    Qwen,
    Pi,
}

struct Job {
    path: PathBuf,
    key: String,
    kind: Kind,
    size: u64,
    mark: FileMark,
}

struct Outcome {
    key: String,
    mark: FileMark,
    bytes: u64,
    events: Vec<UsageEvent>,
    limits: Vec<Limit>,
}

/// Mengembalikan benar bila ada data baru.
pub fn run(
    conn: &mut Connection,
    disabled: &[String],
    mut on_progress: impl FnMut(u64, u64),
) -> Result<bool, Box<dyn Error>> {
    let known = files::all(conn)?;
    let mut jobs = Vec::new();
    let wanted = |tool: &str| !disabled.iter().any(|one| one == tool);
    let [sessions, archived] = codex::roots();
    for (tool, root, kind) in [
        (CLAUDE, claude::root(), Kind::Claude),
        (CODEX, sessions, Kind::Codex),
        (CODEX, archived, Kind::Codex),
        (GEMINI, gemini::root(), Kind::Gemini),
        (QWEN, qwen::root(), Kind::Qwen),
        (PI, pi::root(), Kind::Pi),
    ] {
        if wanted(tool) {
            collect(&root, kind, &mut jobs);
        }
    }
    jobs.retain_mut(|job| match known.get(&job.key) {
        Some(mark) if mark.size == job.mark.size && mark.mtime == job.mark.mtime => false,
        // Berkas yang mengecil berarti ditulis ulang, jadi dibaca dari awal.
        Some(mark) if job.mark.size >= mark.size => {
            job.mark.position = mark.position;
            job.mark.state = mark.state.clone();
            true
        }
        _ => true,
    });

    let changed_files = !jobs.is_empty();
    if changed_files {
        read_files(conn, &jobs, &mut on_progress)?;
    }
    let after = |mark: &FileMark, (events, position)| (events, FileMark { position, ..mark.clone() });
    let mut changed = changed_files;
    for (path, tool) in [(opencode::path(), OPENCODE), (opencode::kilo_path(), KILO)] {
        if !wanted(tool) {
            continue;
        }
        changed |= import(conn, &path, |mark| Ok(after(mark, opencode::read(&path, tool, mark.position)?)))?;
    }
    if wanted(COPILOT) {
        changed |= import(conn, &copilot::path(), |mark| Ok(after(mark, copilot::read(mark.position)?)))?;
    }
    if wanted(HERMES) {
        changed |= import(conn, &hermes::path(), |mark| hermes::read(&hermes::path(), mark))?;
    }
    Ok(changed)
}

fn collect(folder: &Path, kind: Kind, jobs: &mut Vec<Job>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            collect(&path, kind, jobs);
            continue;
        }
        let name = path.to_string_lossy();
        if !(name.ends_with(".jsonl") || name.ends_with(".jsonl.zst")) {
            continue;
        }
        let mtime = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |age| age.as_millis() as i64);
        jobs.push(Job {
            key: name.into_owned(),
            path,
            kind,
            size: meta.len(),
            mark: FileMark { size: meta.len() as i64, mtime, ..Default::default() },
        });
    }
}

fn read_files(
    conn: &mut Connection,
    jobs: &[Job],
    on_progress: &mut impl FnMut(u64, u64),
) -> Result<(), Box<dyn Error>> {
    let total: u64 = jobs.iter().map(remaining).sum();
    let next = AtomicUsize::new(0);
    let (sender, receiver) = mpsc::sync_channel::<Outcome>(WORKERS * 2);

    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            let (sender, next) = (sender.clone(), &next);
            scope.spawn(move || {
                while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    // Berkas yang gagal dibuka dicoba lagi pada pemindaian berikutnya.
                    if let Ok(outcome) = read_one(job)
                        && sender.send(outcome).is_err()
                    {
                        return;
                    }
                }
            });
        }
        drop(sender);

        let mut done = 0;
        for outcome in receiver {
            done += outcome.bytes;
            store(conn, &outcome)?;
            on_progress(done, total);
        }
        Ok(())
    })
}

fn remaining(job: &Job) -> u64 {
    job.size.saturating_sub(job.mark.position as u64)
}

fn read_one(job: &Job) -> Result<Outcome, Box<dyn Error>> {
    let mut events = Vec::new();
    let mut limits = Vec::new();
    let mut mark = job.mark.clone();
    let start = mark.position as u64;
    match job.kind {
        Kind::Codex => {
            let mut state: codex::State = serde_json::from_str(&mark.state).unwrap_or_default();
            mark.position = lines::read(&job.path, start, |line| {
                if let Some(parsed) = codex::parse(line, &mut state) {
                    events.extend(parsed.event);
                    if !parsed.limits.is_empty() {
                        limits = parsed.limits;
                    }
                }
            })? as i64;
            mark.state = serde_json::to_string(&state)?;
        }
        Kind::Claude => {
            let mut state: claude::State = serde_json::from_str(&mark.state).unwrap_or_default();
            mark.position =
                lines::read(&job.path, start, |line| events.extend(claude::parse(line, &mut state)))? as i64;
            mark.state = serde_json::to_string(&state)?;
        }
        Kind::Gemini => {
            let mut state: gemini::State = serde_json::from_str(&mark.state).unwrap_or_default();
            gemini::start(&job.path, &mut state);
            mark.position =
                lines::read(&job.path, start, |line| events.extend(gemini::parse(line, &mut state)))? as i64;
            mark.state = serde_json::to_string(&state)?;
        }
        Kind::Pi => {
            let mut state: pi::State = serde_json::from_str(&mark.state).unwrap_or_default();
            mark.position =
                lines::read(&job.path, start, |line| events.extend(pi::parse(line, &mut state)))? as i64;
            mark.state = serde_json::to_string(&state)?;
        }
        Kind::Qwen => {
            mark.position = lines::read(&job.path, start, |line| events.extend(qwen::parse(line)))? as i64;
        }
    }
    Ok(Outcome { key: job.key.clone(), mark, bytes: remaining(job), events, limits })
}

/// Kejadian dan posisi baca disimpan dalam satu transaksi agar tidak pernah berselisih.
fn store(conn: &mut Connection, outcome: &Outcome) -> rusqlite::Result<()> {
    let transaction = conn.transaction()?;
    events::upsert(&transaction, &outcome.events)?;
    if let Some(limit) = outcome.limits.first()
        && let Some(account) = accounts::active_at(&transaction, CODEX, limit.observed_at)?
    {
        accounts::save_limits(&transaction, &account, &outcome.limits)?;
    }
    files::save(&transaction, &outcome.key, &outcome.mark)?;
    transaction.commit()
}

/// Database alat lain dibaca dari penanda terakhir. Alat yang tidak terpasang dilewati.
fn import(
    conn: &mut Connection,
    path: &Path,
    read: impl Fn(&FileMark) -> rusqlite::Result<(Vec<UsageEvent>, FileMark)>,
) -> rusqlite::Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    let key = path.to_string_lossy().into_owned();
    let mark = files::all(conn)?.remove(&key).unwrap_or_default();
    // Skema aplikasi lain bisa berubah kapan saja. Kegagalan di sini tidak boleh menghentikan yang lain.
    let Ok((found, latest)) = read(&mark) else { return Ok(false) };
    if latest.position == mark.position && latest.state == mark.state {
        return Ok(false);
    }
    let transaction = conn.transaction()?;
    events::upsert(&transaction, &found)?;
    files::save(&transaction, &key, &latest)?;
    transaction.commit()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::db;
    use crate::usage::pricing::Prices;
    use crate::usage::range::Filter;
    use crate::usage::summary;

    /// Memindai log asli di laptop ini ke database sementara:
    /// `TOKKI_SCAN_DB=<berkas> cargo test --release real_logs -- --ignored --nocapture`
    #[test]
    #[ignore = "membaca log asli berukuran gigabita"]
    fn real_logs() {
        let path = PathBuf::from(std::env::var("TOKKI_SCAN_DB").unwrap());
        db::migrate(&path).unwrap();
        let mut conn = db::open(&path).unwrap();
        for round in ["pertama", "kedua"] {
            let start = Instant::now();
            run(&mut conn, &[], |_, _| {}).unwrap();
            println!("pemindaian {round}: {:?}", start.elapsed());
        }
        let mut statement = conn
            .prepare("SELECT tool, count(*), sum(input+cache_read+write_5m+write_1h+output) FROM events GROUP BY 1")
            .unwrap();
        let rows = statement
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)))
            .unwrap();
        for row in rows {
            println!("{:?}", row.unwrap());
        }
        let year = Filter { days: 366, ..Default::default() };
        for group in summary::build(&conn, &year, &Prices::default()).unwrap().tools {
            println!("biaya {}: {:.4}", group.tool, group.totals.cost);
        }
    }
}
