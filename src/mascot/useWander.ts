import { useEffect } from 'react';
import { api } from '@/lib/api';
import type { Nature } from './natures';
import { RISE_SECONDS, type Stage } from './scene/stage';

/** Lama berdiri setelah sampai. */
const STANDING_MS = 5000;
/** Laju maskot tanpa kaki, dalam piksel logis per detik. */
const HOPPING = 62;
/** Satu satuan adegan dalam bagian dari tinggi gambarnya. Sepadan dengan `UNIT` di `model.rs`. */
const UNIT = 0.352;

const sleep = (time: number) => new Promise((resolve) => setTimeout(resolve, time));
const between = ([least, most]: [number, number]) => least + Math.random() * (most - least);

/** Sesekali berjalan ke kiri atau kanan. Berbalik arah bila sudah di tepi layar. */
export function useWander(stage: Stage | null, enabled: boolean, habit: Nature['habit']) {
  useEffect(() => {
    if (!stage || !enabled) return;
    let timer = 0;
    let sitting = 0;
    let stopped = false;
    let direction = Math.random() < 0.5 ? -1 : 1;
    const go = async () => {
      // Yang berkaki berdiri dulu sebelum melangkah, lalu tetap berdiri sebentar setelah sampai.
      if (stage.speed) {
        clearTimeout(sitting);
        stage.state.upright = true;
        await sleep(RISE_SECONDS * 1000);
        if (stopped) return;
      }
      stage.state.walk = direction;
      const pixels = stage.speed && stage.speed * UNIT * innerHeight;
      const walked = await api
        .mascotWalk(direction * between(habit.distance), pixels ?? HOPPING)
        .catch(() => false);
      stage.state.walk = 0;
      sitting = window.setTimeout(() => {
        stage.state.upright = false;
      }, STANDING_MS);
      if (!walked || Math.random() < 0.5) direction = -direction;
      if (!stopped) timer = window.setTimeout(() => void go(), between(habit.pause) * 1000);
    };
    timer = window.setTimeout(() => void go(), (between(habit.pause) * 1000) / 3);
    return () => {
      stopped = true;
      clearTimeout(timer);
      clearTimeout(sitting);
      stage.state.walk = 0;
      stage.state.upright = false;
      void api.mascotStop();
    };
  }, [stage, enabled, habit]);
}
