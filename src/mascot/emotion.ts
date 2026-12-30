import { highest, isCurrent, runsOutAt } from '@/lib/limits';
import type { Account, Settings } from '@/lib/types';
import type { Emotion, Mood } from './scene/types';

const MINUTE = 60_000;
/** Selama ini setelah reset, maskot masih merayakannya. */
const JOY = 30 * MINUTE;
/** Penurunan sebesar ini hanya terjadi karena reset. */
const RESET_DROP = 20;

type Levels = Pick<Settings, 'warnPercent' | 'criticalPercent'>;
export type Feeling = { emotion: Emotion; mood: Mood };

/** Akun yang diikuti maskot: pilihan pengguna, akun yang alatnya sedang bekerja, atau semua akun yang sedang masuk. */
export function followed(accounts: Account[], chosen: string, live: string[] = []) {
  const allowed = accounts.filter((account) => account.allowed);
  const one = allowed.filter((account) => account.id === chosen);
  if (one.length > 0) return one;
  // Bila yang bekerja belum punya akun yang disambungkan, limit alat lain tidak dipinjam untuk mewakilinya.
  return allowed.filter(
    (account) => account.active && (live.length === 0 || live.includes(account.tool)),
  );
}

/** Perasaan dari keadaan akun. Yang paling mendesak didahulukan. */
export function feeling(accounts: Account[], levels: Levels, idle: boolean, now: number): Feeling {
  const peak = Math.max(0, ...accounts.map((account) => highest(account, now)?.used ?? 0));
  const has = (...statuses: Account['status'][]) =>
    accounts.some((account) => statuses.includes(account.status));

  if (has('rejected', 'expired')) return { emotion: 'angry', mood: 'warn' };
  if (peak >= 99.5) return { emotion: 'sad', mood: 'critical' };
  if (peak >= levels.criticalPercent) return { emotion: 'panic', mood: 'critical' };
  if (peak >= levels.warnPercent || accounts.some((account) => tooFast(account, now))) {
    return { emotion: 'worried', mood: 'warn' };
  }
  if (accounts.some((account) => justReset(account, now)))
    return { emotion: 'happy', mood: 'calm' };
  if (has('unreachable', 'unreadable', 'rateLimited')) return { emotion: 'dizzy', mood: 'warn' };
  return idle ? { emotion: 'sleep', mood: 'sleep' } : { emotion: 'calm', mood: 'calm' };
}

/** Sudah lebih dari separuh terpakai dan akan habis sebelum reset. */
function tooFast(account: Account, now: number) {
  return account.limits.some(
    (limit) =>
      isCurrent(limit, now) &&
      limit.used >= 50 &&
      runsOutAt(limit, now, account.history[limit.window]) !== null,
  );
}

function justReset(account: Account, now: number) {
  return Object.values(account.history).some((points) => {
    const [before, after] = points.slice(-2);
    return before && after && before[1] - after[1] >= RESET_DROP && now - after[0] < JOY;
  });
}
