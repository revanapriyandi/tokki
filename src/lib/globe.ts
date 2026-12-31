/**
 * Titik di bola Ringkasan. Tokki tidak mengenal lokasi, jadi letaknya tidak berarti: satu gugus adalah
 * satu alat, dan jumlah titiknya sebanding dengan tokennya. Hitungannya sama dengan `overview/globe.rs`.
 */

const DOTS = 300;
/** Proyek terbesar tiap alat yang mendapat kelompok titiknya sendiri. */
const PROJECTS = 24;
const GOLDEN = 2.399963;
/** Lintang pusat gugus dan kemiringan bolanya ke arah pengamat, dalam radian. */
export const LATITUDE = 0.72;
const TILT = 0.34;
/** Jarak bujur antargugus terbesar. */
const APART = 1.4;
const TURN = 2 * Math.PI;

/** `order` adalah urutan proyeknya di dalam alat itu. */
export type Dot = {
  slice: number;
  order: number;
  latitude: number;
  longitude: number;
  size: number;
};

/** Acak yang selalu sama untuk masukan yang sama, 0 sampai 1. */
const noise = (seed: number) => Math.abs((Math.sin(seed * 12.9898) * 43758.547) % 1);

export const apart = (count: number) => Math.min(TURN / Math.max(1, count), APART);

/** `slices` berisi token tiap proyek milik tiap alat, terbesar dulu. */
export function dots(slices: number[][]): Dot[] {
  const total = Math.max(
    1,
    slices.flat().reduce((sum, tokens) => sum + tokens, 0),
  );
  return slices.flatMap((projects, slice) => {
    const shown = projects.slice(0, PROJECTS);
    return shown.flatMap((tokens, order) => {
      const share = tokens / total;
      const count = Math.max(1, Math.round(share * DOTS));
      // Proyek terbesar di tengah, yang lain mengelilinginya.
      const away = 0.34 * Math.sqrt(order / shown.length);
      const turn = order * GOLDEN + slice;
      const spread = 0.07 + 0.36 * Math.sqrt(share);
      return Array.from({ length: count }, (_, index) => {
        const seed = slice * 7919 + order * 613 + index * 3 + 1;
        const far = spread * Math.sqrt((index + 0.5) / count) * (0.6 + 0.8 * noise(seed));
        const angle = index * GOLDEN + noise(seed + 1);
        const side = away * Math.cos(turn) + far * Math.cos(angle);
        return {
          slice,
          order,
          latitude: LATITUDE + away * Math.sin(turn) + far * Math.sin(angle),
          // Garis bujur merapat ke arah kutub, jadi lebarnya dikembalikan.
          longitude: slice * apart(slices.length) + side / Math.cos(LATITUDE),
          size: 1.2 + 3 * noise(seed + 2) ** 3,
        };
      });
    });
  });
}

/** Jaring titik tipis yang memperlihatkan bentuk dan putarannya. */
export const GRID = Array.from({ length: 29 }, (_, row) => (row - 9) * 0.075).flatMap(
  (latitude) => {
    const count = Math.max(1, Math.round(Math.cos(latitude) * 84));
    return Array.from({ length: count }, (_, column) => ({
      latitude,
      longitude: (column * TURN) / count,
    }));
  },
);

/** Letak di layar dari -1 sampai 1, dan kedalamannya: positif berarti menghadap pengamat. */
export function project(latitude: number, longitude: number) {
  const up = Math.sin(latitude);
  const flat = Math.cos(latitude);
  const z = flat * Math.cos(longitude);
  return {
    x: flat * Math.sin(longitude),
    y: up * Math.cos(TILT) - z * Math.sin(TILT),
    z: up * Math.sin(TILT) + z * Math.cos(TILT),
  };
}

/** Putaran terdekat dari `now` yang menampilkan bujur `goal` di tengah. */
export const nearestTurn = (now: number, goal: number) =>
  goal + Math.round((now - goal) / TURN) * TURN;
