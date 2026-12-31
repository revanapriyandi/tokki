import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '@/lib/api';
import type { Settings } from '@/lib/types';
import lines from './lines.json';
import type { Nature } from './natures';

const FIRST_MS = 18_000;
const HOVER_MS = 1600;
const HOVER_GAP_MS = 6 * 60_000;

type Occasion = keyof (typeof lines)['id']['cute'];

const pick = <T>(list: T[]) => list[Math.floor(Math.random() * list.length)]!;

/** Sesekali menyapa dengan kalimat bawaannya. Kalimatnya sama dengan versi Windows. */
export function useTalk(
  { mascotTalks, mascotKind, language }: Settings,
  habit: Nature['habit'],
  enabled: boolean,
  hovered: boolean,
) {
  const [speech, setSpeech] = useState<string | null>(null);
  const timer = useRef(0);
  const lastHover = useRef(-Infinity);

  const speak = useCallback(
    (occasion: Occasion) => {
      if (!mascotTalks) return;
      const own = lines[language][mascotKind === 'image' ? 'cute' : mascotKind];
      const line = pick(own[occasion]);
      clearTimeout(timer.current);
      // Jendelanya diperbesar dulu supaya balonnya muat.
      void api.mascotOpen(true).then(() => setSpeech(line));
      timer.current = window.setTimeout(
        () => {
          setSpeech(null);
          void api.mascotOpen(false);
        },
        2400 + line.length * 65,
      );
    },
    [mascotTalks, mascotKind, language],
  );

  useEffect(() => () => clearTimeout(timer.current), []);

  useEffect(() => {
    if (!enabled || !mascotTalks) return;
    const [least, most] = habit.chatty;
    let next = 0;
    const wait = (time: number) => {
      next = window.setTimeout(() => {
        const hour = new Date().getHours();
        speak((hour >= 23 || hour < 5) && Math.random() < 0.5 ? 'late' : 'chat');
        wait((least + Math.random() * (most - least)) * 60_000);
      }, time);
    };
    wait(FIRST_MS);
    return () => clearTimeout(next);
  }, [enabled, mascotTalks, habit, speak]);

  useEffect(() => {
    if (!hovered || !enabled) return;
    const waiting = setTimeout(() => {
      if (performance.now() - lastHover.current < HOVER_GAP_MS) return;
      lastHover.current = performance.now();
      speak('hover');
    }, HOVER_MS);
    return () => clearTimeout(waiting);
  }, [hovered, enabled, speak]);

  return [speech, speak] as const;
}
