import type { Group } from 'three';

export type Mood = 'calm' | 'warn' | 'critical' | 'sleep';

export type Emotion =
  | 'calm'
  | 'happy'
  | 'love'
  | 'curious'
  | 'surprised'
  | 'worried'
  | 'panic'
  | 'angry'
  | 'sad'
  | 'dizzy'
  | 'bored'
  | 'sleep';

/** Keadaan satu bingkai animasi. */
export type Frame = {
  /** Detik sejak adegan dibuat. */
  time: number;
  /** Arah pandang, -1 sampai 1. */
  look: { x: number; y: number };
  /** Keadaan limit, menentukan warna. */
  mood: Mood;
  /** Perasaan saat ini, menentukan wajah dan gerak. */
  emotion: Emotion;
  /** -1 berjalan ke kiri, 1 ke kanan, 0 diam. */
  walk: number;
  /** 0 duduk, 1 berdiri. */
  stand: number;
  /** Jumlah langkah yang sudah ditempuh. Pecahannya adalah letak di dalam satu langkah. */
  step: number;
  /** Pemakaian tertinggi dua akun aktif, 0 sampai 1. */
  levels: [number, number];
  /** 1 tepat setelah diklik, lalu turun ke 0. */
  poke: number;
  /** 0 berpijak, 1 menggantung atau jatuh. */
  air: number;
  /** 1 tepat setelah mendarat, lalu turun ke 0. */
  land: number;
  /** Ayunan seluruh badan dari tengkuknya, dalam radian. */
  swing: number;
  /** 0 santai, 1 mengetik di laptop. Hanya saat duduk. */
  work: number;
};

export type Character = {
  group: Group;
  /** Pengecilan agar seluruh tubuhnya masuk bingkai. */
  fit: number;
  /** Laju jalannya dalam satuan adegan per detik, atau kosong bila tidak berkaki. */
  speed?: number;
  /** Langkah lengkap tiap detik. */
  cadence?: number;
  update: (frame: Frame) => void;
};
