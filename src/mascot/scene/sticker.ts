import * as THREE from 'three';
import { hop, tilt } from './motion';
import type { Character } from './types';

const LAYERS = 14;
const DEPTH = 0.16;
const SIZE = 1.95;

/** Gambar pengguna menjadi stiker tebal: siluetnya ditumpuk, lalu sisi depannya diberi gambar. */
export async function createSticker(source: string): Promise<Character> {
  const texture = await new THREE.TextureLoader().loadAsync(source);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = 8;
  const { width, height } = texture.image as HTMLImageElement;
  const scale = SIZE / Math.max(width, height);
  const plane = new THREE.PlaneGeometry(width * scale, height * scale);
  const face = new THREE.MeshBasicMaterial({
    map: texture,
    alphaTest: 0.35,
    toneMapped: false,
    side: THREE.DoubleSide,
  });
  // Tepi putih seperti stiker cetak, supaya bentuknya terbaca di wallpaper apa pun.
  const edge = new THREE.MeshBasicMaterial({
    color: '#e9e9ec',
    alphaMap: null,
    alphaTest: 0.35,
    map: texture,
  });
  edge.onBeforeCompile = (shader) => {
    shader.fragmentShader = shader.fragmentShader.replace(
      '#include <map_fragment>',
      '#include <map_fragment>\n diffuseColor.rgb = vec3(0.86, 0.86, 0.88);',
    );
  };

  const group = new THREE.Group();
  const figure = at0(new THREE.Group(), (height * scale) / 2 + 0.05);
  for (let layer = 0; layer < LAYERS; layer++) {
    const outer = layer === 0 || layer === LAYERS - 1;
    const sheet = new THREE.Mesh(plane, outer ? face : edge);
    sheet.position.z = (layer / (LAYERS - 1) - 0.5) * DEPTH;
    figure.add(sheet);
  }
  group.add(figure);

  return {
    group,
    fit: 1,
    update(frame) {
      const { time, look, emotion, poke } = frame;
      const pace = emotion === 'panic' ? 9 : emotion === 'sleep' ? 0.8 : 1.6;
      figure.rotation.set(
        look.y * 0.22,
        look.x * 0.6 + poke * Math.PI * 2,
        Math.sin(time * pace) * 0.04 + tilt(emotion, time),
      );
      hop(group, frame);
    },
  };
}

function at0(object: THREE.Group, y: number) {
  object.position.y = y;
  return object;
}
