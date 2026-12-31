import * as THREE from 'three';
import type { Nature, Point } from '../natures';
import { named, plain } from './parts';
import { drawn } from './toon';
import type { Emotion, Frame } from './types';

/** Letak tangan pada saat ini dari sebuah gerakan. */
const shaken = (hand: Point, shake: Point, angle: number) =>
  hand.map((value, axis) => value + shake[axis]! * Math.sin(angle)) as Point;

/** Ukuran rangka satu maskot. Sepadan dengan `Build` di `src-tauri/src/native/mascot/rig.rs`. */
export type Build = {
  /** Panggul saat duduk, untuk sisi kanan. */
  hip: Point;
  /** Setengah jarak kedua kaki saat berdiri. */
  stance: number;
  /** Panjang paha, dan betis yang sama panjang. */
  leg: number;
  /** Tengah telapak saat duduk, dan hadapnya ke samping. */
  foot: Point;
  splay: number;
  /** Kenaikan badan saat berdiri. */
  lift: number;
  shoulder: Point;
  /** Panjang lengan atas dan lengan bawah. */
  arm: number;
  /** Tinggi sendi pinggang dan leher. */
  waist: number;
  neck: number;
};

/** Bagian langkah saat telapaknya menapak. */
const PLANTED = 0.6;
/** Pengecilan saat berdiri, supaya telinganya tetap di dalam jendela. */
const STANDING = 0.95;
/** Hadap badan saat berjalan. */
export const PROFILE = 1.25;

/** Laju jalan dalam satuan adegan, supaya telapak yang menapak tidak bergeser di lantai. */
export const walkSpeed = ({ leg }: Build, { reach, cadence }: Nature) =>
  ((2 * leg * reach) / PLANTED) * cadence * STANDING * Math.sin(PROFILE);

/** Titik gantung saat diangkat, setinggi tengkuk. */
const NAPE = 1.15;

/** Tekukan lutut saat mendarat: cepat turun, lalu pelan bangkit. */
export const crouch = (land: number) => Math.sin(Math.PI * land ** 2.2);

/** Badan berayun dari tengkuknya, bukan dari kakinya. */
export function dangle(group: THREE.Group, swing: number) {
  group.rotation.z = swing;
  group.position.x = Math.sin(swing) * NAPE;
  group.position.y += (1 - Math.cos(swing)) * NAPE;
}

const mix = (from: number, to: number, share: number) => from + (to - from) * share;
const blend = (from: Point, to: Point, share: number) =>
  from.map((value, axis) => mix(value, to[axis]!, share)) as Point;
const ease = (share: number) => share * share * (3 - 2 * share);

/** Letak telapak dalam satu langkah: maju-mundur, terangkat, dan jungkitannya. */
export function gait(phase: number) {
  if (phase < PLANTED) {
    const landing = Math.max(0, 1 - phase / 0.1) * -0.3;
    const leaving = Math.max(0, (phase - PLANTED + 0.15) / 0.15) * 0.5;
    return { along: 0.5 - phase / PLANTED, up: 0, pitch: landing + leaving };
  }
  const swing = (phase - PLANTED) / (1 - PLANTED);
  return {
    along: ease(swing) - 0.5,
    up: Math.sin(swing * Math.PI),
    pitch: mix(0.5, -0.3, swing),
  };
}

/** Letak sendi tengah dari dua tulang sepanjang `bone`, ditekuk ke arah `pole`. */
export function bend(from: Point, to: Point, bone: number, pole: Point) {
  const start = new THREE.Vector3(...from);
  const way = new THREE.Vector3(...to).sub(start);
  const far = Math.min(Math.max(way.length(), 1e-4), 2 * bone - 1e-3);
  way.normalize();
  const side = new THREE.Vector3(...pole);
  side.addScaledVector(way, -side.dot(way)).normalize();
  const middle = start
    .clone()
    .addScaledVector(way, far / 2)
    .addScaledVector(side, Math.sqrt(bone * bone - (far * far) / 4));
  return { start, middle, end: start.clone().addScaledVector(way, far) };
}

const DOWN = new THREE.Vector3(0, -1, 0);

/** Tulang menggantung dari pangkalnya, lalu diputar sampai ujungnya menunjuk `to`. */
function aim(bone: THREE.Object3D, from: THREE.Vector3, to: THREE.Vector3) {
  bone.position.copy(from);
  bone.quaternion.setFromUnitVectors(DOWN, to.clone().sub(from).normalize());
}

/**
 * Letak tangan untuk setiap perasaan, dihitung dari bahu dalam panjang satu ruas lengan. `null` berarti
 * tangannya santai. Sisi 1 adalah tangan yang bebas pada semua maskot.
 */
export function gesture(
  { idle, cheer }: Nature,
  emotion: Emotion,
  side: number,
  time: number,
): Point | null {
  const free = side > 0;
  switch (emotion) {
    case 'happy':
      return free || cheer.both ? shaken(cheer.hand, cheer.shake, time * cheer.pace + side) : null;
    case 'love':
      return [-0.75, -0.35 + Math.sin(time * 5) * 0.1, 1.45];
    case 'surprised':
      return [0.1, 0.45, 1.9];
    case 'worried':
      return [-0.65, -0.35 + Math.sin(time * 6 + side) * 0.08, 1.4];
    case 'panic':
      return [1.55, 0.8 + Math.sin(time * 18 + side) * 0.18, 0.5];
    case 'angry':
      return [0.75, -1.15, 0.45];
    case 'sad':
      return [0.1, -1.6, 0.8];
    case 'dizzy':
      return [1.75, Math.sin(time * 4 + side) * 0.5 - 0.2, 0.4];
    case 'curious':
    case 'bored':
      return free ? [-0.5, 0.1 + Math.sin(time * 1.6) * 0.06, 1.8] : null;
    case 'calm': {
      const shown = waving(time) > 0 && (free || idle.both);
      return shown ? shaken(idle.hand, idle.shake, time * idle.pace + side) : null;
    }
    default:
      return null;
  }
}

/** Kedua tangan bergantian mengetuk papan ketik. */
const tapping = ({ typing }: Nature, side: number, time: number): Point => [
  -0.3 + Math.sin(time * 3.1 + side) * 0.1,
  -1.25 + Math.max(0, Math.sin(time * typing.pace + side * 1.9)) * typing.high,
  1.2,
];

/** Lengan yang tergantung santai saat berjalan. */
const LOOSE: Point = [0.65, -1.6, 0];

const WAVE_EVERY = 23;
const WAVE_FROM = 14;
const WAVE_LENGTH = 2.6;

/** Seberapa penuh lambaiannya, 0 sampai 1. */
export function waving(time: number) {
  const at = ((time % WAVE_EVERY) - WAVE_FROM) / WAVE_LENGTH;
  return at > 0 && at < 1 ? Math.min(1, Math.sin(at * Math.PI) * 2.2) : 0;
}

/** Setiap telinga menjentik menurut jamnya sendiri, dua kali berturut-turut. */
function flick(side: number, time: number) {
  const at = (time + side) % (side > 0 ? 5.3 : 7.1);
  return at < FLICK ? Math.sin((at / FLICK) * 2 * Math.PI) ** 2 : 0;
}

const FLICK = 0.5;

/** Gerak telinga di luar rebahannya: condong ke depan, menoleh, dan merebah. */
export function earMotion(
  emotion: Emotion,
  side: number,
  time: number,
  look: Frame['look'],
): Point {
  const asleep = emotion === 'sleep';
  const listening: Point = asleep
    ? [0, 0, flick(side, time) * 0.12]
    : [look.y * 0.16, look.x * 0.4, flick(side, time) * 0.3];
  const [lean, turn, drop] = listening;
  switch (emotion) {
    case 'happy':
    case 'love':
      return [lean, turn, drop + Math.sin(time * 8 + side) * 0.1];
    case 'curious':
      // Satu telinga tegak ke depan, seperti sedang menyimak.
      return [lean + (side > 0 ? 0.28 : -0.05), turn, drop + Math.sin(time * 2.2) * 0.04];
    case 'surprised':
      return [lean + 0.16, turn, drop];
    case 'worried':
    case 'panic':
      return [lean - 0.12, turn, drop + Math.sin(time * 24 + side) * 0.05];
    case 'angry':
      return [lean - 0.38, turn, drop + Math.sin(time * 12) * 0.03];
    case 'sad':
      return [lean - 0.1, turn * 0.3, drop + Math.sin(time * 1.1 + side) * 0.05];
    case 'dizzy':
      return [Math.sin(time * 4 + side) * 0.2, turn, Math.cos(time * 4 + side) * 0.16];
    default:
      return listening;
  }
}

type Parts = {
  group: THREE.Group;
  body: THREE.Group;
  head: THREE.Group;
  tail: THREE.Object3D[];
  ears: THREE.Object3D[];
  /** Perlengkapan yang menempel di dada, misalnya lonceng dan syal. */
  extras: THREE.Object3D[];
  build: Build;
  nature: Nature;
  /** Pinggul, supaya pinggangnya tidak terbuka saat dadanya menekuk. */
  pelvis: THREE.Object3D;
  thigh: () => THREE.Object3D;
  shin: () => THREE.Object3D;
  foot: () => THREE.Object3D;
  upper: () => THREE.Object3D;
  lower: () => THREE.Object3D;
  arms: (-1 | 1)[];
  /** Barang di tangan kiri, ditaruh di lantai selama bekerja. */
  held?: THREE.Object3D;
};

/** Sendi setinggi `y`. Isinya tetap memakai koordinat badan, jadi letaknya tidak perlu dihitung ulang. */
function joint(name: string, x: number, y: number, z: number, children: THREE.Object3D[]) {
  const pivot = named(new THREE.Group(), name);
  const inside = new THREE.Group();
  pivot.position.set(x, y, z);
  inside.position.set(-x, -y, -z);
  inside.add(...children);
  pivot.add(inside);
  return pivot;
}

/** Laptop kecil di pangkuan, sedikit serong supaya layarnya terlihat. */
function createLaptop() {
  const laptop = named(new THREE.Group(), 'laptop');
  const [shell, line] = ['#d5d8e0', '#3a3d46'];
  const base = drawn(new THREE.BoxGeometry(0.5, 0.03, 0.32), shell, line, 0.008);
  const keys = new THREE.Mesh(new THREE.BoxGeometry(0.42, 0.006, 0.2), plain('#4a4e5a'));
  keys.position.set(0, 0.018, -0.03);
  const lid = new THREE.Group();
  lid.position.set(0, 0.01, 0.16);
  lid.rotation.x = 0.32;
  const cover = drawn(new THREE.BoxGeometry(0.5, 0.3, 0.02), shell, line, 0.008);
  cover.position.y = 0.15;
  const screen = new THREE.Mesh(
    new THREE.BoxGeometry(0.44, 0.24, 0.004),
    new THREE.MeshBasicMaterial({ color: '#8fd0ff', toneMapped: false }),
  );
  screen.position.set(0, 0.155, -0.012);
  const mark = new THREE.Mesh(
    new THREE.CylinderGeometry(0.035, 0.035, 0.006, 20),
    new THREE.MeshBasicMaterial({ color: '#ff9f6b', toneMapped: false }),
  );
  mark.rotation.x = Math.PI / 2;
  mark.position.set(0, 0.16, 0.012);
  lid.add(cover, screen, mark);
  laptop.add(base, keys, lid);
  laptop.scale.setScalar(0);
  return laptop;
}

/** Rangka lengkap: pinggul, dada, leher, ekor, dua kaki, dan lengan. */
export function createRig(parts: Parts) {
  const { group, body, head, tail, ears, extras, build, nature } = parts;
  const pelvis = named(parts.pelvis, 'pelvis');
  // Telinga kiri selalu lebih dulu, dan hadap awalnya sudah menyamping.
  const hearing = ears.map((ear, index) => ({
    ear,
    side: index === 0 ? -1 : 1,
    rest: ear.rotation.y,
  }));
  const legs = ([-1, 1] as const).map((side) => ({
    side,
    thigh: named(parts.thigh(), `thigh${side}`),
    shin: named(parts.shin(), `shin${side}`),
    foot: named(parts.foot(), `foot${side}`),
  }));
  const arms = parts.arms.map((side) => ({
    side,
    upper: named(parts.upper(), `upper${side}`),
    lower: named(parts.lower(), `lower${side}`),
    hand: new THREE.Vector3(
      side * (build.shoulder[0] + nature.sit[0] * build.arm),
      build.shoulder[1] + nature.sit[1] * build.arm,
      build.shoulder[2] + nature.sit[2] * build.arm,
    ),
  }));
  const neck = joint('neck', 0, build.neck, 0, [head]);
  const limbs = arms.flatMap(({ upper, lower }) => [upper, lower]);
  const chest = joint('chest', 0, build.waist, 0, [body, neck, ...extras, ...limbs]);
  const wag = joint('wag', 0.3, 0.14, -0.22, tail);
  const trunk = named(new THREE.Group(), 'trunk');
  trunk.add(pelvis, chest, wag);
  const laptop = createLaptop();
  const held = parts.held && named(parts.held, 'held');
  if (held) group.add(held);
  group.add(trunk, laptop, ...legs.flatMap(({ thigh, shin, foot }) => [thigh, shin, foot]));

  const pose = (frame: Frame, { sip, lift: raise } = { sip: 0, lift: 0 }) => {
    const { stand, step, walk, poke, time, look, emotion, air, land, swing } = frame;
    const up = ease(stand);
    const squat = crouch(land) * up * nature.squat;
    // Barangnya ditaruh dulu di paruh pertama, baru kedua tangannya mengetik.
    const phase = frame.work * (1 - up);
    const put = nature.hold ? ease(Math.min(1, phase * 2)) : 0;
    const work = ease(nature.hold ? Math.max(0, phase * 2 - 1) : phase);
    const pace = Math.abs(walk) * up;
    const rising = 4 * up * (1 - up);
    const turn = 2 * Math.PI * step;
    const asleep = emotion === 'sleep' ? 1 : 0;
    // Berat badan berpindah ke kaki yang menapak, dan paling tinggi saat kakinya lurus.
    const sway = -Math.sin(turn - 0.3) * 0.03 * pace * nature.sway;
    const leap = nature.hops ? gait(step % 1).up * 0.17 * pace : 0;
    const bob = -Math.cos(2 * turn - 0.6) * 0.016 * pace * nature.bounce + leap;
    const lift = build.lift * up - 0.03 * pace + bob - squat * 0.15;
    const twist = nature.hops ? 0 : Math.sin(turn) * pace;
    const idle = Math.sin(time * 0.9) * (1 - pace) * (1 - asleep * 0.7);
    trunk.position.set(sway, lift, 0);
    trunk.rotation.set(
      rising * 0.14 + nature.lean * pace,
      twist * 0.13,
      sway * 1.4 + nature.tilt * up,
    );
    // Dada berputar melawan pinggul, dan sedikit menoleh mengikuti kursor.
    const glance = look.x * (1 - asleep) * (1 - pace);
    chest.rotation.set(
      rising * 0.16 +
        pace * 0.08 +
        asleep * 0.07 +
        squat * 0.2 +
        work * 0.1 +
        nature.lounge * (1 - up) * (1 - work) -
        Math.cos(2 * turn) * 0.025 * pace,
      -twist * 0.3 + glance * 0.14,
      -sway * 2.6 + idle * 0.028,
    );
    // Leher menahan kepala tetap tenang, lalu mengangguk pelan di setiap langkah.
    neck.rotation.set(
      -rising * 0.18 -
        nature.lean * pace * 0.7 -
        nature.lounge * (1 - up) * (1 - work) * 0.8 -
        squat * 0.12 +
        Math.cos(2 * turn - 0.8) * 0.05 * pace +
        look.y * 0.08 * (1 - asleep),
      twist * 0.15 + glance * 0.12,
      sway * 1.6 - idle * 0.05 - nature.tilt * up,
    );
    wag.rotation.set(0, twist * 0.22, -sway * 3 - swing * 0.8);
    for (const { ear, side, rest } of hearing) {
      const [lean, aside, drop] = earMotion(emotion, side, time, look);
      // Telinga menyusul sesaat setelah kepalanya naik turun.
      ear.rotation.x = lean - Math.cos(2 * turn - 1.2) * 0.2 * pace;
      ear.rotation.y = rest + aside;
      ear.rotation.z -= side * (drop + Math.cos(2 * turn - 1.6) * 0.07 * pace);
    }
    const slim = mix(1, 0.9, up);
    body.scale.x *= slim;
    body.scale.z *= slim;
    pelvis.scale.set(slim, 1, slim);
    group.position.y = Math.sin(poke * Math.PI) * 0.22;
    group.scale.setScalar(mix(1, STANDING, up));
    dangle(group, swing);
    const [, keysY, keysZ] = build.shoulder;
    laptop.position.set(0.04, keysY - 1.3 * build.arm - 0.12, keysZ + 1.25 * build.arm + 0.06);
    laptop.rotation.y = -0.5;
    laptop.scale.setScalar(work);

    for (const { side, thigh, shin, foot } of legs) {
      const { along, up: raised, pitch } = gait((step + (side > 0 && !nature.hops ? 0.5 : 0)) % 1);
      const hip: Point = [
        side * mix(build.hip[0], build.stance, up) + sway,
        build.hip[1] + lift,
        mix(build.hip[2], 0, up) - side * twist * 0.02,
      ];
      // Di udara kakinya mengayuh pelan, dan sedikit tertinggal dari ayunan badannya.
      const kick = Math.sin(time * 7 + side * 1.6) * nature.air.kick;
      const seated: Point = [side * build.foot[0], build.foot[1], build.foot[2]];
      const planted: Point = [
        side * build.stance - swing * 0.22 * air,
        build.foot[1] +
          raised * 0.56 * build.leg * pace +
          leap +
          (0.05 + kick * 0.03 + nature.air.tuck * 0.16) * air,
        0.03 +
          along * 2 * build.leg * nature.reach * pace +
          (kick * 0.13 + nature.air.tuck * 0.08) * air,
      ];
      const target = blend(seated, planted, up);
      target[1] += rising * 0.03;
      const pole = blend([side * 0.9, 0.7, 0.2], [side * 0.12, 0, 1], up);
      const { start, middle, end } = bend(hip, target, build.leg, pole);
      aim(thigh, start, middle);
      aim(shin, middle, end);
      foot.position.copy(end);
      // Saat duduk, ujung kakinya bergoyang kalau senang atau bosan.
      const restless = emotion === 'happy' || emotion === 'bored' ? 1 - up : 0;
      const tap = Math.max(0, Math.sin(time * 5 + side)) * -0.35 * restless;
      foot.rotation.set(pitch * pace + tap, side * mix(build.splay, 0.1, up), 0);
    }
    for (const { side, upper, lower, hand } of arms) {
      const sweep = -Math.cos(turn + (side > 0 ? Math.PI : 0)) * pace * nature.swing;
      // Tangan yang bersedekap atau berkacak pinggang dilepas saat berjalan.
      const loose = pace * Math.min(1, nature.swing * 1.6);
      const stand = blend(nature.stand, LOOSE, loose);
      const goal = blend(nature.sit, stand, up).map(
        (value, axis) => build.shoulder[axis]! + value * build.arm,
      ) as Point;
      goal[1] += Math.abs(sweep) * 0.05 + Math.sin(time * 1.7) * 0.008;
      goal[2] += sweep * build.arm * 1.5;
      const reach = (wanted: Point, share: number) =>
        wanted.forEach((value, axis) => {
          goal[axis] = mix(goal[axis]!, build.shoulder[axis]! + value * build.arm, share);
        });
      const hold = side < 0 ? nature.hold : undefined;
      const wanted = gesture(nature, emotion, side, time);
      if (hold) {
        reach(hold.hand, 1);
        goal[1] += raise * 0.55 + Math.sin(time * 1.7) * 0.008;
        goal[2] += sweep * 0.05;
        reach(hold.sip, sip);
        // Menaruh dan mengambilnya sambil memegang tangkainya.
        [-hold.floor[0], hold.floor[1], hold.floor[2]].forEach((value, axis) => {
          goal[axis] = mix(goal[axis]!, value, put);
        });
      } else if (wanted) {
        reach(wanted, (emotion === 'calm' ? waving(time) : 1) * (1 - pace * 0.75));
      }
      const { hand: free, other, shake, pace: beat } = nature.air;
      const flail = shaken(side > 0 ? free : other, shake, time * beat + side * 1.4);
      if (!hold) reach(flail, Math.max(air * 0.85, Math.min(0.6, squat * 0.5)));
      reach(tapping(nature, side, time), work);
      hand.lerp(new THREE.Vector3(side * goal[0], goal[1], goal[2]), 0.35);
      const [x, y, z] = build.shoulder;
      const elbow: Point = [side, -0.3, -0.8];
      const { start, middle, end } = bend([side * x, y, z], hand.toArray(), build.arm, elbow);
      aim(upper, start, middle);
      aim(lower, middle, end);
      if (hold && held) {
        trunk.updateMatrix();
        chest.updateMatrix();
        held.position
          .copy(end)
          .add(new THREE.Vector3(...hold.grip))
          .sub(chest.position)
          .applyMatrix4(chest.matrix)
          .applyMatrix4(trunk.matrix)
          .lerp(new THREE.Vector3(...hold.floor), put * put);
        // Selalu tegak, dan baru miring saat diminum.
        held.rotation.set(-0.25 * sip, 0, -0.35 * sip);
      }
    }
  };
  return { pose, speed: walkSpeed(build, nature), cadence: nature.cadence };
}

/** Ruas tulang yang menggantung dari titik asalnya. */
export function bone(length: number, radius: number) {
  const geometry = new THREE.CapsuleGeometry(radius, length, 10, 22);
  geometry.translate(0, -length / 2, 0);
  return geometry;
}
