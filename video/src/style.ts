import { continueRender, delayRender, Easing, interpolate, spring, staticFile } from 'remotion';

export const FPS = 30;
export const INK = '#f2f2f2';
export const MUTED = '#a6a6a6';
export const GROUND = '#111111';
export const ORANGE = '#e76624';

const waiting = delayRender('huruf');
const font = new FontFace('Hanken Grotesk', `url(${staticFile('font.woff2')})`, {
  weight: '100 900',
});
void font.load().then(() => {
  document.fonts.add(font);
  continueRender(waiting);
});

/** Kemajuan 0 sampai 1 dengan sedikit pantulan. */
export const pop = (frame: number, at: number, damping = 13) =>
  spring({ frame: frame - at, fps: FPS, config: { damping, mass: 0.7, stiffness: 130 } });

/** Kemajuan 0 sampai 1 tanpa pantulan. */
export const glide = (frame: number, from: number, to: number) =>
  interpolate(frame, [from, to], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
    easing: Easing.bezier(0.22, 1, 0.36, 1),
  });

export const mix = (from: number, to: number, share: number) => from + (to - from) * share;
