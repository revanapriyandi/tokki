import { listen } from '@tauri-apps/api/event';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '@/lib/api';
import type { Settings } from '@/lib/types';
import type lines from './lines.json';
import type { Nature } from './natures';

const FIRST_MS = 18_000;
const HOVER_MS = 1600;
const HOVER_GAP_MS = 6 * 60_000;

type Occasion = keyof (typeof lines)['id']['cute'];

/** Sepadan dengan pembagian jam di `talk.rs`. */
function occasionAt(hour: number): Occasion {
  if (hour >= 23 || hour < 5) return 'late';
  if (hour < 10) return 'morning';
  if (hour >= 11 && hour < 14) return 'noon';
  return hour >= 16 && hour < 19 ? 'evening' : 'chat';
}

/** Sesekali menyapa. Kalimatnya dipilih `companion.rs`, supaya tidak cepat berulang. */
export function useTalk(
  { mascotTalks }: Settings,
  habit: Nature['habit'],
  enabled: boolean,
  hovered: boolean,
) {
  const [speech, setSpeech] = useState<string | null>(null);
  const timer = useRef(0);
  const lastHover = useRef(-Infinity);

  const say = useCallback(async (line: string) => {
    clearTimeout(timer.current);
    // Jendelanya diperbesar dulu supaya balonnya muat.
    await api.mascotOpen(true);
    setSpeech(line);
    timer.current = window.setTimeout(
      () => {
        setSpeech(null);
        void api.mascotOpen(false);
      },
      2400 + line.length * 65,
    );
  }, []);
  const speak = useCallback(
    (occasion: Occasion) => {
      if (mascotTalks) void api.mascotLine(occasion).then((line) => (line ? say(line) : undefined));
    },
    [mascotTalks, say],
  );

  // Pengingat tetap disampaikan walau maskotnya diminta tidak menyapa lebih dulu.
  useEffect(() => {
    const subscription = listen<{ title: string; text: string }>('nudge', ({ payload }) => {
      const { title, text } = payload;
      if (title || mascotTalks) void say(title ? `${title}. ${text}` : text);
    });
    return () => void subscription.then((stop) => stop());
  }, [say, mascotTalks]);

  useEffect(() => () => clearTimeout(timer.current), []);

  useEffect(() => {
    if (!enabled || !mascotTalks) return;
    const [least, most] = habit.chatty;
    let next = 0;
    const wait = (time: number) => {
      next = window.setTimeout(() => {
        speak(Math.random() < 0.4 ? occasionAt(new Date().getHours()) : 'chat');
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
