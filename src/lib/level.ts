import type { Level } from './types';

/** Hadiah dan level terbukanya. Sepadan dengan `REWARDS` di `level.rs`. `spin` adalah gerakan. */
export const REWARDS = [
  ['ribbon', 2],
  ['party', 4],
  ['spin', 6],
  ['scholar', 8],
  ['crown', 12],
] as const;

export const hasReward = (level: Level | null, reward: string) =>
  REWARDS.some(([name, at]) => name === reward && at <= (level?.level ?? 0));
