import type { Emotion } from './types';

export type Eyes = 'open' | 'arc' | 'shut' | 'cross' | 'heart' | 'half';
export type Mouth =
  'cat' | 'grin' | 'small' | 'wave' | 'frown' | 'open' | 'pout' | 'smirk' | 'deadpan';

export type Expression = {
  eyes: Eyes;
  mouth: Mouth;
  /** Besar pupil dibanding iris. */
  pupil: number;
  /** Besar mata, 1 adalah ukuran biasa. */
  size: number;
  /** Kemiringan alis: positif cemas, negatif marah, nol tanpa alis. */
  brow: number;
  blush: number;
  tear: boolean;
};

const BASE: Expression = {
  eyes: 'open',
  mouth: 'cat',
  pupil: 0.72,
  size: 1,
  brow: 0,
  blush: 0.45,
  tear: false,
};

export const EXPRESSIONS: Record<Emotion, Expression> = {
  calm: BASE,
  happy: { ...BASE, eyes: 'arc', mouth: 'grin', blush: 1 },
  love: { ...BASE, eyes: 'heart', blush: 1 },
  curious: { ...BASE, pupil: 0.86, size: 1.1, mouth: 'small' },
  surprised: { ...BASE, pupil: 0.42, size: 1.14, mouth: 'open' },
  worried: { ...BASE, pupil: 0.8, brow: 0.32, mouth: 'wave', blush: 0.3 },
  panic: { ...BASE, pupil: 0.34, size: 1.14, brow: 0.42, mouth: 'open', blush: 0.2, tear: true },
  angry: { ...BASE, pupil: 0.55, size: 0.96, brow: -0.62, mouth: 'pout', blush: 0.8 },
  sad: { ...BASE, pupil: 0.88, size: 1.05, brow: 0.46, mouth: 'frown', tear: true },
  dizzy: { ...BASE, eyes: 'cross', mouth: 'wave' },
  bored: { ...BASE, eyes: 'half', mouth: 'small' },
  sleep: { ...BASE, eyes: 'shut', mouth: 'small', blush: 0.7 },
};

const COOL: Expression = { ...BASE, mouth: 'smirk', pupil: 0.3, blush: 0 };

/** Gaya keren menahan diri: matanya tajam, mulutnya hemat, dan tidak ada pipi merona. */
export const COOL_EXPRESSIONS: Record<Emotion, Expression> = {
  calm: COOL,
  happy: { ...COOL, mouth: 'grin', pupil: 0.5 },
  love: { ...COOL, eyes: 'arc', blush: 0.55 },
  curious: { ...COOL, pupil: 0.55, size: 1.08, mouth: 'small' },
  surprised: { ...COOL, pupil: 0.16, size: 1.16, mouth: 'open' },
  worried: { ...COOL, pupil: 0.45, brow: 0.28, mouth: 'wave' },
  panic: { ...COOL, pupil: 0.14, size: 1.16, brow: 0.36, mouth: 'open' },
  angry: { ...COOL, pupil: 0.16, brow: -0.5, mouth: 'pout' },
  sad: { ...COOL, pupil: 0.6, brow: 0.4, mouth: 'frown' },
  dizzy: { ...COOL, eyes: 'cross', mouth: 'wave' },
  bored: { ...COOL, eyes: 'half', mouth: 'small' },
  sleep: { ...COOL, eyes: 'shut', mouth: 'small' },
};

const BOSS: Expression = { ...BASE, mouth: 'deadpan', pupil: 0.09, blush: 0 };

/** Bos jarang menunjukkan perasaan, jadi perubahan kecil pun terasa berarti. */
export const BOSS_EXPRESSIONS: Record<Emotion, Expression> = {
  calm: BOSS,
  happy: { ...BOSS, eyes: 'arc', mouth: 'smirk' },
  love: { ...BOSS, eyes: 'arc', blush: 0.7 },
  curious: { ...BOSS, pupil: 0.4 },
  surprised: { ...BOSS, pupil: 0.62, size: 1.12, mouth: 'open' },
  worried: { ...BOSS, pupil: 0.3, brow: 0.26, mouth: 'wave' },
  panic: { ...BOSS, pupil: 0.16, size: 1.14, brow: 0.36, mouth: 'open' },
  angry: { ...BOSS, pupil: 0.12, brow: -0.5, mouth: 'pout' },
  sad: { ...BOSS, pupil: 0.5, brow: 0.38, mouth: 'frown', tear: true },
  dizzy: { ...BOSS, eyes: 'cross', mouth: 'wave' },
  bored: { ...BOSS, eyes: 'half' },
  sleep: { ...BOSS, eyes: 'shut' },
};

const MEME: Expression = { ...BASE, mouth: 'deadpan', pupil: 0.84, blush: 0 };

/** Wajahnya hampir tidak berubah, dan di situlah lucunya. */
export const MEME_EXPRESSIONS: Record<Emotion, Expression> = {
  calm: MEME,
  happy: { ...MEME, eyes: 'arc', mouth: 'grin' },
  love: { ...MEME, eyes: 'heart', mouth: 'small' },
  curious: { ...MEME, pupil: 0.94, size: 1.12 },
  surprised: { ...MEME, pupil: 0.5, size: 1.25, mouth: 'open' },
  worried: { ...MEME, brow: 0.3, mouth: 'wave' },
  panic: { ...MEME, pupil: 0.4, size: 1.3, brow: 0.36, mouth: 'open', tear: true },
  angry: { ...MEME, pupil: 0.6, brow: -0.5, mouth: 'pout' },
  sad: { ...MEME, pupil: 0.95, brow: 0.42, mouth: 'frown', tear: true },
  dizzy: { ...MEME, eyes: 'cross', mouth: 'wave' },
  bored: { ...MEME, eyes: 'half' },
  sleep: { ...MEME, eyes: 'shut', mouth: 'small' },
};
