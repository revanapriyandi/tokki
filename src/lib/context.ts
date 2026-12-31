import type { SessionContext } from './types';

/** Sepadan dengan `LIVE_MS` di `live.rs`. */
const LIVE_MS = 10 * 60_000;

/** Bagian konteks yang sudah terisi, dalam persen. `null` bila sesinya sudah ditinggalkan. */
export const livePercent = ({ window, tokens, lastUsed }: SessionContext, now: number) =>
  window !== null && now - lastUsed < LIVE_MS ? (tokens / window) * 100 : null;
