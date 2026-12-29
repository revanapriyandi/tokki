import type { ReactNode } from 'react';
import calm from '@/assets/cat-calm.webp';
import curious from '@/assets/cat-curious.webp';
import sleep from '@/assets/cat-sleep.webp';

/** Render diam dari maskot 3D, jadi tidak perlu memuat Three.js di sini. */
const CATS = { calm, curious, sleep };

type Props = {
  cat: keyof typeof CATS;
  title: string;
  hint?: string;
  /** Langkah yang mengisi keadaan kosong ini. */
  children?: ReactNode;
  small?: boolean;
};

export function EmptyState({ cat, title, hint, children, small }: Props) {
  return (
    <div
      className={`grid justify-items-center text-center transition duration-300 starting:translate-y-2 starting:opacity-0 ${small ? 'gap-2 py-6' : 'gap-3 py-14'}`}
    >
      <span className="relative grid place-items-center">
        <span aria-hidden className="absolute inset-x-2 bottom-1 h-3/5 rounded-full bg-sunken" />
        <img
          src={CATS[cat]}
          alt=""
          width={small ? 96 : 176}
          height={small ? 96 : 176}
          className="relative"
        />
      </span>
      <p className={small ? 'font-medium' : 'text-lg font-semibold'}>{title}</p>
      {hint && <p className="max-w-[52ch] text-pretty text-muted">{hint}</p>}
      {children && <div className="mt-1 flex flex-wrap justify-center gap-2">{children}</div>}
    </div>
  );
}
