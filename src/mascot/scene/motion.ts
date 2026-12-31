import type { Group } from 'three';
import { crouch, dangle } from './rig';
import type { Emotion, Frame } from './types';

const HOPS_PER_SECOND = 2.6;
/** Kepala tetap menghadap pengguna walau badannya menyamping saat berjalan. */
export const HEAD_BACK = 0.5;

/** Kemiringan kepala: penasaran memiringkan, panik dan marah gemetar, pusing oleng. */
export function tilt(emotion: Emotion, time: number) {
  switch (emotion) {
    case 'curious':
      return 0.24 + Math.sin(time * 1.2) * 0.04;
    case 'happy':
    case 'love':
      return Math.sin(time * 5) * 0.1;
    case 'angry':
      return Math.sin(time * 30) * 0.03;
    case 'dizzy':
      return Math.sin(time * 4) * 0.22;
    case 'bored':
      return 0.13;
    case 'panic':
      return Math.sin(time * 38) * 0.022;
    default:
      return Math.sin(time * 0.7) * 0.035;
  }
}

/** Lompatan stiker, yang tidak berkaki, saat berjalan atau disentuh. Lengkap dengan memipih ketika mendarat. */
export function hop(
  group: Group,
  { time, walk, poke, land, swing }: Pick<Frame, 'time' | 'walk' | 'poke' | 'land' | 'swing'>,
) {
  const phase = walk === 0 ? 0 : (time * HOPS_PER_SECOND) % 1;
  const air = Math.sin(phase * Math.PI);
  const squash = (walk === 0 ? 0 : Math.max(0, 0.24 - air) * 0.36) + crouch(land) * 0.2;
  group.position.y = air * 0.2 + Math.sin(poke * Math.PI) * 0.22;
  group.scale.set(1 + squash, 1 - squash, 1 + squash);
  dangle(group, swing);
}
