import type { Price, Totals } from './types';

export const PRICE_FIELDS = ['input', 'output', 'cacheRead', 'cacheWrite'] as const;
export type PriceDraft = [string, string, string, string];

/** Menerima koma maupun titik sebagai tanda desimal. */
export function parseNumber(text: string) {
  const value = text.trim() === '' ? NaN : Number(text.trim().replace(',', '.'));
  return Number.isFinite(value) && value >= 0 ? value : null;
}

/** Cache yang kosong dihitung sama dengan input, seperti model tanpa potongan cache. */
export function readPrice([input, output, read, write]: PriceDraft): Price | null {
  const base = parseNumber(input);
  const cache = (text: string) => (text.trim() ? parseNumber(text) : base);
  const [out, cacheRead, cacheWrite] = [parseNumber(output), cache(read), cache(write)];
  if (base === null || out === null || cacheRead === null || cacheWrite === null) return null;
  return {
    input: base,
    output: out,
    cacheRead,
    cacheWrite5m: cacheWrite,
    cacheWrite1h: cacheWrite,
  };
}

export const writePrice = (price: Price): PriceDraft => [
  String(price.input),
  String(price.output),
  String(price.cacheRead),
  String(price.cacheWrite5m),
];

/** Beberapa angka yang ditempel sekaligus, misalnya `3 / 15 / 0,3 / 3,75`. */
export const splitNumbers = (text: string) =>
  text
    .split(/[\s/;|$]+/)
    .map((part) => part.replace(/^\D+|\D+$/g, ''))
    .filter((part) => parseNumber(part) !== null);

export const worth = (totals: Totals, price: Price) =>
  (totals.input * price.input +
    totals.output * price.output +
    totals.cacheRead * price.cacheRead +
    totals.cacheWrite * price.cacheWrite5m) /
  1e6;
