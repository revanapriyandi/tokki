import type { Group } from 'three';
import type { Emotion } from './types';

const HOPS_PER_SECOND = 2.6;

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

/** Lompatan saat berjalan atau disentuh, lengkap dengan memipih ketika mendarat. */
export function hop(group: Group, time: number, walk: number, poke: number) {
  const phase = walk === 0 ? 0 : (time * HOPS_PER_SECOND) % 1;
  const air = Math.sin(phase * Math.PI);
  const squash = walk === 0 ? 0 : Math.max(0, 0.24 - air) * 0.36;
  group.position.y = air * 0.2 + Math.sin(poke * Math.PI) * 0.22;
  group.scale.set(1 + squash, 1 - squash, 1 + squash);
}
