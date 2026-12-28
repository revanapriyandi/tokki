const SIZE = 512;
/** Selisih warna terbesar yang masih dianggap latar. */
const TOLERANCE = 30;

/** Mengecilkan gambar, membuang latar polos bila diminta, lalu memotong ruang kosongnya. */
export async function cutout(file: Blob, removeBackground: boolean): Promise<string> {
  const bitmap = await createImageBitmap(file);
  const scale = Math.min(1, SIZE / Math.max(bitmap.width, bitmap.height));
  const width = Math.max(1, Math.round(bitmap.width * scale));
  const height = Math.max(1, Math.round(bitmap.height * scale));
  const [canvas, context] = surface(width, height);
  context.drawImage(bitmap, 0, 0, width, height);
  bitmap.close();
  const image = context.getImageData(0, 0, width, height);
  if (removeBackground) clearBackground(image.data, width, height);
  context.putImageData(image, 0, 0);

  const box = bounds(image.data, width, height);
  if (!box) throw new Error('imageEmpty');
  const [result, target] = surface(box.width, box.height);
  target.drawImage(canvas, -box.x, -box.y);
  return result.toDataURL('image/png').split(',')[1]!;
}

function surface(width: number, height: number) {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  return [canvas, canvas.getContext('2d', { willReadFrequently: true })!] as const;
}

/**
 * Menyebar dari sudut gambar, jadi warna yang sama di dalam gambar tidak ikut hilang. Setiap piksel dibandingkan
 * dengan warna sudutnya, bukan tetangganya, supaya tidak merembet lewat gradasi yang halus.
 */
export function clearBackground(data: Uint8ClampedArray, width: number, height: number) {
  const seen = new Uint8Array(width * height);
  const last = width * height - 1;
  for (const corner of [0, width - 1, last - width + 1, last]) {
    const [red, green, blue] = data.slice(corner * 4, corner * 4 + 3) as unknown as [
      number,
      number,
      number,
    ];
    const queue: number[] = [];
    const visit = (index: number) => {
      if (seen[index]) return;
      const at = index * 4;
      const distance =
        Math.abs(data[at]! - red) +
        Math.abs(data[at + 1]! - green) +
        Math.abs(data[at + 2]! - blue);
      if (data[at + 3]! >= 16 && distance > TOLERANCE) return;
      seen[index] = 1;
      queue.push(index);
    };
    visit(corner);
    for (let head = 0; head < queue.length; head++) {
      const index = queue[head]!;
      const x = index % width;
      if (x > 0) visit(index - 1);
      if (x < width - 1) visit(index + 1);
      if (index >= width) visit(index - width);
      if (index < width * (height - 1)) visit(index + width);
    }
  }
  for (let index = 0; index <= last; index++) if (seen[index]) data[index * 4 + 3] = 0;
}

function bounds(data: Uint8ClampedArray, width: number, height: number) {
  let [left, top, right, bottom] = [width, height, -1, -1];
  for (let index = 0; index < width * height; index++) {
    if (data[index * 4 + 3]! < 32) continue;
    const x = index % width;
    const y = Math.floor(index / width);
    left = Math.min(left, x);
    right = Math.max(right, x);
    top = Math.min(top, y);
    bottom = Math.max(bottom, y);
  }
  return right < 0 ? null : { x: left, y: top, width: right - left + 1, height: bottom - top + 1 };
}
