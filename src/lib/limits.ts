import type { Account, Limit } from './types';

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

/** Perkiraan waktu habis bila laju rata-rata periode ini berlanjut, atau `null` bila cukup sampai reset. */
export function runsOutAt(limit: Limit, now: number) {
  const progress = elapsed(limit, now);
  if (progress === null || progress < MIN_ELAPSED || limit.used <= 0 || limit.used >= 100)
    return null;
  const start = limit.resetsAt! - limit.minutes * MINUTE;
  const time = start + (now - start) * (100 / limit.used);
  return time < limit.resetsAt! ? time : null;
}

export function highest(account: Account, now: number) {
  return account.limits
    .filter((limit) => isCurrent(limit, now))
    .reduce<Limit | null>((top, limit) => (top && top.used >= limit.used ? top : limit), null);
}
