import { useEffect } from 'react';
import { api } from '@/lib/api';
import type { Stage } from './scene/stage';

const PAUSE = { min: 14_000, max: 45_000 };
const DISTANCE = { min: 90, max: 340 };

const between = ({ min, max }: { min: number; max: number }) => min + Math.random() * (max - min);

/** Sesekali berjalan ke kiri atau kanan. Berbalik arah bila sudah di tepi layar. */
export function useWander(stage: Stage | null, enabled: boolean) {
  useEffect(() => {
    if (!stage || !enabled) return;
    let timer = 0;
    let stopped = false;
    let direction = Math.random() < 0.5 ? -1 : 1;
    const go = async () => {
      stage.state.walk = direction;
      const walked = await api.mascotWalk(direction * between(DISTANCE)).catch(() => false);
      stage.state.walk = 0;
      if (!walked || Math.random() < 0.5) direction = -direction;
      if (!stopped) timer = window.setTimeout(() => void go(), between(PAUSE));
    };
    timer = window.setTimeout(() => void go(), between(PAUSE) / 3);
    return () => {
      stopped = true;
      clearTimeout(timer);
      stage.state.walk = 0;
      void api.mascotStop();
    };
  }, [stage, enabled]);
}
