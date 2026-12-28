import { useEffect } from 'react';

const VISIBLE_MS = 900;

/** Menandai elemen yang sedang digulir, agar scrollbar hanya terlihat saat dipakai. */
export function useScrollMark() {
  useEffect(() => {
    const timers = new Map<Element, number>();
    const onScroll = ({ target }: Event) => {
      if (!(target instanceof Element)) return;
      target.setAttribute('data-scrolling', '');
      clearTimeout(timers.get(target));
      timers.set(
        target,
        window.setTimeout(() => {
          target.removeAttribute('data-scrolling');
          timers.delete(target);
        }, VISIBLE_MS),
      );
    };
    // Peristiwa scroll tidak merambat naik, jadi ditangkap di fase awal.
    document.addEventListener('scroll', onScroll, { capture: true, passive: true });
    return () => {
      document.removeEventListener('scroll', onScroll, { capture: true });
      timers.forEach((timer) => clearTimeout(timer));
    };
  }, []);
}
