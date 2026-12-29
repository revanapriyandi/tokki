import type { CSSProperties } from 'react';
import type { Measure, Summary } from './types';

/** Urutan masuk sebuah elemen. Elemen berikutnya menyusul sesaat kemudian, seperti adegan yang disusun. */
export const nth = (index: number) => ({ '--i': index }) as CSSProperties;

/**
 * Berubah saat isi yang ditampilkan berganti, tetapi tidak saat angkanya sekadar bertambah.
 * Dipakai sebagai `key`, jadi pembaruan latar tidak memutar ulang animasinya.
 */
export const sceneOf = (summary: Summary, measure: Measure) =>
  [
    measure,
    summary.buckets[0]?.start,
    summary.buckets.length,
    summary.tools.map((group) => group.tool).join(),
    summary.projects.length === 1 && summary.projects[0]?.name,
  ].join('|');
