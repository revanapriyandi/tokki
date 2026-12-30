import * as THREE from 'three';
import { coatOf, COOL_IRIS, IRIS, MOOD_COLOR } from './colors';
import { createFace } from './face';
import { fluffy, roundGeometry } from './fluff';
import { headphones, scarf } from './gear';
import { hop, tilt } from './motion';
import { at, ball, blink, earShape, named, plain } from './parts';
import type { Character, Emotion } from './types';

const TAIL_JOINTS = 9;
const HEAD = 1.06;
const HEAD_SCALE: [number, number, number] = [0.72, 0.595, 0.6];
const FUR = 0.065;

type PerEmotion = Record<Emotion, number>;

const EAR_DROOP: PerEmotion = {
  calm: 0,
  happy: -0.06,
  love: 0.12,
  curious: -0.14,
  surprised: -0.16,
  worried: 0.34,
  panic: 0.52,
  angry: 0.62,
  sad: 0.6,
  dizzy: 0.2,
  bored: 0.28,
  sleep: 0.2,
};
const TAIL_PACE: PerEmotion = {
  calm: 1.5,
  happy: 4.5,
  love: 2.6,
  curious: 2.2,
  surprised: 6,
  worried: 3,
  panic: 7,
  angry: 7,
  sad: 0.9,
  dizzy: 3,
  bored: 0.9,
  sleep: 0.5,
};

/**
 * Anak kucing berkepala besar. Gaya `cute` berbulu lebat dengan lonceng, gaya `cool` berbulu pendek dengan
 * headphone dan syal. Lonceng dan lampu headphone mengikuti warna limit.
 */
export function createCat(coatName: string, style: 'cute' | 'cool'): Character {
  const cool = style === 'cool';
  const coat = coatOf(coatName);
  const pelt = { color: coat.fur, tip: coat.tip, density: cool ? 64 : 46 };
  const fur = cool ? 0.032 : FUR;
  const group = new THREE.Group();

  const body = named(new THREE.Group(), 'body');
  body.add(at(fluffy(roundGeometry(0.42, [1, 0.98, 0.9]), { ...pelt, length: fur }), 0, 0.4, 0));
  const belly = { color: coat.belly, tip: coat.belly, length: fur * 0.8 };
  body.add(at(fluffy(roundGeometry(0.24, [0.95, 1, 0.5]), belly), 0, 0.4, 0.27));
  for (const side of [-1, 1]) {
    body.add(
      at(
        fluffy(roundGeometry(0.115, [1, 0.8, 1.15]), { ...pelt, length: fur * 0.7 }),
        side * 0.15,
        0.09,
        0.32,
      ),
    );
  }
  const light = named(
    new THREE.MeshStandardMaterial({ roughness: 0.22, metalness: 0.35 }),
    cool ? 'lamp' : 'mood',
  );
  const chime = named(at(new THREE.Group(), 0, 0.555, 0.5), 'chime');
  chime.add(ball(light, 0.085), at(ball(plain('#3a2a18'), 0.022, [1, 1.6, 0.6]), 0, -0.03, 0.075));

  const head = named(at(new THREE.Group(), 0, HEAD, 0.04), 'head');
  head.add(fluffy(roundGeometry(1, HEAD_SCALE), { ...pelt, length: fur }));
  const ears = [-1, 1].map((side) => {
    const ear = named(at(new THREE.Group(), side * 0.385, 0.385, 0), `ear${side}`);
    const outer = new THREE.ExtrudeGeometry(earShape(0.43, 0.4), {
      depth: 0.05,
      bevelEnabled: true,
      bevelSize: 0.05,
      bevelThickness: 0.05,
      bevelSegments: 6,
      curveSegments: 24,
    });
    ear.add(at(fluffy(outer, { ...pelt, length: fur * 0.7 }), 0, 0, -0.05));
    const inner = new THREE.Mesh(
      new THREE.ShapeGeometry(earShape(0.3, 0.28), 24),
      plain(cool ? '#7d2f45' : coat.inner),
    );
    ear.add(at(inner, 0, 0.05, 0.098));
    ear.rotation.y = side * 0.22;
    head.add(ear);
    return { ear, side };
  });
  const face = createFace(
    {
      radii: [HEAD_SCALE[0] + fur, HEAD_SCALE[1] + fur, HEAD_SCALE[2] + fur],
      size: 1.28,
      offset: -0.09,
    },
    {
      eyeX: 116,
      eyeY: 236,
      line: coat.line,
      nose: coat.nose,
      whiskers: coat.line,
      eye: cool ? 'sharp' : 'round',
    },
  );
  head.add(face.mesh);

  const tail = Array.from({ length: TAIL_JOINTS }, (_, index) => {
    const along = index / (TAIL_JOINTS - 1);
    const joint = fluffy(roundGeometry(0.085 + along * 0.035), { ...pelt, length: fur * 0.9 });
    return named(joint, `tail${index}`);
  });
  const wrap = scarf();
  if (cool) {
    light.emissiveIntensity = 1.4;
    head.add(at(headphones(0.79, 0.68, light), 0, -0.02, -0.02));
    group.add(at(wrap.group, 0, 0.6, 0.02));
  } else {
    group.add(chime);
  }
  group.add(body, head, ...tail);

  return {
    group,
    fit: 1.08,
    update({ time, look, mood, emotion, walk, poke }) {
      light.color.set(MOOD_COLOR[mood]);
      if (cool) {
        light.emissive.set(MOOD_COLOR[mood]);
        wrap.update(time, Math.abs(walk) + poke);
      }
      const asleep = emotion === 'sleep';
      const breath = Math.sin(time * (asleep ? 1.3 : 2.4)) * 0.016;
      body.scale.set(1 + breath * 0.6, 1 - breath, 1 + breath * 0.6);
      head.position.y = HEAD - breath * 0.5 - (asleep ? 0.05 : 0);
      head.rotation.set(
        asleep ? 0.2 : look.y * 0.22,
        asleep ? 0 : look.x * 0.42,
        tilt(emotion, time) + poke * Math.sin(time * 22) * 0.06,
      );
      face.update(emotion, (cool ? COOL_IRIS : IRIS)[mood], look, blink(time), time);
      for (const { ear, side } of ears) {
        const twitch = Math.max(0, Math.sin(time * 0.9 + side) - 0.97) * 7;
        ear.rotation.z = side * -(0.3 + EAR_DROOP[emotion] + twitch);
      }
      chime.rotation.z = Math.sin(time * 9) * (walk === 0 ? poke * 0.4 : 0.35);
      tail.forEach((joint, index) => {
        const along = index / (TAIL_JOINTS - 1);
        const sway = Math.sin(time * TAIL_PACE[emotion] - along * 1.6) * along * 0.13;
        const lift = asleep ? 0.02 : along ** 1.7 * 0.5;
        joint.position.set(
          0.34 + Math.sin(along * 2) * 0.42 + sway,
          0.17 + lift,
          -0.2 + along * 0.12,
        );
      });
      hop(group, time, walk, poke);
    },
  };
}
