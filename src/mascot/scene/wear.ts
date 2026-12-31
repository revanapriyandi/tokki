import * as THREE from 'three';
import { at, ball, named } from './parts';

const GOLD = '#f2b632';
const ORANGE = '#e76624';

const solid = (color: string, metalness = 0) =>
  new THREE.MeshStandardMaterial({
    color,
    roughness: metalness ? 0.3 : 0.6,
    metalness,
    side: THREE.DoubleSide,
  });

function ribbon() {
  const group = new THREE.Group();
  const cloth = solid('#ef4a6b');
  for (const side of [-1, 1]) {
    const loop = at(ball(cloth, 0.13, [1.15, 0.8, 0.42]), side * 0.14, 0, 0);
    loop.rotation.z = side * 0.32;
    group.add(loop);
  }
  group.add(at(ball(solid('#d13556'), 0.062), 0, 0, 0.03));
  return group;
}

function party() {
  const group = new THREE.Group();
  group.add(
    at(new THREE.Mesh(new THREE.ConeGeometry(0.17, 0.4, 36, 1, true), solid('#5b8def')), 0, 0.2, 0),
  );
  for (const [high, wide] of [
    [0.09, 0.137],
    [0.22, 0.082],
  ] as const) {
    const stripe = new THREE.Mesh(new THREE.TorusGeometry(wide, 0.016, 10, 40), solid(GOLD));
    stripe.rotation.x = Math.PI / 2;
    group.add(at(stripe, 0, high, 0));
  }
  group.add(at(ball(solid(ORANGE), 0.058), 0, 0.41, 0));
  return group;
}

function scholar() {
  const group = new THREE.Group();
  const cloth = solid('#24262f');
  const board = new THREE.Mesh(new THREE.BoxGeometry(0.56, 0.035, 0.56), cloth);
  board.rotation.y = Math.PI / 4;
  const cap = new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.22, 0.14, 36), cloth);
  const cord = new THREE.Mesh(new THREE.CylinderGeometry(0.009, 0.009, 0.2, 8), solid(GOLD));
  group.add(at(cap, 0, 0.05, 0), at(board, 0, 0.13, 0), at(ball(solid(GOLD), 0.024), 0, 0.155, 0));
  group.add(at(cord, 0.3, 0.05, 0.12), at(ball(solid(GOLD), 0.032, [1, 1.5, 1]), 0.3, -0.07, 0.12));
  return group;
}

function crown() {
  const group = new THREE.Group();
  const gold = solid(GOLD, 0.55);
  group.add(
    at(new THREE.Mesh(new THREE.CylinderGeometry(0.23, 0.21, 0.13, 40, 1, true), gold), 0, 0.06, 0),
  );
  const points = 6;
  for (let index = 0; index < points; index++) {
    const angle = (index / points) * 2 * Math.PI;
    const [x, z] = [Math.sin(angle) * 0.22, Math.cos(angle) * 0.22];
    group.add(at(new THREE.Mesh(new THREE.ConeGeometry(0.062, 0.15, 14), gold), x, 0.18, z));
    const color = index % 2 ? '#3fbf8f' : '#ef4a6b';
    group.add(at(ball(solid(color), 0.03), x, 0.27, z));
  }
  return group;
}

/** Topi tidur yang ujungnya terkulai. */
function nightcap() {
  const group = new THREE.Group();
  const cloth = solid('#6f7fd6');
  const path = new THREE.CatmullRomCurve3(
    [
      [0, 0, 0],
      [0.02, 0.16, 0],
      [0.14, 0.27, 0.02],
      [0.3, 0.2, 0.06],
      [0.36, 0.04, 0.09],
    ].map(([x, y, z]) => new THREE.Vector3(x, y, z)),
  );
  const rings = 14;
  for (let index = 0; index < rings; index++) {
    const along = index / (rings - 1);
    const point = path.getPoint(along);
    const puff = ball(cloth, 0.25 * (1 - along) + 0.045, [1, 0.8, 1]);
    group.add(at(puff, point.x, point.y, point.z));
  }
  const brim = new THREE.Mesh(new THREE.TorusGeometry(0.25, 0.055, 14, 40), solid('#f4f1ec'));
  brim.rotation.x = Math.PI / 2;
  group.add(brim, at(ball(solid('#f4f1ec'), 0.075), 0.37, -0.02, 0.1));
  return group;
}

/** Caping petani untuk hari yang terik. */
function farmer() {
  const group = new THREE.Group();
  const straw = solid('#d9b36a');
  group.add(at(new THREE.Mesh(new THREE.ConeGeometry(0.62, 0.34, 44, 1, true), straw), 0, 0.12, 0));
  for (const [high, wide] of [
    [-0.04, 0.6],
    [0.08, 0.385],
    [0.19, 0.185],
  ] as const) {
    const ring = new THREE.Mesh(new THREE.TorusGeometry(wide, 0.012, 8, 48), solid('#b98d44'));
    ring.rotation.x = Math.PI / 2;
    group.add(at(ring, 0, high, 0));
  }
  return group;
}

function umbrella() {
  const group = new THREE.Group();
  const [red, white] = [solid('#e0473f'), solid('#f7efe6')];
  const parts = 8;
  for (let index = 0; index < parts; index++) {
    const slice = new THREE.SphereGeometry(
      0.82,
      8,
      12,
      (index / parts) * 2 * Math.PI,
      (2 * Math.PI) / parts,
      0,
      Math.PI * 0.36,
    );
    group.add(new THREE.Mesh(slice, index % 2 ? white : red));
  }
  group.children.forEach((slice) => slice.scale.set(1, 0.72, 1));
  const pole = new THREE.Mesh(new THREE.CylinderGeometry(0.018, 0.018, 1.5, 12), solid('#5a4636'));
  group.add(at(pole, 0, -0.14, 0), at(ball(solid('#5a4636'), 0.034), 0, 0.62, 0));
  return group;
}

/** Semua aksesori sudah terpasang di kepala, tetapi berukuran nol sampai dipakai. `top` adalah ubun-ubunnya. */
export function createWear(top: number) {
  const place = (name: string, group: THREE.Group, x: number, y: number, z: number, tilt = 0) => {
    group.rotation.z = tilt;
    group.scale.setScalar(0);
    return named(at(group, x, y, z), `wear-${name}`);
  };
  return [
    place('ribbon', ribbon(), 0.27, top - 0.07, 0.2, -0.35),
    place('party', party(), 0, top - 0.02, 0.02, -0.12),
    place('scholar', scholar(), 0, top - 0.02, 0.02),
    place('crown', crown(), 0, top - 0.03, 0.02),
    place('nightcap', nightcap(), 0.02, top - 0.05, 0.02, -0.08),
    place('farmer', farmer(), 0, top + 0.03, 0.02),
    place('umbrella', umbrella(), 0.1, top - 0.14, -0.1, -0.1),
  ];
}

/** `names` boleh lebih dari satu, dipisah spasi. */
export function putOn(group: THREE.Group, names: string) {
  const worn = names.split(' ');
  group.traverse((object) => {
    if (object.name.startsWith('wear-'))
      object.scale.setScalar(Number(worn.includes(object.name.slice('wear-'.length))));
  });
}
