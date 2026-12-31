import type { Group } from './types';

/** Minggu terlama yang bisa dibuka. Sepadan dengan `OLDEST_WEEK` di `range.rs`. */
export const OLDEST_WEEK = 12;
const RANKS = 5;

export type Largest = { name: string; tokens: number };

/** Satu proyek atau model bisa dipakai beberapa alat, jadi dijumlahkan dulu. */
export function largest(groups: Group[]): Largest[] {
  const sums = new Map<string, number>();
  for (const { name, tokens } of groups) sums.set(name, (sums.get(name) ?? 0) + tokens);
  return [...sums]
    .map(([name, tokens]) => ({ name, tokens }))
    .toSorted((a, b) => b.tokens - a.tokens)
    .slice(0, RANKS);
}
