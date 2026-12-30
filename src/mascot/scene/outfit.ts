import * as THREE from 'three';
import { at, named } from './parts';

const GOLD = new THREE.Color('#e0a58c');

const metal = () =>
  new THREE.MeshStandardMaterial({
    color: GOLD,
    roughness: 0.28,
    metalness: 0.55,
    emissive: '#5c352a',
    emissiveIntensity: 0.5,
  });

function tube(
  points: [number, number, number][],
  radius: number,
  material: THREE.Material,
  closed = false,
) {
  const path = new THREE.CatmullRomCurve3(
    points.map((point) => new THREE.Vector3(...point)),
    closed,
    'catmullrom',
    0.5,
  );
  return new THREE.Mesh(new THREE.TubeGeometry(path, 72, radius, 10, closed), material);
}

/** Kacamata persegi berbingkai tipis dengan jembatan ganda. */
export function glasses(gap: number, width: number, height: number, reach: number) {
  const group = new THREE.Group();
  const frame = metal();
  const glass = new THREE.MeshBasicMaterial({
    color: '#ffffff',
    transparent: true,
    opacity: 0.07,
    depthWrite: false,
  });
  const glint = new THREE.MeshBasicMaterial({
    color: '#ffffff',
    transparent: true,
    opacity: 0.32,
    depthWrite: false,
  });
  for (const side of [-1, 1]) {
    const lens = at(new THREE.Group(), side * gap, 0, 0);
    lens.rotation.y = side * 0.2;
    const [w, h] = [width / 2, height / 2];
    const outline: [number, number, number][] = [
      [-w, h * 0.72, 0],
      [-w * 0.8, h, 0],
      [w * 0.8, h, 0],
      [w, h * 0.72, 0],
      [w * 0.96, -h * 0.6, 0],
      [w * 0.72, -h, 0],
      [-w * 0.72, -h, 0],
      [-w * 0.96, -h * 0.6, 0],
    ];
    lens.add(tube(outline, 0.0088, frame, true));
    const pane = new THREE.Shape(outline.map(([x, y]) => new THREE.Vector2(x, y)));
    const shine = new THREE.Shape(
      [
        [-w * 0.72, h * 0.1],
        [-w * 0.2, h * 0.82],
        [w * 0.02, h * 0.82],
        [-w * 0.6, -h * 0.12],
      ].map(([x, y]) => new THREE.Vector2(x, y)),
    );
    const surface = new THREE.Mesh(new THREE.ShapeGeometry(pane), glass);
    const streak = at(new THREE.Mesh(new THREE.ShapeGeometry(shine), glint), 0, 0, 0.004);
    surface.renderOrder = 3;
    streak.renderOrder = 4;
    lens.add(surface, streak);
    group.add(lens);
    const edge = gap + w;
    group.add(
      tube(
        [
          [side * edge, h * 0.62, -0.03],
          [side * (edge + 0.07), h * 0.66, -0.12],
          [side * (edge + 0.08), h * 0.74, -reach],
        ],
        0.0078,
        frame,
      ),
    );
  }
  const inner = gap - width / 2;
  for (const y of [height * 0.36, height * 0.12]) {
    group.add(
      tube(
        [
          [-inner, y, 0.02],
          [0, y + 0.02, 0.045],
          [inner, y, 0.02],
        ],
        0.0078,
        frame,
      ),
    );
  }
  return group;
}

/** Kalung rantai dengan liontin hati. Hatinya menunjukkan keadaan limit. */
export function necklace(radius: number, drop: number, heart: THREE.Material) {
  const group = new THREE.Group();
  const gold = metal();
  const count = 46;
  const point = (angle: number) => {
    const front = Math.max(0, Math.cos(angle));
    return new THREE.Vector3(
      Math.sin(angle) * radius,
      -drop * front ** 3,
      Math.cos(angle) * radius * 0.92 + front ** 3 * 0.05,
    );
  };
  for (let index = 0; index < count; index++) {
    const angle = (index / count) * Math.PI * 2;
    const bead = new THREE.Mesh(new THREE.SphereGeometry(0.0145, 10, 8), gold);
    bead.position.copy(point(angle));
    group.add(bead);
  }
  const shape = new THREE.Shape();
  shape.moveTo(0, -0.07);
  shape.bezierCurveTo(-0.12, 0.01, -0.06, 0.09, 0, 0.035);
  shape.bezierCurveTo(0.06, 0.09, 0.12, 0.01, 0, -0.07);
  const solid = {
    depth: 0.025,
    bevelEnabled: true,
    bevelSize: 0.01,
    bevelThickness: 0.01,
    curveSegments: 18,
  };
  const charm = new THREE.Mesh(new THREE.ExtrudeGeometry(shape, solid), heart);
  charm.position.copy(point(0)).add(new THREE.Vector3(0, -0.075, 0.01));
  const tag = new THREE.Mesh(
    new THREE.BoxGeometry(0.05, 0.085, 0.018),
    new THREE.MeshStandardMaterial({ color: '#e99aa8', roughness: 0.4 }),
  );
  tag.position.copy(point(0.42)).add(new THREE.Vector3(0.01, -0.06, 0.01));
  tag.rotation.z = 0.12;
  group.add(charm, tag);
  return group;
}

/** Penampang mangkuk gelas dari dasar ke bibir: jari-jari dan tinggi. */
const BOWL: [number, number][] = [
  [0.012, 0],
  [0.075, 0.025],
  [0.125, 0.085],
  [0.14, 0.16],
  [0.13, 0.25],
  [0.108, 0.34],
];
const LIP = BOWL.at(-1)![1];

function bowlRadius(height: number) {
  const next = BOWL.findIndex(([, y]) => y >= height);
  if (next <= 0) return BOWL[0]![0];
  const [r0, y0] = BOWL[next - 1]!;
  const [r1, y1] = BOWL[next]!;
  return r0 + ((height - y0) / (y1 - y0)) * (r1 - r0);
}

/** Gelas kaki tinggi. Isinya adalah sisa limit: penuh berarti belum terpakai. */
export function goblet() {
  const group = new THREE.Group();
  const clear = new THREE.MeshStandardMaterial({
    color: '#f4f0ff',
    transparent: true,
    opacity: 0.26,
    roughness: 0.05,
    side: THREE.DoubleSide,
    depthWrite: false,
  });
  const solid = new THREE.MeshStandardMaterial({
    color: '#efeaf6',
    transparent: true,
    opacity: 0.72,
    roughness: 0.1,
  });
  const profile = new THREE.SplineCurve(BOWL.map(([x, y]) => new THREE.Vector2(x, y))).getPoints(
    30,
  );
  const bowl = new THREE.Mesh(new THREE.LatheGeometry(profile, 40), clear);
  bowl.renderOrder = 3;
  const lip = at(new THREE.Mesh(new THREE.TorusGeometry(0.108, 0.0055, 8, 40), solid), 0, LIP, 0);
  lip.rotation.x = Math.PI / 2;
  const stem = at(
    new THREE.Mesh(new THREE.CylinderGeometry(0.011, 0.014, 0.24, 12), solid),
    0,
    -0.12,
    0,
  );
  const foot = at(
    new THREE.Mesh(new THREE.CylinderGeometry(0.095, 0.1, 0.012, 32), solid),
    0,
    -0.24,
    0,
  );
  const wine = named(
    new THREE.Mesh(
      new THREE.BufferGeometry(),
      new THREE.MeshStandardMaterial({
        color: '#8c1730',
        roughness: 0.25,
        emissive: '#4a0716',
        emissiveIntensity: 0.6,
      }),
    ),
    'wine',
  );
  const top = named(
    new THREE.Mesh(
      new THREE.CircleGeometry(1, 36),
      new THREE.MeshStandardMaterial({
        color: '#c33a55',
        roughness: 0.2,
        emissive: '#5a0c1e',
        emissiveIntensity: 0.5,
      }),
    ),
    'surface',
  );
  top.rotation.x = -Math.PI / 2;
  group.add(wine, top, bowl, lip, stem, foot);

  let shown = -1;
  return {
    group,
    fill(left: number) {
      const level = Math.round(Math.min(1, Math.max(0, left)) * 25) / 25;
      if (level === shown) return;
      shown = level;
      const height = 0.012 + level * LIP * 0.78;
      const side = Array.from({ length: 16 }, (_, index) => {
        const y = (index / 15) * height;
        return new THREE.Vector2(bowlRadius(y) * 0.94, y + 0.006);
      });
      wine.geometry.dispose();
      wine.geometry = new THREE.LatheGeometry(side, 36);
      wine.visible = top.visible = level > 0;
      top.scale.setScalar(bowlRadius(height) * 0.94);
      top.position.y = height + 0.006;
    },
  };
}
