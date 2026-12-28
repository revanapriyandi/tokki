import type { Mood } from './types';

/** `fur` warna pangkal bulu, `tip` ujungnya, `line` garis wajah yang kontras dengan bulunya. */
export const COATS = {
  black: {
    fur: '#1d1a26',
    tip: '#4b455c',
    belly: '#3a3548',
    inner: '#e58aa0',
    line: '#f7dfe4',
    nose: '#ff9db0',
  },
  white: {
    fur: '#e9dfd6',
    tip: '#ffffff',
    belly: '#ffffff',
    inner: '#ffb3c1',
    line: '#4a3640',
    nose: '#ff8fa3',
  },
  gray: {
    fur: '#7b8296',
    tip: '#c3c9d8',
    belly: '#dfe3ec',
    inner: '#ffb3c1',
    line: '#2f2a3a',
    nose: '#ff9db0',
  },
  orange: {
    fur: '#d97a34',
    tip: '#ffc27d',
    belly: '#ffe6c4',
    inner: '#ffb7b0',
    line: '#54281c',
    nose: '#ff8f8f',
  },
} as const;

export type Coat = keyof typeof COATS;

export const coatOf = (name: string) => COATS[name as Coat] ?? COATS.black;

/** Lonceng dan telinga: hijau, kuning, atau merah seperti di aplikasi. */
export const MOOD_COLOR: Record<Mood, string> = {
  calm: '#46d483',
  warn: '#ffb938',
  critical: '#ff5a5a',
  sleep: '#46d483',
};

export const IRIS: Record<Mood, string> = {
  calm: '#ffc93d',
  warn: '#ff9a3d',
  critical: '#ff6b78',
  sleep: '#ffc93d',
};

export const COOL_IRIS: Record<Mood, string> = {
  calm: '#39e6a0',
  warn: '#ffb02e',
  critical: '#ff3d4f',
  sleep: '#39e6a0',
};
