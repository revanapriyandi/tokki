import * as THREE from 'three';
import { BOSS_EXPRESSIONS, COOL_EXPRESSIONS, EXPRESSIONS, MEME_EXPRESSIONS } from './expressions';
import { FACE_PIXELS, paintFace, type FaceStyle } from './paint';
import type { Emotion } from './types';

type Shape = {
  /** Jari-jari kepala menurut sumbu, sudah termasuk tebal bulunya. */
  radii: [number, number, number];
  /** Lebar bidang wajah dalam satuan adegan. */
  size: number;
  /** Naik-turunnya bidang wajah di kepala. */
  offset: number;
};

const BY_EYE = {
  round: EXPRESSIONS,
  sharp: COOL_EXPRESSIONS,
  lounge: BOSS_EXPRESSIONS,
  button: MEME_EXPRESSIONS,
};

/** Wajah dilukis pada lapisan tipis yang mengikuti lengkung kepala. */
export function createFace({ radii, size, offset }: Shape, style: FaceStyle) {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = FACE_PIXELS;
  const pen = canvas.getContext('2d')!;
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = 8;

  const geometry = new THREE.PlaneGeometry(size, size, 40, 40);
  const points = geometry.attributes.position!;
  for (let index = 0; index < points.count; index++) {
    const x = points.getX(index);
    const y = points.getY(index) + offset;
    const inside = Math.max(0.02, 1 - (x / radii[0]) ** 2 - (y / radii[1]) ** 2);
    points.setXYZ(index, x, y, Math.sqrt(inside) * radii[2]);
  }
  const material = new THREE.MeshBasicMaterial({
    map: texture,
    transparent: true,
    depthWrite: false,
    toneMapped: false,
  });
  const mesh = new THREE.Mesh(geometry, material);
  mesh.renderOrder = 2;
  mesh.name = 'face';

  let painted = '';
  return {
    mesh,
    update(
      emotion: Emotion,
      iris: string,
      look: { x: number; y: number },
      open: number,
      time: number,
    ) {
      const expression = BY_EYE[style.eye][emotion];
      // Tekstur hanya dikirim ulang saat ada yang benar-benar berubah.
      const gaze = { x: Math.round(look.x * 14) / 14, y: Math.round(look.y * 14) / 14 };
      const lids = Math.round(open * 6) / 6;
      const key = [
        emotion,
        iris,
        gaze.x,
        gaze.y,
        lids,
        expression.tear && Math.round(time * 20),
      ].join();
      if (key === painted) return;
      painted = key;
      paintFace(pen, style, expression, iris, gaze, lids, time);
      texture.needsUpdate = true;
    },
  };
}
