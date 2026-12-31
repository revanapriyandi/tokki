import { describe, expect, it } from 'vitest';
import { daysLeft, projectBudgets } from './budget';
import { normalizeModel } from './compare';
import { livePercent } from './context';
import { createFormatter, folderName, isoDay, maskEmail } from './format';
import { clusters, layout, links, rewind, type Item } from './bubbles';
import { persona } from './recap';
import { apart, dots, nearestTurn, project, LATITUDE } from './globe';
import { insights } from './insights';
import { isCurrent, runsOutAt } from './limits';
import { bars, slices } from './overview';
import { readPrice, splitNumbers } from './prices';
import { largest } from './report';
import { ticks } from './scale';
import type { Group, Limit, SessionContext, Summary, Totals } from './types';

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

describe('ringkasan', () => {
  const totals = (tokens: number) => ({ tokens }) as Totals;
  const tools = ['claude', 'codex', 'gemini', 'qwen', 'pi'];
  const summary = {
    tools: tools.map((tool, index) => ({ tool, ...totals(50 - index * 10) })),
    projects: [{ name: 'a', tool: 'qwen', ...totals(20) }],
    buckets: Array.from({ length: 90 }, (_, start) => ({ start, tools: { claude: totals(1) } })),
  } as unknown as Summary;

  it('menggabung alat kecil tanpa kehilangan token', () => {
    const found = slices(summary);
    expect(found.map((slice) => slice.tool)).toEqual(['claude', 'codex', 'gemini', null]);
    expect(found.at(-1)).toMatchObject({ tokens: 30, projects: [{ name: 'a', tokens: 20 }] });
  });

  it('menggabung rentang panjang per minggu yang berakhir hari ini', () => {
    const found = bars(summary);
    expect([found.weekly, found.bars.length, found.bars.at(-1)!.start]).toEqual([true, 13, 83]);
    expect(found.bars.reduce((sum, bar) => sum + bar.tokens[0]!, 0)).toBe(90);
  });

  it('memberi titik sebanding dengan token dan memutar bola lewat jalan terdekat', () => {
    const all = dots([[700, 200], [99], [1]]);
    const count = (slice: number) => all.filter((dot) => dot.slice === slice).length;
    expect([count(0), count(1), count(2)]).toEqual([270, 30, 1]);
    expect(nearestTurn(0.1, 6)).toBeCloseTo(6 - 2 * Math.PI);
    expect(project(LATITUDE, 0).z).toBeGreaterThan(0.9);
    expect(apart(4)).toBe(1.4);
  });

  it('menyusun gelembung tanpa bertumpuk, dan luasnya mengikuti token', () => {
    const { halos, homes } = layout([[900, 40, 3], [80], [1]], 520, 240);
    const isApart = (all: typeof halos) =>
      all.every((a, index) =>
        all.slice(index + 1).every((b) => Math.hypot(a.x - b.x, a.y - b.y) > a.r + b.r),
      );
    expect(isApart(halos) && isApart(homes.flat())).toBe(true);
    expect((homes[0]![0]!.r / homes[1]![0]!.r) ** 2).toBeCloseTo(900 / 80);
    expect(halos.every(({ x, y, r }) => x - r > -0.1 && y - r > -0.1 && y + r < 240.1)).toBe(true);
  });

  it('menggabung gelembung kecil tanpa kehilangan token, dan menghubungkan yang terbesar', () => {
    const item = (tool: string, tokens: number, link = ''): Item => ({
      ...{ name: String(tokens), title: '', tool, tokens, link },
      ...{ total: tokens, busy: 0, parts: [{ tool, name: String(tokens) }], merged: 0 },
    });
    const many = Array.from({ length: 50 }, (_, index) => item('pi', index + 1));
    const [found] = clusters(many, String);
    expect([found!.items.length, found!.items.at(-1)!.merged]).toEqual([36, 15]);
    expect(found!.items.reduce((sum, one) => sum + one.tokens, 0)).toBe(1275);
    const bubbles = ['a', 'a', '', 'a'].map((link, index) => ({
      cluster: index === 3 ? 1 : 0,
      item: item('pi', 1, link),
    }));
    expect(links(bubbles)).toEqual([[0, 3]]);
  });

  it('memutar peta dari awal tanpa melewati jumlah seluruhnya', () => {
    const items = [30, 10].map((tokens) => ({
      ...{ name: String(tokens), title: '', tool: 'pi', tokens, link: '' },
      ...{ total: tokens, busy: 0, parts: [{ tool: 'pi', name: String(tokens) }], merged: 0 },
    }));
    const tracks = [
      { tool: 'pi', name: '30', tokens: [10, 0, 20] },
      { tool: 'pi', name: '10', tokens: [0, 10, 0] },
    ];
    const all = clusters(items, String);
    const at = (step: number) => rewind(all, tracks, step)[0]!;
    expect(at(0).items.map((one) => one.tokens)).toEqual([10, 0]);
    expect(at(1).items[1]!.busy).toBe(1);
    expect([at(0).tokens, at(2).tokens]).toEqual([10, 40]);
  });

  it('menamai gaya kerja dari jam tersibuknya', () => {
    const at = (...busy: number[]) =>
      persona(Array.from({ length: 24 }, (_, hour) => Number(busy.includes(hour))));
    expect([at(6, 7), at(13), at(20, 21), at(23, 1, 2)]).toEqual([
      'morning',
      'day',
      'evening',
      'night',
    ]);
  });

  it('menghitung hari tersisa termasuk hari ini', () => {
    expect(daysLeft(new Date(2026, 1, 28, 23).getTime())).toBe(1);
    expect(daysLeft(new Date(2026, 11, 1).getTime())).toBe(31);
  });

  it('menghitung isi konteks hanya untuk sesi yang masih berjalan', () => {
    const session = { window: 200, tokens: 150, lastUsed: 0 } as SessionContext;
    expect(livePercent(session, 60_000)).toBe(75);
    expect(livePercent(session, HOUR)).toBeNull();
    expect(livePercent({ ...session, window: null }, 0)).toBeNull();
  });

  it('menjumlahkan proyek yang dikerjakan beberapa alat', () => {
    const project = (name: string, tokens: number) => ({ name, ...totals(tokens) }) as Group;
    const projects = [project('a', 5), project('b', 4), project('b', 3)];
    expect(largest(projects)).toEqual([
      { name: 'b', tokens: 7 },
      { name: 'a', tokens: 5 },
    ]);
  });

  it('mengurutkan anggaran proyek dari yang paling dekat ke batasnya', () => {
    const noon = new Date(2026, 11, 16, 12).getTime();
    const found = projectBudgets(
      { a: 100, b: 10 },
      [
        ['a', 20],
        ['b', 9],
      ],
      noon,
    );
    expect(found.map((one) => one.path)).toEqual(['b', 'a']);
    expect(found[1]!.forecast).toBeCloseTo(40);
  });

  it('mengenali ejaan model yang berbeda', () => {
    expect(normalizeModel('anthropic/claude-opus-5.6-20260901')).toBe('claude-opus-5-6');
    expect(normalizeModel('gpt-5.5')).toBe('gpt-5.5');
  });
});
