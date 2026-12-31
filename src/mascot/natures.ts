import natures from './natures.json';

export type Point = [number, number, number];
/** Letak tangan dari bahu dalam panjang satu ruas lengan, beserta goyangannya. */
export type Move = { hand: Point; shake: Point; pace: number; both: boolean };

/** Watak satu maskot. Berkasnya juga dibaca `src-tauri/src/native/mascot/nature.rs`. */
export type Nature = {
  /** Langkah lengkap tiap detik, dan panjang langkah dibanding panjang kakinya. */
  cadence: number;
  reach: number;
  sway: number;
  bounce: number;
  swing: number;
  /** Kedua kaki melompat bersama, seperti kelinci. */
  hops: boolean;
  /** Condong badan saat berjalan dan saat duduk, dan miringnya saat berdiri. */
  lean: number;
  lounge: number;
  tilt: number;
  sit: Point;
  stand: Point;
  /** Kebiasaan yang sesekali dilakukan saat santai. */
  idle: Move;
  cheer: Move;
  typing: { pace: number; high: number };
  air: { hand: Point; other: Point; shake: Point; pace: number; kick: number; tuck: number };
  /** Barang di tangan kirinya: letak tangan, saat diminum, letak barang dari tangan, dan tempatnya di lantai. */
  hold?: { hand: Point; sip: Point; grip: Point; floor: Point };
  /** Sedalam apa ia menekuk lutut saat mendarat. */
  squat: number;
  habit: {
    pause: [number, number];
    distance: [number, number];
    climb: number;
    stroll: number;
    bored: number;
    /** Jeda antara dua sapaan, dalam menit. */
    chatty: [number, number];
    pokes: number;
    pet: number;
    dizzy: number;
  };
};

const all = natures as unknown as Record<string, Nature>;

/** Gambar pengguna tidak punya watak sendiri, jadi memakai kebiasaan si imut. */
export const natureOf = (kind: string) => all[kind] ?? all.cute!;
