import * as THREE from 'three';
import type { Emotion } from './types';

const SIGNS: Partial<Record<Emotion, { text: string; color: string; every: number }>> = {
  love: { text: '♥', color: '#ff5f7e', every: 0.35 },
  happy: { text: '♪', color: '#ffb02e', every: 0.55 },
  sleep: { text: 'z', color: '#9db8ff', every: 1.5 },
  surprised: { text: '!', color: '#ffb02e', every: 0.5 },
  panic: { text: '!', color: '#ff5a5a', every: 0.7 },
  angry: { text: '╬', color: '#ff4a3d', every: 0.8 },
  sad: { text: '…', color: '#7ea6d8', every: 1.6 },
  dizzy: { text: '★', color: '#ffc933', every: 0.3 },
  bored: { text: '…', color: '#a3a8b4', every: 2.2 },
  curious: { text: '?', color: '#7cc4ff', every: 2.4 },
};
const LIFE = 1.7;
const POOL = 6;

/** Tanda kecil yang melayang dari kepala. Terbaca juga oleh pengguna yang tidak membedakan warna mata. */
export function createParticles() {
  const group = new THREE.Group();
  const textures = new Map<string, THREE.Texture>();
  const sprites = Array.from({ length: POOL }, () => {
    const sprite = new THREE.Sprite(
      new THREE.SpriteMaterial({ transparent: true, depthTest: false }),
    );
    sprite.visible = false;
    group.add(sprite);
    return { sprite, born: -Infinity, drift: 0 };
  });
  let next = 0;
  let last = -Infinity;

  return {
    group,
    update(emotion: Emotion, time: number) {
      const sign = SIGNS[emotion];
      if (sign && time - last >= sign.every) {
        last = time;
        const particle = sprites[next++ % POOL]!;
        const key = sign.text + sign.color;
        if (!textures.has(key)) textures.set(key, draw(sign.text, sign.color));
        particle.sprite.material.map = textures.get(key)!;
        particle.sprite.material.needsUpdate = true;
        particle.born = time;
        particle.drift = (next % 3) - 1;
      }
      for (const { sprite, born, drift } of sprites) {
        const age = (time - born) / LIFE;
        sprite.visible = age >= 0 && age < 1;
        if (!sprite.visible) continue;
        sprite.position.set(0.52 + drift * 0.1 + Math.sin(age * 5) * 0.04, 1.62 + age * 0.4, 0.7);
        sprite.scale.setScalar(0.3 + age * 0.12);
        sprite.material.opacity = Math.min(1, (1 - age) * 2.2);
      }
    },
  };
}

function draw(text: string, color: string) {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 96;
  const context = canvas.getContext('2d')!;
  context.font = '800 76px "Segoe UI", system-ui, sans-serif';
  context.textAlign = 'center';
  context.textBaseline = 'middle';
  context.lineWidth = 12;
  context.lineJoin = 'round';
  // Garis tepi putih menjaga tanda tetap terbaca di atas aplikasi apa pun.
  context.strokeStyle = '#ffffff';
  context.strokeText(text, 48, 50);
  context.fillStyle = color;
  context.fillText(text, 48, 50);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}
