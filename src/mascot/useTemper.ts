import { useCallback, useEffect, useRef, useState } from 'react';
import type { Emotion } from './scene/types';

const POKES_UNTIL_ANGRY = 5;
const POKE_WINDOW = 4000;
const PET_PIXELS = 420;
const PET_WINDOW = 2200;
/** Digeser lebih lama dari ini membuatnya pusing. */
const DIZZY_MOVES = 90;

/** Reaksi sesaat terhadap pengguna. Setelah lewat, maskot kembali ke perasaan dari akunnya. */
export function useTemper() {
  const [reaction, setReaction] = useState<Emotion | null>(null);
  const timer = useRef(0);
  const pokes = useRef<number[]>([]);
  const petting = useRef({ since: 0, distance: 0 });
  const moves = useRef(0);

  const react = useCallback((emotion: Emotion, duration: number) => {
    clearTimeout(timer.current);
    setReaction(emotion);
    timer.current = window.setTimeout(() => setReaction(null), duration);
  }, []);
  useEffect(() => () => clearTimeout(timer.current), []);

  const poke = useCallback(() => {
    const now = Date.now();
    pokes.current = [...pokes.current.filter((time) => now - time < POKE_WINDOW), now];
    if (pokes.current.length >= POKES_UNTIL_ANGRY) react('angry', 4000);
    else react('happy', 1500);
  }, [react]);

  /** Gerakan pointer di atas maskot tanpa menekan tombol. */
  const pet = useCallback(
    (distance: number) => {
      const now = Date.now();
      if (now - petting.current.since > PET_WINDOW) petting.current = { since: now, distance: 0 };
      petting.current.distance += distance;
      if (petting.current.distance < PET_PIXELS) return;
      petting.current = { since: now, distance: 0 };
      react('love', 3000);
    },
    [react],
  );

  const lift = useCallback(() => {
    moves.current = 0;
    react('surprised', 60_000);
  }, [react]);
  const carried = useCallback(() => {
    moves.current++;
  }, []);
  const drop = useCallback(() => {
    react(
      moves.current > DIZZY_MOVES ? 'dizzy' : 'happy',
      moves.current > DIZZY_MOVES ? 3500 : 1200,
    );
    moves.current = 0;
  }, [react]);

  return { reaction, react, poke, pet, lift, carried, drop };
}
