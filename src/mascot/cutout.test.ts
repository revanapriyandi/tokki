import { expect, it } from 'vitest';
import { clearBackground } from './cutout';

it('membuang latar dari tepi, tetapi menyisakan warna yang sama di dalam', () => {
  // Kotak 5x5 putih dengan cincin hitam dan titik putih di tengahnya.
  const ring = new Set([6, 7, 8, 11, 13, 16, 17, 18]);
  const data = new Uint8ClampedArray(25 * 4).fill(255);
  for (const index of ring) data.set([0, 0, 0, 255], index * 4);
  clearBackground(data, 5, 5);
  const alpha = (index: number) => data[index * 4 + 3];
  expect([alpha(0), alpha(24), alpha(6), alpha(12)]).toEqual([0, 0, 255, 255]);
});

it('tidak merembet lewat gradasi halus', () => {
  // Sebaris piksel yang menggelap sedikit demi sedikit dari latar putih.
  const shades = [255, 249, 243, 237, 231, 225, 219];
  const data = new Uint8ClampedArray(shades.flatMap((shade) => [shade, shade, shade, 255]));
  data.set([0, 0, 0, 255], 6 * 4);
  clearBackground(data, 7, 1);
  expect(data[1 * 4 + 3]).toBe(0);
  expect(data[4 * 4 + 3]).toBe(255);
});
