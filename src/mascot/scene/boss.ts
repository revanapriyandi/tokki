import * as THREE from 'three';
import { coatOf, MOOD_COLOR } from './colors';
import { createFace } from './face';
import { hop, tilt } from './motion';
import { glasses, goblet, necklace } from './outfit';
import { at, blink, earShape, named } from './parts';
import { drawn, smoothed, tuft } from './toon';
import type { Character, Emotion } from './types';

const HEAD = 1.18;
const HEAD_RADII: [number, number, number] = [0.6, 0.48, 0.5];
const TAIL_JOINTS = 30;
const SIP_EVERY = 11;
const SIP_LENGTH = 2.6;

const EAR_DROOP: Partial<Record<Emotion, number>> = {
  worried: 0.22,
  panic: 0.4,
  angry: 0.5,
  sad: 0.45,
  sleep: 0.14,
  surprised: -0.1,
  curious: -0.08,
};
/** Tinggi gelas: positif diangkat bersulang, negatif diturunkan. */
const TOAST: Partial<Record<Emotion, number>> = { happy: 0.5, love: 0.4, sleep: -0.35, sad: -0.3 };

/** Kucing bos bergaya anime. Isi gelasnya adalah sisa limit, dan liontinnya mengikuti warnanya. */
export function createBoss(coatName: string): Character {
  const coat = coatOf(coatName);
  const [skin, line] = coatName === 'black' ? ['#2f2f36', '#08080b'] : [coat.fur, coat.line];
  const paint = (geometry: THREE.BufferGeometry, outline?: number) =>
    drawn(geometry, skin, line, outline);
  const group = new THREE.Group();

  const body = named(new THREE.Group(), 'body');
  const outlinePoints = [
    [0, 0],
    [0.4, 0.01],
    [0.53, 0.12],
    [0.54, 0.32],
    [0.45, 0.58],
    [0.33, 0.8],
    [0.24, 0.94],
    [0, 0.98],
  ].map(([x, y]) => new THREE.Vector2(x, y));
  const torso = new THREE.LatheGeometry(new THREE.SplineCurve(outlinePoints).getPoints(44), 44);
  torso.scale(1, 1, 0.86);
  torso.computeVertexNormals();
  body.add(paint(torso));
  for (const side of [-1, 1]) {
    const foot = new THREE.SphereGeometry(0.16, 28, 20);
    foot.scale(1, 0.72, 1.45);
    foot.computeVertexNormals();
    const paw = at(paint(foot), side * 0.3, 0.11, 0.42);
    paw.rotation.y = side * 0.32;
    body.add(paw);
  }
  for (const [x, turn] of [
    [-0.13, 0.35],
    [0, 0],
    [0.13, -0.35],
  ] as const) {
    const chest = at(paint(tuft(0.2, 0.075), 0.01), x, 0.8, 0.3 - Math.abs(x) * 0.3);
    chest.rotation.set(0.35, 0, Math.PI + turn);
    body.add(chest);
  }
  const heart = named(
    new THREE.MeshStandardMaterial({ roughness: 0.3, emissiveIntensity: 0.45 }),
    'heart',
  );
  body.add(at(necklace(0.335, 0.2, heart), 0, 0.84, 0.03));

  const limb = (length: number, radius: number) => {
    const geometry = new THREE.CapsuleGeometry(radius, length, 10, 22);
    geometry.translate(0, -length / 2, 0);
    return paint(geometry);
  };
  const resting = at(limb(0.34, 0.1), 0.35, 0.66, 0.16);
  resting.rotation.set(-0.72, 0, 0.42);
  const holding = named(at(new THREE.Group(), -0.33, 0.68, 0.16), 'holding');
  holding.add(limb(0.24, 0.1));
  const forearm = named(at(new THREE.Group(), 0, -0.24, 0), 'forearm');
  forearm.add(limb(0.2, 0.092), at(paint(new THREE.SphereGeometry(0.115, 26, 20)), 0, -0.24, 0));
  const drink = goblet();
  const hand = named(at(new THREE.Group(), 0, -0.25, 0.1), 'hand');
  hand.add(at(drink.group, 0, 0.1, 0.02));
  forearm.add(hand);
  holding.add(forearm);
  body.add(resting, holding);

  const head = named(at(new THREE.Group(), 0, HEAD, 0.06), 'head');
  const skull = new THREE.SphereGeometry(1, 52, 38);
  const points = skull.attributes.position!;
  for (let index = 0; index < points.count; index++) {
    const y = points.getY(index);
    // Pipi lebih lebar daripada dahi, seperti kucing jantan dewasa.
    points.setX(index, points.getX(index) * (1 + 0.13 * Math.max(0, 0.35 - y)));
  }
  skull.scale(...HEAD_RADII);
  skull.computeVertexNormals();
  head.add(paint(skull));
  for (const side of [-1, 1]) {
    for (const [y, turn, size] of [
      [-0.06, 1.25, 0.2],
      [-0.18, 1.62, 0.24],
      [-0.3, 2.05, 0.2],
    ] as const) {
      const cheek = at(paint(tuft(size, 0.09), 0.011), side * 0.52, y, 0.02);
      cheek.rotation.z = -side * turn;
      cheek.scale.x = -side;
      head.add(cheek);
    }
  }
  const ears = [-1, 1].map((side) => {
    const ear = named(at(new THREE.Group(), side * 0.34, 0.3, -0.03), `ear${side}`);
    const solid = {
      depth: 0.06,
      bevelEnabled: true,
      bevelSize: 0.03,
      bevelThickness: 0.03,
      bevelSegments: 5,
    };
    const outer = new THREE.ExtrudeGeometry(earShape(0.4, 0.5), { ...solid, curveSegments: 24 });
    ear.add(at(paint(smoothed(outer)), 0, 0, -0.05));
    const inner = coatName === 'black' ? '#191722' : coat.inner;
    const lining = new THREE.Mesh(
      new THREE.ShapeGeometry(earShape(0.25, 0.36), 24),
      new THREE.MeshBasicMaterial({ color: inner }),
    );
    ear.add(at(lining, 0, 0.05, 0.046));
    ear.rotation.y = side * 0.28;
    head.add(ear);
    return { ear, side };
  });
  const face = createFace(
    {
      radii: [HEAD_RADII[0] * 1.03 + 0.012, HEAD_RADII[1] + 0.012, HEAD_RADII[2] + 0.012],
      size: 1.02,
      offset: -0.05,
    },
    { eyeX: 118, eyeY: 228, line: coat.line, nose: coat.nose, whiskers: null, eye: 'lounge' },
  );
  head.add(face.mesh);
  const spectacles = named(at(glasses(0.232, 0.385, 0.3, 0.42), 0, 0.005, 0.51), 'spectacles');
  head.add(spectacles);

  const tail = Array.from({ length: TAIL_JOINTS }, (_, index) =>
    named(
      paint(new THREE.SphereGeometry(0.085 - (index / TAIL_JOINTS) * 0.02, 18, 14), 0.012),
      `tail${index}`,
    ),
  );
  group.add(...tail, body, head);

  return {
    group,
    fit: 1.05,
    update({ time, look, mood, emotion, levels, walk, poke }) {
      heart.color.set(MOOD_COLOR[mood]);
      heart.emissive.set(MOOD_COLOR[mood]);
      drink.fill(1 - Math.max(...levels));

      const asleep = emotion === 'sleep';
      const breath = Math.sin(time * (asleep ? 1.1 : 1.7)) * 0.012;
      body.scale.set(1 + breath, 1 - breath * 0.6, 1 + breath);
      head.position.y = HEAD - (asleep ? 0.05 : 0) + breath * 0.4;

      const cycle = time % SIP_EVERY;
      const calm = emotion === 'calm' || emotion === 'bored';
      const sip = calm && cycle < SIP_LENGTH ? Math.sin((cycle / SIP_LENGTH) * Math.PI) ** 0.7 : 0;
      head.rotation.set(
        (asleep ? 0.26 : -0.05 + look.y * 0.16) - sip * 0.1,
        (asleep ? 0 : look.x * 0.4) - sip * 0.28,
        tilt(emotion, time) * 0.7,
      );
      face.update(emotion, '#efdcd6', look, blink(time * 0.75), time);

      const shake = emotion === 'panic' || emotion === 'angry' ? Math.sin(time * 34) * 0.05 : 0;
      const lift = (TOAST[emotion] ?? 0) + sip * 0.52 + poke * 0.3;
      holding.rotation.set(-0.55 - lift * 0.5, 0, -0.78 + sip * 0.58 + shake);
      forearm.rotation.set(-1.15 - lift * 0.7, 0, 0.3 + sip * 0.22);
      // Gelas tetap tegak ke mana pun lengannya bergerak, dan baru miring saat diminum.
      hand.rotation.set(1.7 + lift * 1.2 - sip * 0.3, 0, 0.48 - sip * 1.11 - shake);

      // Kacamata melorot saat kaget.
      const slip = emotion === 'surprised' || emotion === 'panic' ? 1 : 0;
      spectacles.position.y += (0.005 - slip * 0.09 - spectacles.position.y) * 0.2;
      for (const { ear, side } of ears) {
        const twitch = Math.max(0, Math.sin(time * 0.8 + side) - 0.97) * 7;
        ear.rotation.z = side * -(0.2 + (EAR_DROOP[emotion] ?? 0) + twitch);
      }
      tail.forEach((joint, index) => {
        const along = index / (TAIL_JOINTS - 1);
        const pace = emotion === 'angry' ? 7 : emotion === 'panic' ? 6 : asleep ? 0.4 : 1.2;
        const sway = Math.sin(time * pace - along * 2) * along * 0.16;
        joint.position.set(
          0.36 + Math.sin(along * 2.3) * 0.42 + sway,
          0.1 + along ** 1.8 * 0.62,
          -0.3 + along * 0.1,
        );
      });
      hop(group, time, walk, poke * 0.5);
    },
  };
}
