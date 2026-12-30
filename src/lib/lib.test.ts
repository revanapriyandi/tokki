import { describe, expect, it } from 'vitest';
import { createFormatter, folderName, isoDay, maskEmail } from './format';
import { insights } from './insights';
import { isCurrent, runsOutAt } from './limits';
import { readPrice, splitNumbers } from './prices';
import { ticks } from './scale';
import type { Limit, Summary, Totals } from './types';

const HOUR = 3_600_000;
const limit = (used: number, resetsAt: number | null): Limit => ({
  window: 'five_hour',
  minutes: 300,
  used,
  resetsAt,
  observedAt: 0,
  origin: 'api',
});

describe('format', () => {
  it('memakai satuan K, M, dan B', () => {
    expect(createFormatter('id').compact(19_700_000_000)).toBe('19,7B');
    expect(createFormatter('en').compact(162_000_000)).toBe('162M');
    expect(createFormatter('en').compact(999_950)).toBe('1M');
    expect(createFormatter('id').compact(950)).toBe('950');
  });

  it('menulis 59,6 menit sebagai satu jam', () => {
    expect(createFormatter('id').relative(-59.6 * 60_000, 0)).toBe('1 jam yang lalu');
  });

  it('menyamarkan email dan memendekkan folder', () => {
    expect(maskEmail('nama@contoh.id')).toBe('n•••@contoh.id');
    expect(maskEmail('namapanjang@contoh.id')).toBe('na•••ng@contoh.id');
    expect(folderName('C:\\Users\\a\\Projects\\Tokki')).toBe('Tokki');
    expect(isoDay(new Date(2026, 0, 5, 23).getTime())).toBe('2026-01-05');
  });
});

describe('limit', () => {
  it('memperkirakan kapan jatah habis', () => {
    // Dua jam berjalan dari lima jam, terpakai 80%: habis setengah jam lagi.
    expect(runsOutAt(limit(80, 3 * HOUR), 0)).toBe(HOUR / 2);
    expect(runsOutAt(limit(20, 3 * HOUR), 0)).toBeNull();
    expect(runsOutAt(limit(100, 3 * HOUR), 0)).toBeNull();
    expect(runsOutAt(limit(50, null), 0)).toBeNull();
  });

  it('mengutamakan laju terakhir daripada rata-rata', () => {
    // Terpakai 80%, tetapi tidak bertambah selama satu jam terakhir.
    expect(runsOutAt(limit(80, 3 * HOUR), 0, [[-HOUR, 80]])).toBeNull();
    // Naik 40% dalam satu jam terakhir: sisa 20% habis dalam setengah jam.
    expect(runsOutAt(limit(80, 3 * HOUR), 0, [[-HOUR, 40]])).toBe(HOUR / 2);
  });

  it('tidak memakai titik dari periode sebelumnya sebagai awal', () => {
    // Setengah jam berjalan dan sudah 60%, padahal periode lalu berakhir di 90%.
    expect(runsOutAt(limit(60, 4.5 * HOUR), 0, [[-HOUR, 90]])).toBeCloseTo(HOUR / 3);
  });

  it('mengabaikan periode yang sudah berganti', () => {
    expect(isCurrent(limit(90, 5), 10)).toBe(false);
    expect(isCurrent(limit(90, null), 10)).toBe(true);
  });
});

describe('ticks', () => {
  it('menutupi nilai terbesar dengan angka bulat', () => {
    expect(ticks(4.2e9)).toEqual([0, 2e9, 4e9, 6e9]);
    expect(ticks(0)).toEqual([0, 1]);
    expect(ticks(7).at(-1)).toBeGreaterThanOrEqual(7);
  });
});

describe('insights', () => {
  const totals = (tokens: number, cacheRead: number) =>
    ({ tokens, cacheRead, input: tokens - cacheRead, cacheWrite: 0 }) as Totals;
  const day = (start: number, tokens: number) => ({
    start,
    tools: { claude: totals(tokens, tokens) },
  });
  const summary = (tokens: number[]): Summary =>
    ({
      hourly: false,
      sessions: 9,
      totals: totals(1000, 950),
      buckets: tokens.map((value, index) => day(index, value)),
      projects: [{ name: 'a', ...totals(100, 60) }],
      topSessions: [{ project: 'a', ...totals(50, 50) }],
    }) as unknown as Summary;

  it('hanya menyebut hal yang benar-benar menonjol', () => {
    expect(insights(summary([100, 100, 110, 400])).map((item) => item.kind)).toEqual([
      'spike',
      'cache',
    ]);
    expect(insights(summary([100, 100, 110, 120])).map((item) => item.kind)).toEqual(['cache']);
  });
});

describe('harga', () => {
  it('membaca angka yang ditempel sekaligus dalam kedua bahasa', () => {
    expect(splitNumbers('3 / 15 / 0,3 / 3,75')).toEqual(['3', '15', '0,3', '3,75']);
    expect(splitNumbers('$3.00\t$15.00')).toEqual(['3.00', '15.00']);
  });

  it('menghitung cache yang kosong sama dengan input', () => {
    expect(readPrice(['2,5', '10', '', '3'])).toMatchObject({ cacheRead: 2.5, cacheWrite1h: 3 });
    expect(readPrice(['2', '', '', ''])).toBeNull();
  });
});
