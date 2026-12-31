/**
 * Letak gelembung di peta tab Konteks: satu kelompok adalah satu alat, dan luas gelembungnya sebanding
 * dengan tokennya. Hitungannya sama dengan `native/app/bubbles.rs`.
 */

import type { ReplayTrack } from './types';

/** Alat setelah ini digabung, supaya kelompoknya tetap terbaca. */
const TOOLS = 6;
/** Gelembung tiap alat. Sisanya digabung menjadi satu, supaya jumlah luasnya tetap benar. */
const MOST = 36;
/** Jari-jari terkecil, dibandingkan dengan gelembung yang memuat seluruh token. */
const LEAST = 0.035;
const GAP = 0.012;
const BORDER = 0.045;
/** Jari-jari terbesar di layar, supaya satu proyek tidak memenuhi petanya. */
const LARGEST = 150;

export type Circle = { x: number; y: number; r: number };

/** `link` sama berarti dihubungkan. `merged` lebih dari nol berarti gabungan beberapa isi. */
export type Item = {
  name: string;
  title: string;
  tool: string;
  tokens: number;
  /** Token seluruh rentangnya, yang menentukan tempatnya di peta. */
  total: number;
  /** Seberapa ramai pada langkah yang sedang tampil, 0 sampai 1. */
  busy: number;
  /** Alat dan nama setiap isinya. Gabungan memuat lebih dari satu. */
  parts: Pick<ReplayTrack, 'tool' | 'name'>[];
  link: string;
  merged: number;
};

/** `tool` bernilai `null` untuk gabungan alat lain. */
export type Cluster = { tool: string | null; tokens: number; items: Item[] };

const sum = (values: number[]) => values.reduce((total, value) => total + value, 0);

/**
 * Menyusun lingkaran dari yang terbesar. Yang berikutnya menyentuh dua lingkaran lain, sedekat mungkin
 * dengan pusatnya. `flat` lebih dari satu membuat susunannya melebar.
 */
function pack(radii: number[], gap: number, flat: number): Circle[] {
  const order = radii.map((_, index) => index).sort((a, b) => radii[b]! - radii[a]!);
  const placed: Circle[] = [];
  const found: Circle[] = [];
  for (const index of order) {
    const r = radii[index]!;
    const spots: [number, number][] = [];
    placed.forEach((a, at) => {
      const near = a.r + r + gap;
      spots.push([a.x + near, a.y]);
      for (const b of placed.slice(0, at)) {
        const [dx, dy] = [b.x - a.x, b.y - a.y];
        const far = Math.hypot(dx, dy);
        const other = b.r + r + gap;
        const along = (near * near - other * other + far * far) / (2 * far);
        const side = Math.sqrt(near * near - along * along);
        if (Number.isNaN(side)) continue;
        const [ux, uy] = [dx / far, dy / far];
        const [x, y] = [a.x + along * ux, a.y + along * uy];
        spots.push([x - side * uy, y + side * ux], [x + side * uy, y - side * ux]);
      }
    });
    const isFree = ([x, y]: [number, number]) =>
      placed.every((one) => Math.hypot(one.x - x, one.y - y) > one.r + r + gap - 1e-4);
    const cost = ([x, y]: [number, number]) => (x / flat) ** 2 + y * y;
    const [x, y] = spots.filter(isFree).sort((a, b) => cost(a) - cost(b))[0] ?? [0, 0];
    placed.push({ x, y, r });
    found[index] = { x, y, r };
  }
  return found;
}

const bounds = (circles: Circle[]) => ({
  left: Math.min(...circles.map((one) => one.x - one.r)),
  top: Math.min(...circles.map((one) => one.y - one.r)),
  right: Math.max(...circles.map((one) => one.x + one.r)),
  bottom: Math.max(...circles.map((one) => one.y + one.r)),
});

/** Lingkaran tiap alat, dan gelembung di dalamnya. */
export function layout(clusters: number[][], width: number, height: number) {
  const total = Math.max(1, sum(clusters.flat()));
  const inner = clusters.map((tokens) => {
    const radii = tokens.map((one) => Math.max(LEAST, Math.sqrt(one / total)));
    const circles = pack(radii, GAP, 1);
    const { left, top, right, bottom } = bounds(circles);
    return circles.map((one) => ({
      ...one,
      x: one.x - (left + right) / 2,
      y: one.y - (top + bottom) / 2,
    }));
  });
  const radii = inner.map(
    (circles) => Math.max(...circles.map((one) => Math.hypot(one.x, one.y) + one.r)) + BORDER,
  );
  const outer = pack(radii, 2 * GAP, width / height);
  const { left, top, right, bottom } = bounds(outer);
  const largest = Math.max(...inner.flat().map((one) => one.r));
  const scale = Math.min(width / (right - left), height / (bottom - top), LARGEST / largest);
  const halos = outer.map(({ x, y, r }) => ({
    x: width / 2 + (x - (left + right) / 2) * scale,
    y: height / 2 + (y - (top + bottom) / 2) * scale,
    r: r * scale,
  }));
  const homes = inner.map((circles, index) =>
    circles.map(({ x, y, r }) => ({
      x: halos[index]!.x + x * scale,
      y: halos[index]!.y + y * scale,
      r: r * scale,
    })),
  );
  return { halos, homes };
}

/** Mengelompokkan isinya menurut alat, yang terbesar di depan. */
export function clusters(items: Item[], mergedTitle: (count: number) => string): Cluster[] {
  const tools = new Map<string, Item[]>();
  for (const item of items) {
    if (item.tokens > 0) tools.set(item.tool, [...(tools.get(item.tool) ?? []), item]);
  }
  const gathered = (all: Item[]) => {
    const sorted = [...all].sort((a, b) => b.tokens - a.tokens);
    if (sorted.length <= MOST) return sorted;
    const rest = sorted.splice(MOST - 1);
    const tokens = sum(rest.map((item) => item.tokens));
    const title = mergedTitle(rest.length);
    const parts = rest.flatMap((item) => item.parts);
    const same = { tokens, total: tokens, busy: 0, parts, merged: rest.length };
    return [...sorted, { name: '', title, tool: '', link: '', ...same }];
  };
  const cluster = (tool: string | null, all: Item[]): Cluster => ({
    tool,
    tokens: sum(all.map((item) => item.tokens)),
    items: gathered(all),
  });
  const found = [...tools]
    .map(([tool, all]) => cluster(tool, all))
    .sort((a, b) => b.tokens - a.tokens);
  if (found.length <= TOOLS) return found;
  const rest = found.slice(TOOLS - 1).flatMap(({ tool }) => tools.get(tool!)!);
  return [...found.slice(0, TOOLS - 1), cluster(null, rest)];
}

/** Token yang terkumpul sampai langkah ke-`at`, dan keramaian pada langkah itu. */
export function rewind(all: Cluster[], tracks: ReplayTrack[], at: number): Cluster[] {
  const known = new Map(tracks.map((one) => [`${one.tool}/${one.name}`, one.tokens]));
  return all.map((cluster) => {
    const items = cluster.items.map((item) => {
      const parts = item.parts.flatMap(({ tool, name }) => {
        const tokens = known.get(`${tool}/${name}`);
        return tokens ? [tokens] : [];
      });
      const steps = (parts[0] ?? []).map((_, step) => sum(parts.map((one) => one[step] ?? 0)));
      const most = Math.max(1, ...steps);
      const tokens = Math.min(item.total, sum(steps.slice(0, at + 1)));
      return { ...item, tokens, busy: Math.sqrt((steps[at] ?? 0) / most) };
    });
    return { ...cluster, items, tokens: sum(items.map((item) => item.tokens)) };
  });
}

/** Pasangan yang diberi garis: hanya gelembung terbesar dari tiap alat, supaya garisnya tidak kusut. */
export function links(bubbles: { cluster: number; item: Pick<Item, 'link'> }[]) {
  const largest = new Map<string, number[]>();
  const found: [number, number][] = [];
  bubbles.forEach(({ cluster, item: { link } }, index) => {
    if (!link) return;
    const same = largest.get(link) ?? [];
    if (same.some((other) => bubbles[other]!.cluster === cluster)) return;
    found.push(...same.map((other): [number, number] => [other, index]));
    largest.set(link, [...same, index]);
  });
  return found;
}
