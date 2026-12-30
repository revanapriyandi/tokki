import * as THREE from 'three';
import { at, named, plain } from './parts';

const SCARF = '#d8323c';

/** Headphone dengan cincin lampu. `glow` diwarnai menurut keadaan limit. */
export function headphones(width: number, height: number, glow: THREE.Material) {
  const group = new THREE.Group();
  const shell = new THREE.MeshStandardMaterial({
    color: '#2b2d38',
    roughness: 0.35,
    metalness: 0.45,
  });
  const cushion = plain('#0f1016');
  const arc = new THREE.EllipseCurve(0, 0, width, height, Math.PI * 0.04, Math.PI * 0.96);
  const path = new THREE.CatmullRomCurve3(
    arc.getPoints(40).map(({ x, y }) => new THREE.Vector3(x, y, 0)),
  );
  group.add(new THREE.Mesh(new THREE.TubeGeometry(path, 60, 0.05, 12), shell));
  for (const side of [-1, 1]) {
    const cup = at(new THREE.Group(), side * (width + 0.02), -0.02, 0);
    // Sedikit menghadap ke depan supaya cincin lampunya terlihat.
    cup.rotation.set(0, -side * 0.62, Math.PI / 2, 'YXZ');
    const disc = (radius: number, depth: number, material: THREE.Material, out: number) =>
      at(
        new THREE.Mesh(new THREE.CylinderGeometry(radius, radius, depth, 40), material),
        0,
        -side * out,
        0,
      );
    cup.add(disc(0.25, 0.11, cushion, -0.05), disc(0.235, 0.1, shell, 0.045));
    const ring = at(
      new THREE.Mesh(new THREE.TorusGeometry(0.165, 0.024, 12, 48), glow),
      0,
      -side * 0.1,
      0,
    );
    ring.rotation.x = Math.PI / 2;
    cup.add(ring);
    group.add(cup);
  }
  return group;
}

/** Syal dengan dua ujung yang berkibar. Kembalikan fungsi geraknya bersama bendanya. */
export function scarf() {
  const group = new THREE.Group();
  const cloth = new THREE.MeshStandardMaterial({
    color: SCARF,
    roughness: 0.85,
    side: THREE.DoubleSide,
  });
  const wrap = new THREE.Mesh(new THREE.TorusGeometry(0.34, 0.095, 16, 48), cloth);
  wrap.rotation.x = Math.PI / 2;
  wrap.scale.z = 1.15;
  group.add(wrap);
  const ends = [0, 1].map((index) => {
    const geometry = new THREE.PlaneGeometry(0.2, 0.62, 3, 14);
    geometry.translate(0, -0.31, 0);
    const end = named(
      at(new THREE.Mesh(geometry, cloth), -0.3, 0, -0.16 - index * 0.06),
      `scarf${index}`,
    );
    group.add(end);
    return { end, rest: Float32Array.from(geometry.attributes.position!.array), index };
  });
  return {
    group,
    update(time: number, wind: number) {
      for (const { end, rest, index } of ends) {
        end.rotation.z = -1.05 - index * 0.32 - wind * 0.25;
        const points = end.geometry.attributes.position!;
        for (let point = 0; point < points.count; point++) {
          const along = -rest[point * 3 + 1]! / 0.62;
          const wave = Math.sin(time * (3 + wind * 4) - along * 5 + index) * along * 0.09;
          points.setXYZ(
            point,
            rest[point * 3]! + wave,
            rest[point * 3 + 1]!,
            rest[point * 3 + 2]! + wave,
          );
        }
        points.needsUpdate = true;
        end.geometry.computeVertexNormals();
      }
    },
  };
}
