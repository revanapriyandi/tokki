import * as THREE from 'three';
import { coatOf, MOOD_COLOR } from './colors';
import { createFace } from './face';
import { fluffy, roundGeometry } from './fluff';
import { HEAD_BACK, tilt } from './motion';
import { at, blink, named, plain } from './parts';
import { natureOf } from '../natures';
import { bone, createRig, type Build } from './rig';
import type { Character, Emotion } from './types';
import { createWear } from './wear';

const BUILD: Build = {
  hip: [0.22, 0.18, 0.08],
  stance: 0.17,
  leg: 0.205,
  foot: [0.2, 0.08, 0.3],
  splay: 0.2,
  lift: 0.3,
  shoulder: [0.31, 0.54, 0.08],
  arm: 0.21,
  waist: 0.26,
  neck: 0.62,
};
const EAR = 0.5;
const HEAD = 0.98;
const HEAD_SCALE: [number, number, number] = [0.67, 0.57, 0.58];
const FUR = 0.075;
const EAR_DROOP: Partial<Record<Emotion, number>> = {
  worried: 0.35,
  panic: 0.5,
  angry: 0.45,
  sad: 0.95,
  bored: 0.45,
  sleep: 0.8,
};

/** Kelinci Tokki. Setiap telinga adalah batang limit satu akun. */
export function createRabbit(coatName: string): Character {
  const coat = coatOf(coatName);
  const pelt = { color: coat.fur, tip: coat.tip };
  const group = new THREE.Group();

  const body = named(new THREE.Group(), 'body');
  body.add(at(fluffy(roundGeometry(0.4, [1, 0.92, 0.9]), pelt), 0, 0.35, 0));
  body.add(at(fluffy(roundGeometry(0.15), { ...pelt, length: 0.1 }), 0.05, 0.25, -0.42));

  const head = named(at(new THREE.Group(), 0, HEAD, 0.04), 'head');
  head.add(fluffy(roundGeometry(1, HEAD_SCALE), { ...pelt, length: FUR }));
  const face = createFace(
    {
      radii: [HEAD_SCALE[0] + FUR, HEAD_SCALE[1] + FUR, HEAD_SCALE[2] + FUR],
      size: 1.22,
      offset: -0.07,
    },
    { eyeX: 118, eyeY: 240, line: coat.line, nose: coat.nose, whiskers: null, eye: 'round' },
  );
  head.add(face.mesh, ...createWear(HEAD_SCALE[1] + FUR));

  const ears = [-1, 1].map((side) => {
    const ear = named(at(new THREE.Group(), side * 0.22, 0.45, -0.02), `ear${side}`);
    const outer = new THREE.CapsuleGeometry(0.135, EAR, 12, 32);
    outer.scale(1, 1, 0.6);
    outer.computeVertexNormals();
    const track = new THREE.Mesh(new THREE.CapsuleGeometry(0.078, EAR, 8, 24), plain(coat.inner));
    track.scale.z = 0.25;
    const material = named(
      new THREE.MeshStandardMaterial({ roughness: 0.4, emissiveIntensity: 0.4 }),
      `level${side}`,
    );
    const fill = named(
      new THREE.Mesh(new THREE.CapsuleGeometry(0.08, 1, 8, 24), material),
      `fill${side}`,
    );
    ear.add(at(fluffy(outer, { ...pelt, length: 0.045 }), 0, EAR / 2, 0));
    ear.add(at(track, 0, EAR / 2, 0.115), at(fill, 0, 0, 0.12));
    head.add(ear);
    return { ear, fill, material, side };
  });
  const limb = (length: number, radius: number) =>
    fluffy(bone(length, radius), { ...pelt, length: 0.045 });
  const rig = createRig({
    group,
    body,
    head,
    tail: [],
    ears: ears.map(({ ear }) => ear),
    extras: [],
    pelvis: fluffy(roundGeometry(0.37, [1, 0.7, 0.9]).translate(0, 0.27, 0), pelt),
    build: BUILD,
    nature: natureOf('rabbit'),
    thigh: () => limb(BUILD.leg, 0.1),
    shin: () => limb(BUILD.leg, 0.082),
    foot: () => fluffy(roundGeometry(0.13, [0.95, 0.7, 1.4]), { ...pelt, length: 0.045 }),
    upper: () => limb(BUILD.arm, 0.075),
    lower: () => limb(BUILD.arm, 0.078),
    arms: [-1, 1],
  });

  return {
    group,
    fit: 1.02,
    speed: rig.speed,
    cadence: rig.cadence,
    update(frame) {
      const { time, look, emotion, levels, walk, poke } = frame;
      const asleep = emotion === 'sleep';
      const breath = Math.sin(time * (asleep ? 1.3 : 2.4)) * 0.016;
      body.scale.set(1 + breath * 0.6, 1 - breath, 1 + breath * 0.6);
      head.position.y = HEAD - breath * 0.5 - (asleep ? 0.04 : 0);
      head.rotation.set(
        asleep ? 0.18 : look.y * 0.22,
        (asleep ? 0 : look.x * 0.42) - walk * HEAD_BACK,
        tilt(emotion, time),
      );
      face.update(emotion, '#c2607f', look, blink(time), time);
      ears.forEach(({ ear, fill, material, side }, index) => {
        const droop = EAR_DROOP[emotion] ?? 0;
        ear.rotation.z = side * -(0.14 + droop + Math.sin(time * 1.3 + index) * 0.03 + poke * 0.2);
        const level = Math.max(0.02, levels[index]!);
        fill.scale.set(1, (EAR * level) / 1.16, 0.25);
        fill.position.y = (EAR * level) / 2;
        const color = MOOD_COLOR[level >= 0.9 ? 'critical' : level >= 0.75 ? 'warn' : 'calm'];
        material.color.set(color);
        material.emissive.set(color);
      });
      rig.pose(frame);
    },
  };
}
