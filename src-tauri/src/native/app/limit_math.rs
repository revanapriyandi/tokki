//! Perhitungan limit, sama dengan `src/lib/limits.ts`.

use crate::accounts::view::AccountView;
use crate::db::accounts::Limit;
use crate::native::words::Words;
use crate::notify::is_current;

const MINUTE: i64 = 60_000;
/// Di awal periode, laju pemakaian belum cukup untuk memperkirakan apa pun.
const MIN_ELAPSED: f64 = 0.05;
/// Laju terakhir dihitung dari seperlima periode, supaya jeda istirahat ikut terbaca.
const RECENT: f64 = 0.2;

/// Bagian periode yang sudah berjalan, 0 sampai 1.
pub fn elapsed(limit: &Limit, now: i64) -> Option<f64> {
    let resets = limit.resets_at.filter(|_| limit.minutes > 0)?;
    Some((1.0 - (resets - now) as f64 / (limit.minutes * MINUTE) as f64).clamp(0.0, 1.0))
}

/// Kenaikan persen per milidetik belakangan ini, atau `None` bila riwayatnya terlalu pendek.
fn recent_rate(limit: &Limit, points: &[(i64, f64)], now: i64) -> Option<f64> {
    let length = (limit.minutes * MINUTE) as f64;
    let start = limit.resets_at? - limit.minutes * MINUTE;
    let since = (now - (length * RECENT) as i64).max(start);
    let before = points
        .iter()
        .rfind(|(time, _)| *time <= since)
        .or_else(|| points.iter().find(|(time, _)| *time > since))?;
    let from = before.0.max(since);
    // Titik dari periode sebelumnya tidak berlaku lagi, karena periode ini mulai dari nol.
    let used = if before.0 < start { 0.0 } else { before.1 };
    let passed = (now - from) as f64;
    (passed >= length * MIN_ELAPSED).then_some((limit.used - used) / passed)
}

/// Perkiraan waktu habis bila laju saat ini berlanjut, atau `None` bila cukup sampai reset.
pub fn runs_out_at(limit: &Limit, now: i64, points: &[(i64, f64)]) -> Option<i64> {
    let progress = elapsed(limit, now).filter(|progress| *progress >= MIN_ELAPSED)?;
    if limit.used <= 0.0 || limit.used >= 100.0 {
        return None;
    }
    let average = limit.used / (progress * (limit.minutes * MINUTE) as f64);
    let rate = recent_rate(limit, points, now).unwrap_or(average);
    let time = now + ((100.0 - limit.used) / rate) as i64;
    (rate > 0.0 && Some(time) < limit.resets_at).then_some(time)
}

/// Sepadan dengan `REQUESTED` di `policy.rs`: pengguna meminta cek dan akunnya menunggu giliran.
pub fn is_requested(account: &AccountView) -> bool {
    account.checkable && account.next_at == Some(1)
}

pub fn highest(account: &AccountView, now: i64) -> Option<&Limit> {
    let current = account.limits.iter().filter(|limit| is_current(limit, now));
    current.reduce(|top, limit| if top.used >= limit.used { top } else { limit })
}

pub fn window_name(words: Words, limit: &Limit) -> String {
    let key = format!("window.{}", limit.window);
    let named = ["five_hour", "seven_day", "seven_day_opus", "seven_day_sonnet", "mcp", "credit", "premium"];
    if named.contains(&limit.window.as_str()) {
        return words.t(&key).to_owned();
    }
    // Antigravity membagi jatah per model, jadi namanya sudah nama model.
    if limit.minutes <= 0 {
        return limit.window.clone();
    }
    let (key, unit) = if limit.minutes >= 1440 { ("window.days", 1440.0) } else { ("window.hours", 60.0) };
    words.fill(key, &[("count", &format!("{:.0}", (limit.minutes as f64 / unit).round()))])
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 3_600_000;

    fn limit(used: f64, resets_at: i64) -> Limit {
        Limit {
            window: "five_hour".into(),
            minutes: 300,
            used,
            resets_at: Some(resets_at),
            observed_at: 0,
            origin: "api".into(),
        }
    }

    #[test]
    fn predicts_when_a_limit_runs_out() {
        // Dua jam berjalan dari lima jam, terpakai 80%: habis setengah jam lagi.
        assert_eq!(runs_out_at(&limit(80.0, 3 * HOUR), 0, &[]), Some(HOUR / 2));
        assert_eq!(runs_out_at(&limit(20.0, 3 * HOUR), 0, &[]), None);
        assert_eq!(runs_out_at(&limit(100.0, 3 * HOUR), 0, &[]), None);
        // Tidak bertambah selama satu jam terakhir.
        assert_eq!(runs_out_at(&limit(80.0, 3 * HOUR), 0, &[(-HOUR, 80.0)]), None);
        assert_eq!(runs_out_at(&limit(80.0, 3 * HOUR), 0, &[(-HOUR, 40.0)]), Some(HOUR / 2));
        // Titik dari periode lalu tidak dipakai sebagai awal.
        let ending = runs_out_at(&limit(60.0, 9 * HOUR / 2), 0, &[(-HOUR, 90.0)]).unwrap();
        assert!((ending - HOUR / 3).abs() < 2);
    }
}
