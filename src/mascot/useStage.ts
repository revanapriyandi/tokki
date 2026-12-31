import { useReducedMotion } from 'motion/react';
import { useEffect, useRef, useState } from 'react';
import { api } from '@/lib/api';
import type { Settings } from '@/lib/types';
import type { Stage } from './scene/stage';

type Options = Pick<Settings, 'mascotKind' | 'mascotCoat'> & {
  /** Berubah setiap kali gambar pengguna diganti. */
  imageVersion?: number;
  /** Aksesori yang dipakai, dan apakah gerakan berputarnya sudah terbuka. */
  worn?: string;
  twirls?: boolean;
  onReady?: () => void;
};

/** Menyiapkan panggung 3D di sebuah kanvas. Three.js dimuat hanya saat maskot benar-benar ditampilkan. */
export function useStage({
  mascotKind,
  mascotCoat,
  imageVersion = 0,
  worn = '',
  twirls = false,
  onReady,
}: Options) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [stage, setStage] = useState<Stage | null>(null);
  const still = useReducedMotion() ?? false;
  const ready = useRef(onReady);

  useEffect(() => {
    ready.current = onReady;
  }, [onReady]);

  useEffect(() => {
    const element = canvas.current;
    if (!element) return;
    let created: Stage | null = null;
    let cancelled = false;
    const observer = new ResizeObserver(([entry]) => {
      if (entry) created?.resize(entry.contentRect.width, entry.contentRect.height);
    });
    void import('./scene/stage').then(({ Stage }) => {
      if (cancelled) return;
      created = new Stage(element);
      observer.observe(element);
      setStage(created);
    });
    return () => {
      cancelled = true;
      observer.disconnect();
      created?.dispose();
    };
  }, []);

  useEffect(() => {
    if (!stage) return;
    let cancelled = false;
    const image = mascotKind === 'image' ? api.mascotImage() : Promise.resolve(null);
    void image
      .then((source) =>
        cancelled ? undefined : stage.dress({ kind: mascotKind, coat: mascotCoat, image: source }),
      )
      .then(() => !cancelled && ready.current?.());
    return () => {
      cancelled = true;
    };
  }, [stage, mascotKind, mascotCoat, imageVersion]);

  useEffect(() => {
    stage?.wear(worn, twirls);
  }, [stage, worn, twirls]);

  useEffect(() => stage?.start(!still), [stage, still]);

  return { canvas, stage, still };
}
