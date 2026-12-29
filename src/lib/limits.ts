import type { Account, Limit, Point } from './types';

const MINUTE = 60_000;
/** Di awal periode, laju pemakaian belum cukup untuk memperkirakan apa pun. */
const MIN_ELAPSED = 0.05;

/** Limit yang waktu resetnya sudah lewat tidak lagi menggambarkan keadaan sekarang. */
export const isCurrent = (limit: Limit, now: number) =>
  limit.resetsAt === null || limit.resetsAt > now;

/** Bagian periode yang sudah berjalan, 0 sampai 1. */
export function elapsed(limit: Limit, now: number) {
  if (limit.resetsAt === null || limit.minutes <= 0) return null;
  const length = limit.minutes * MINUTE;
  return Math.min(1, Math.max(0, 1 - (limit.resetsAt - now) / length));
}

/** Laju terakhir dihitung dari seperlima periode, supaya jeda istirahat ikut terbaca. */
const RECENT = 0.2;

/** Kenaikan persen per milidetik belakangan ini, atau `null` bila riwayatnya terlalu pendek. */
function recentRate(limit: Limit, points: Point[], now: number) {
  const length = limit.minutes * MINUTE;
  const start = limit.resetsAt! - length;
  const since = Math.max(now - length * RECENT, start);
  const before =
    points.findLast(([time]) => time <= since) ?? points.find(([time]) => time > since);
  if (!before) return null;
  const from = Math.max(before[0], since);
  // Titik dari periode sebelumnya tidak berlaku lagi, karena periode ini mulai dari nol.
  const used = before[0] < start ? 0 : before[1];
  return now - from >= length * MIN_ELAPSED ? (limit.used - used) / (now - from) : null;
}

/** Perkiraan waktu habis bila laju saat ini berlanjut, atau `null` bila cukup sampai reset. */
export function runsOutAt(limit: Limit, now: number, points: Point[] = []) {
  const progress = elapsed(limit, now);
  if (progress === null || progress < MIN_ELAPSED || limit.used <= 0 || limit.used >= 100)
    return null;
  const average = limit.used / (progress * limit.minutes * MINUTE);
  const rate = recentRate(limit, points, now) ?? average;
  if (rate <= 0) return null;
  const time = now + (100 - limit.used) / rate;
  return time < limit.resetsAt! ? time : null;
}

/** Sepadan dengan `REQUESTED` di `policy.rs`: pengguna meminta cek dan akunnya menunggu giliran. */
export const isRequested = (account: Account) => account.checkable && account.nextAt === 1;

export function highest(account: Account, now: number) {
  return account.limits
    .filter((limit) => isCurrent(limit, now))
    .reduce<Limit | null>((top, limit) => (top && top.used >= limit.used ? top : limit), null);
}
