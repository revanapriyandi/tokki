import * as THREE from 'three';

const SHELLS = 18;

type Fluff = {
  color: string;
  tip: string;
  length?: number;
  density?: number;
  /** Corak: seberapa kuat warnanya di setiap titik, 0 sampai 1. */
  patch?: { color: string; amount: (x: number, y: number, z: number) => number };
};

/**
 * Bulu halus: permukaan yang sama digambar berlapis-lapis makin ke luar, dan tiap lapis hanya menyisakan
 * ujung helai yang makin tipis.
 */
export function fluffy(
  geometry: THREE.BufferGeometry,
  { color, tip, length = 0.075, density = 46, patch }: Fluff,
) {
  if (patch) tint(geometry, patch);
  const group = new THREE.Group();
  const root = new THREE.Color(color);
  const end = new THREE.Color(tip);
  for (let shell = 0; shell < SHELLS; shell++) {
    const height = shell / (SHELLS - 1);
    const material = new THREE.MeshStandardMaterial({
      color: root
        .clone()
        .lerp(end, height ** 1.5)
        .multiplyScalar(0.72 + height * 0.34),
      roughness: 1,
      vertexColors: Boolean(patch),
    });
    material.onBeforeCompile = (shader) => {
      Object.assign(shader.uniforms, {
        uHeight: { value: height },
        uLength: { value: length },
        uDensity: { value: density },
      });
      shader.vertexShader = shader.vertexShader
        .replace(
          '#include <common>',
          '#include <common>\nuniform float uHeight;\nuniform float uLength;\nvarying vec3 vRoot;',
        )
        .replace(
          '#include <begin_vertex>',
          `#include <begin_vertex>
          vRoot = position;
          transformed += normal * uLength * uHeight;
          transformed.y -= uLength * uHeight * uHeight * 0.45;`,
        );
      shader.fragmentShader = shader.fragmentShader
        .replace(
          '#include <common>',
          `#include <common>
          uniform float uHeight;
          uniform float uDensity;
          varying vec3 vRoot;
          vec3 strand(vec3 cell) {
            cell = fract(cell * vec3(0.1031, 0.1030, 0.0973));
            cell += dot(cell, cell.yxz + 33.33);
            return fract((cell.xxy + cell.yxx) * cell.zyx);
          }`,
        )
        .replace(
          '#include <map_fragment>',
          `#include <map_fragment>
          if (uHeight > 0.0) {
            vec3 grid = vRoot * uDensity;
            float nearest = 9.0;
            float tall = 0.0;
            for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) for (int z = -1; z <= 1; z++) {
              vec3 cell = floor(grid) + vec3(x, y, z);
              vec3 random = strand(cell);
              float distance = length(grid - cell - random);
              if (distance < nearest) { nearest = distance; tall = 0.55 + 0.45 * random.x; }
            }
            if (uHeight > tall || nearest > 0.62 * (1.0 - uHeight / tall)) discard;
          }`,
        );
    };
    material.customProgramCacheKey = () => `fluff${Boolean(patch)}`;
    group.add(new THREE.Mesh(geometry, material));
  }
  return group;
}

function tint(geometry: THREE.BufferGeometry, { color, amount }: NonNullable<Fluff['patch']>) {
  const points = geometry.attributes.position!;
  const patch = new THREE.Color(color);
  const mixed = new THREE.Color();
  const colors = new Float32Array(points.count * 3);
  for (let index = 0; index < points.count; index++) {
    const strength = amount(points.getX(index), points.getY(index), points.getZ(index));
    mixed
      .set('#ffffff')
      .lerp(patch, strength)
      .toArray(colors, index * 3);
  }
  geometry.setAttribute('color', new THREE.BufferAttribute(colors, 3));
}

export function roundGeometry(radius: number, scale: [number, number, number] = [1, 1, 1]) {
  const geometry = new THREE.SphereGeometry(radius, 72, 52);
  geometry.scale(...scale);
  // Penskalaan membuat arah permukaan miring, jadi dihitung ulang agar bulu tumbuh tegak lurus.
  geometry.computeVertexNormals();
  return geometry;
}
