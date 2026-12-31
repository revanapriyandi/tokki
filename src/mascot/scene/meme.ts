import * as THREE from 'three';
import { MOOD_COLOR } from './colors';
import { createFace } from './face';
import { fluffy, roundGeometry } from './fluff';
import { HEAD_BACK, tilt } from './motion';
import { at, ball, blink, earShape, named, plain } from './parts';
import { natureOf } from '../natures';
import { bone, createRig, type Build } from './rig';
import type { Character, Emotion } from './types';
import { createWear } from './wear';

const BUILD: Build = {
  hip: [0.24, 0.2, 0.14],
  stance: 0.19,
  leg: 0.22,
  foot: [0.27, 0.09, 0.38],
  splay: 0.5,
  lift: 0.31,
  shoulder: [0.38, 0.66, 0.08],
  arm: 0.22,
  waist: 0.3,
  neck: 0.74,
};
const HEAD = 1.12;
const RADII: [number, number, number] = [0.62, 0.55, 0.54];
const FUR = 0.05;
const TAIL_JOINTS = 8;
const WHITE = { color: '#e9dfd2', tip: '#fffdf8', length: FUR, density: 58 };
const ORANGE = '#eda251';

const smooth = (from: number, to: number, value: number) => {
  const step = Math.min(1, Math.max(0, (value - from) / (to - from)));
  return step * step * (3 - 2 * step);
};

/** Corak oranye: moncong, batang hidung, dan sisi dahi sebelah. */
function mask(x: number, y: number, z: number) {
  if (z < 0.02) return 0;
  const ragged = Math.sin(x * 41 + y * 23) * 0.022 + Math.sin(y * 57) * 0.014;
  const muzzle =
    1 - smooth(0.8, 1.12, Math.hypot((x - 0.01) / 0.27, (y + 0.17) / 0.2) + ragged * 2);
  const bridge =
    (1 - smooth(0.07, 0.13, Math.abs(x - 0.01) + ragged)) *
    smooth(-0.1, 0, y) *
    (1 - smooth(0.3, 0.4, y));
  const brow = smooth(0.02, 0.1, x + ragged) * smooth(0.13, 0.22, y + ragged);
  return Math.max(muzzle, bridge, brow);
}

/** Kucing meme: putih dengan topeng oranye, telinga menyamping, dan tatapan kosong. */
export function createMeme(): Character {
  const group = new THREE.Group();
  const body = named(new THREE.Group(), 'body');
  body.add(at(fluffy(roundGeometry(1, [0.5, 0.56, 0.44]), WHITE), 0, 0.46, 0));
  const bell = named(new THREE.MeshStandardMaterial({ roughness: 0.22, metalness: 0.35 }), 'mood');
  const chime = at(new THREE.Group(), 0, 0.63, 0.5);
  chime.add(ball(bell, 0.075), at(ball(plain('#3a2a18'), 0.02, [1, 1.6, 0.6]), 0, -0.03, 0.066));

  const head = named(at(new THREE.Group(), 0, HEAD, 0.06), 'head');
  head.add(fluffy(roundGeometry(1, RADII), { ...WHITE, patch: { color: ORANGE, amount: mask } }));
  const ears = [-1, 1].map((side) => {
    const ear = named(at(new THREE.Group(), side * 0.46, 0.3, 0), `ear${side}`);
    const outer = new THREE.ExtrudeGeometry(earShape(0.36, 0.46), {
      depth: 0.04,
      bevelEnabled: true,
      bevelSize: 0.03,
      bevelThickness: 0.03,
      bevelSegments: 5,
      curveSegments: 22,
    });
    const coat =
      side < 0
        ? { ...WHITE, color: '#e2a76a', tip: '#f8d9ae' }
        : { ...WHITE, color: '#d3b3a4', tip: '#f3ded3' };
    ear.add(at(fluffy(outer, { ...coat, length: 0.028 }), 0, 0, -0.04));
    ear.add(
      at(
        new THREE.Mesh(new THREE.ShapeGeometry(earShape(0.23, 0.32), 22), plain('#efc3ae')),
        0,
        0.05,
        0.062,
      ),
    );
    head.add(ear);
    return { ear, side };
  });
  const face = createFace(
    { radii: [RADII[0] + FUR, RADII[1] + FUR, RADII[2] + FUR], size: 1.1, offset: -0.05 },
    { eyeX: 128, eyeY: 196, line: '#5b3527', nose: 'transparent', whiskers: null, eye: 'button' },
  );
  head.add(face.mesh, ...createWear(RADII[1]));

  const pink = new THREE.MeshStandardMaterial({ color: '#f58d8b', roughness: 0.42 });
  const nose = at(new THREE.Group(), 0, -0.055, 0.575);
  nose.add(
    ball(pink, 0.075, [1.15, 0.72, 0.6]),
    at(ball(pink, 0.05, [0.62, 1.1, 0.6]), 0, -0.045, 0.004),
  );
  for (const side of [-1, 1])
    nose.add(at(ball(plain('#8b3b3f'), 0.015, [1.7, 0.6, 0.6]), side * 0.042, -0.026, 0.043));
  head.add(nose);

  const thread = new THREE.MeshBasicMaterial({ color: '#fffaf0', transparent: true, opacity: 0.9 });
  for (const side of [-1, 1]) {
    for (const [rise, bend] of [
      [0.07, 0.02],
      [0.0, -0.07],
      [-0.07, -0.18],
    ] as const) {
      const curve = new THREE.QuadraticBezierCurve3(
        new THREE.Vector3(side * 0.24, -0.14 + rise * 0.4, 0.53),
        new THREE.Vector3(side * 0.5, -0.12 + rise, 0.56),
        new THREE.Vector3(side * 0.78, -0.14 + rise + bend, 0.4),
      );
      head.add(new THREE.Mesh(new THREE.TubeGeometry(curve, 18, 0.0045, 6), thread));
    }
  }

  const tail = Array.from({ length: TAIL_JOINTS }, (_, index) =>
    named(
      fluffy(roundGeometry(0.095), { ...WHITE, color: '#e0964c', tip: '#f7c98b' }),
      `tail${index}`,
    ),
  );
  const limb = (length: number, radius: number) =>
    fluffy(bone(length, radius), { ...WHITE, length: 0.03 });
  const rig = createRig({
    group,
    body,
    head,
    tail,
    ears: ears.map(({ ear }) => ear),
    extras: [chime],
    pelvis: fluffy(roundGeometry(1, [0.47, 0.34, 0.41]).translate(0, 0.35, 0), WHITE),
    build: BUILD,
    nature: natureOf('meme'),
    thigh: () => limb(BUILD.leg, 0.11),
    shin: () => limb(BUILD.leg, 0.092),
    foot: () => fluffy(roundGeometry(0.13, [1, 0.75, 1.25]), { ...WHITE, length: 0.03 }),
    upper: () => limb(BUILD.arm, 0.085),
    lower: () => limb(BUILD.arm, 0.088),
    arms: [-1, 1],
  });

  return {
    group,
    fit: 1.13,
    speed: rig.speed,
    cadence: rig.cadence,
    update(frame) {
      const { time, look, mood, emotion, walk } = frame;
      bell.color.set(MOOD_COLOR[mood]);
      const asleep = emotion === 'sleep';
      const breath = Math.sin(time * (asleep ? 1.2 : 1.9)) * 0.014;
      body.scale.set(1 + breath, 1 - breath * 0.6, 1 + breath);
      head.position.y = HEAD + breath * 0.4 - (asleep ? 0.05 : 0);
      head.rotation.set(
        asleep ? 0.22 : look.y * 0.18,
        (asleep ? 0 : look.x * 0.4) - walk * HEAD_BACK,
        tilt(emotion, time) * 0.8,
      );
      face.update(emotion, '#a59a62', look, blink(time * 0.7), time);
      for (const { ear, side } of ears) {
        const twitch = Math.max(0, Math.sin(time * 0.8 + side) - 0.97) * 7;
        ear.rotation.z = side * -((FLAT_EARS[emotion] ?? 0.82) + twitch);
      }
      tail.forEach((joint, index) => {
        const along = index / (TAIL_JOINTS - 1);
        const sway = Math.sin(time * (emotion === 'angry' ? 7 : 1.4) - along * 1.6) * along * 0.13;
        joint.position.set(
          0.36 + Math.sin(along * 2) * 0.36 + sway,
          0.14 + along ** 1.7 * 0.5,
          -0.24 + along * 0.1,
        );
      });
      rig.pose(frame);
    },
  };
}

/** Telinganya memang sudah menyamping. Emosi hanya menggesernya. */
const FLAT_EARS: Partial<Record<Emotion, number>> = {
  happy: 0.6,
  curious: 0.5,
  surprised: 0.42,
  worried: 1.05,
  panic: 1.2,
  angry: 1.35,
  sad: 1.3,
};
