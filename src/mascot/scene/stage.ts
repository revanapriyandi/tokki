import * as THREE from 'three';
import { createBoss } from './boss';
import { createCat } from './cat';
import { createMeme } from './meme';
import { createParticles } from './particles';
import { createRabbit } from './rabbit';
import { createSticker } from './sticker';
import type { Character, Frame } from './types';

/** Laju gambar mengikuti kebutuhan, karena maskot bisa ada di layar seharian. */
const FRAMES_PER_SECOND = { moving: 30, resting: 15, asleep: 8 };
const POKE_SECONDS = 0.6;

export type Look = { kind: string; coat: string; image: string | null };
export type State = Omit<Frame, 'time' | 'poke'>;

/** Panggung 3D untuk satu maskot, dipakai di desktop dan di pratinjau Pengaturan. */
export class Stage {
  readonly state: State = {
    look: { x: 0, y: 0 },
    mood: 'calm',
    emotion: 'calm',
    walk: 0,
    levels: [0, 0],
  };

  private readonly renderer: THREE.WebGLRenderer;
  private readonly scene = new THREE.Scene();
  private readonly actor = new THREE.Group();
  private readonly camera = new THREE.PerspectiveCamera(26, 1, 0.1, 30);
  private readonly eased = { x: 0, y: 0 };
  private readonly started = performance.now();
  private character: Character | null = null;
  private poked = -Infinity;
  private timer = 0;
  private request = 0;
  private turn = 0;
  private facing = 0;
  private spin = 0;
  private readonly particles = createParticles();

  constructor(canvas: HTMLCanvasElement) {
    this.renderer = new THREE.WebGLRenderer({
      canvas,
      alpha: true,
      antialias: true,
      powerPreference: 'low-power',
    });
    this.renderer.toneMapping = THREE.NeutralToneMapping;
    this.renderer.toneMappingExposure = 1;
    this.renderer.setPixelRatio(Math.min(2, devicePixelRatio));
    this.camera.position.set(0, 1.25, 5.6);
    this.camera.lookAt(0, 0.96, 0);
    this.scene.add(new THREE.HemisphereLight('#ffffff', '#c9c4cc', 2.1));
    this.light('#fff4e2', 2.6, [2, 3.5, 4]);
    // Cahaya tepi memisahkan bulu gelap dari wallpaper gelap.
    this.light('#b7c4ff', 3.2, [-3, 2.5, -3]);
    this.light('#ffcfe0', 2.6, [3, 2, -3]);
    this.scene.add(shadow(), this.actor, this.particles.group);
  }

  private light(color: string, intensity: number, position: [number, number, number]) {
    const light = new THREE.DirectionalLight(color, intensity);
    light.position.set(...position);
    this.scene.add(light);
  }

  async dress({ kind, coat, image }: Look) {
    const turn = ++this.turn;
    const next =
      kind === 'image' && image
        ? await createSticker(image)
        : kind === 'rabbit'
          ? createRabbit(coat)
          : kind === 'cute' || kind === 'cool'
            ? createCat(coat, kind)
            : kind === 'meme'
              ? createMeme()
              : createBoss(coat);
    // Pilihan yang lebih baru sudah datang saat gambar ini masih dimuat.
    if (turn !== this.turn) return release(next.group);
    if (this.character) {
      this.actor.remove(this.character.group);
      release(this.character.group);
    }
    this.character = next;
    this.actor.scale.setScalar(next.fit);
    this.actor.add(next.group);
    this.draw();
  }

  resize(width: number, height: number) {
    if (width === 0 || height === 0) return;
    this.renderer.setSize(width, height, false);
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
    this.draw();
  }

  /** Putaran dari pengguna di pratinjau. */
  rotate(angle: number) {
    this.spin += angle;
    this.draw();
  }

  poke() {
    this.poked = performance.now();
  }

  /** Tanpa animasi, maskot tetap digambar setiap kali keadaannya berubah. */
  start(animate: boolean) {
    this.stop();
    const loop = () => {
      this.draw();
      this.timer = window.setTimeout(
        () => {
          this.request = requestAnimationFrame(loop);
        },
        1000 / this.pace() - 6,
      );
    };
    if (animate) loop();
    else this.draw();
  }

  private stop() {
    clearTimeout(this.timer);
    cancelAnimationFrame(this.request);
  }

  private pace() {
    const { walk, look, emotion } = this.state;
    const turning = Math.abs(look.x - this.eased.x) + Math.abs(look.y - this.eased.y) > 0.06;
    if (walk !== 0 || turning || performance.now() - this.poked < 2000)
      return FRAMES_PER_SECOND.moving;
    return emotion === 'sleep' ? FRAMES_PER_SECOND.asleep : FRAMES_PER_SECOND.resting;
  }

  private draw() {
    const time = performance.now();
    if (!this.character) return;
    this.eased.x += (this.state.look.x - this.eased.x) * 0.14;
    this.eased.y += (this.state.look.y - this.eased.y) * 0.14;
    const poke = Math.max(0, 1 - (time - this.poked) / 1000 / POKE_SECONDS);
    this.character.update({
      ...this.state,
      look: this.eased,
      time: (time - this.started) / 1000,
      poke,
    });
    // Menoleh ke arah jalan, tetapi wajahnya tetap terlihat.
    this.facing += (this.state.walk * 0.95 - this.facing) * 0.16;
    this.character.group.rotation.y = this.spin + this.facing;
    this.particles.update(this.state.emotion, (time - this.started) / 1000);
    this.renderer.render(this.scene, this.camera);
  }

  dispose() {
    this.stop();
    this.turn++;
    release(this.scene);
    this.renderer.dispose();
    // Tanpa ini, memori GPU baru dilepas saat pembersihan berikutnya.
    this.renderer.forceContextLoss();
  }
}

function shadow() {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 128;
  const context = canvas.getContext('2d')!;
  const gradient = context.createRadialGradient(64, 64, 4, 64, 64, 62);
  gradient.addColorStop(0, 'rgba(0,0,0,0.42)');
  gradient.addColorStop(1, 'rgba(0,0,0,0)');
  context.fillStyle = gradient;
  context.fillRect(0, 0, 128, 128);
  const material = new THREE.MeshBasicMaterial({
    map: new THREE.CanvasTexture(canvas),
    transparent: true,
    depthWrite: false,
  });
  const mesh = new THREE.Mesh(new THREE.PlaneGeometry(2.1, 1.5), material);
  mesh.rotation.x = -Math.PI / 2;
  return mesh;
}

function release(root: THREE.Object3D) {
  root.traverse((object) => {
    if (!(object instanceof THREE.Mesh)) return;
    object.geometry.dispose();
    for (const material of [object.material].flat()) {
      (material as THREE.MeshBasicMaterial).map?.dispose();
      material.dispose();
    }
  });
}
