import * as THREE from 'three';

export const plain = (color: string) => new THREE.MeshStandardMaterial({ color, roughness: 0.7 });

export function ball(
  material: THREE.Material,
  radius: number,
  scale: [number, number, number] = [1, 1, 1],
) {
  const mesh = new THREE.Mesh(new THREE.SphereGeometry(radius, 40, 28), material);
  mesh.scale.set(...scale);
  return mesh;
}

export function at<T extends THREE.Object3D>(object: T, x: number, y: number, z: number) {
  object.position.set(x, y, z);
  return object;
}

/** Nama bagian yang bergerak, dipakai `scripts/export-mascots.mjs` untuk maskot native di Windows. */
export function named<T extends { name: string }>(object: T, name: string) {
  object.name = name;
  return object;
}

/** Berkedip sebentar setiap beberapa detik. Nilainya bukaan mata, 0 sampai 1. */
export function blink(time: number) {
  const phase = (time + Math.sin(time * 0.37) * 0.8) % 4.2;
  return phase < 0.16 ? Math.abs(phase - 0.08) / 0.08 : 1;
}

/** Segitiga bersudut tumpul untuk telinga kucing. */
export function earShape(width: number, height: number) {
  const shape = new THREE.Shape();
  shape.moveTo(-width / 2, 0);
  shape.quadraticCurveTo(-width * 0.42, height * 0.62, -width * 0.09, height * 0.95);
  shape.quadraticCurveTo(0, height * 1.05, width * 0.09, height * 0.95);
  shape.quadraticCurveTo(width * 0.42, height * 0.62, width / 2, 0);
  shape.quadraticCurveTo(0, -height * 0.12, -width / 2, 0);
  return shape;
}
