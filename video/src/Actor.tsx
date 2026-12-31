import type { CSSProperties } from 'react';
import { Img, staticFile, useCurrentFrame } from 'remotion';

type Props = { name: string; at?: number; last?: number; style?: CSSProperties };

const file = (name: string, index: number) =>
  staticFile(`mascot/${name}/${String(index).padStart(3, '0')}.png`);

/** Rekaman satu maskot, diam di gambar terakhirnya setelah habis. */
export function Actor({ name, at = 0, last = 95, style }: Props) {
  const index = Math.min(last, Math.max(0, useCurrentFrame() - at));
  return <Img src={file(name, index)} style={style} />;
}
