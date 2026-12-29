import { createContext, useContext } from 'react';
import { createFormatter, type Formatter } from '@/lib/format';
import type { Settings } from '@/lib/types';
import en from './en.json';
import id from './id.json';

/** Kamusnya JSON supaya dipakai bersama oleh jendela native di `src-tauri/src/native`. */
export type Key = keyof typeof id;
export type Translate = (key: Key, values?: Record<string, string | number>) => string;

const DICTIONARIES: Record<Settings['language'], Record<Key, string>> = { id, en };

export function createText(language: Settings['language']): { t: Translate; f: Formatter } {
  const dictionary = DICTIONARIES[language];
  return {
    f: createFormatter(language),
    t: (key, values = {}) =>
      dictionary[key].replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? '')),
  };
}

export const TextContext = createContext(createText('id'));
export const useText = () => useContext(TextContext);
