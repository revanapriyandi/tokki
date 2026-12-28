import * as THREE from 'three';
import { mergeVertices } from 'three/addons/utils/BufferGeometryUtils.js';

const OUTLINE = 0.014;

let steps: THREE.DataTexture | null = null;

/** Tiga tingkat terang tanpa gradasi, seperti pewarnaan anime. */
function ramp() {
  if (steps) return steps;
  steps = new THREE.DataTexture(new Uint8Array([92, 168, 255]), 3, 1, THREE.RedFormat);
  steps.minFilter = steps.magFilter = THREE.NearestFilter;
  steps.needsUpdate = true;
  return steps;
}

export const toon = (color: string) => new THREE.MeshToonMaterial({ color, gradientMap: ramp() });

/** Permukaan anime lengkap dengan garis tepi: salinan yang digembungkan dan dibalik. */
export function drawn(
  geometry: THREE.BufferGeometry,
  color: string,
  line: string,
  outline = OUTLINE,
) {
  const group = new THREE.Group();
  group.add(new THREE.Mesh(geometry, toon(color)));
  const edge = new THREE.MeshBasicMaterial({ color: line, side: THREE.BackSide });
  edge.onBeforeCompile = (shader) => {
    shader.uniforms.uOutline = { value: outline };
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', '#include <common>\nuniform float uOutline;')
      .replace(
        '#include <begin_vertex>',
        'vec3 transformed = position + normalize(normal) * uOutline;',
      );
  };
  edge.customProgramCacheKey = () => 'outline';
  group.add(new THREE.Mesh(geometry, edge));
  return group;
}

/** Jumbai bulu runcing, pipih seperti sapuan kuas. */
export function tuft(length: number, width: number) {
  const geometry = new THREE.ConeGeometry(width, length, 14, 6);
  geometry.translate(0, length / 2, 0);
  const points = geometry.attributes.position!;
  for (let index = 0; index < points.count; index++) {
    const along = points.getY(index) / length;
    points.setX(index, points.getX(index) + along * along * length * 0.28);
  }
  geometry.scale(1, 1, 0.5);
  geometry.computeVertexNormals();
  return geometry;
}

/** Menyatukan sudut yang terpisah, supaya garis tepinya tidak pecah di lekukan. */
export function smoothed(geometry: THREE.BufferGeometry) {
  geometry.deleteAttribute('uv');
  geometry.deleteAttribute('normal');
  const merged = mergeVertices(geometry, 1e-3);
  merged.computeVertexNormals();
  return merged;
}
