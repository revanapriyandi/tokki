import { listen } from '@tauri-apps/api/event';
import { createContext, useCallback, useContext, useEffect, useRef, useState } from 'react';
import { api } from '@/lib/api';
import type { Settings } from '@/lib/types';

type Store = {
  settings: Settings;
  error: string | null;
  update: (change: Partial<Settings>) => void;
};

/** Perubahan langsung tampil, lalu disimpan berurutan supaya yang terakhir selalu menang. */
export function useSettingsStore() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [error, setError] = useState<string | null>(null);
  const current = useRef<Settings | null>(null);
  const queue = useRef(Promise.resolve());
  const pending = useRef(0);

  const load = useCallback(() => {
    api.settings().then(
      (loaded) => {
        current.current = loaded;
        setSettings(loaded);
      },
      (reason: unknown) => setError(String(reason)),
    );
  }, []);

  // Pengaturan bisa berubah dari jendela lain, yaitu jendela utama atau maskot.
  useEffect(() => {
    load();
    const subscription = listen('settings-changed', () => {
      if (pending.current === 0) load();
    });
    return () => void subscription.then((stop) => stop());
  }, [load]);

  const update = useCallback((change: Partial<Settings>) => {
    if (!current.current) return;
    const next = { ...current.current, ...change };
    current.current = next;
    setSettings(next);
    pending.current++;
    queue.current = queue.current.then(() =>
      api
        .saveSettings(next)
        .then(
          () => setError(null),
          (reason: unknown) => setError(String(reason)),
        )
        .finally(() => pending.current--),
    );
  }, []);

  return { settings, error, update };
}

export const SettingsContext = createContext<Store | null>(null);

export function useSettings() {
  const store = useContext(SettingsContext);
  if (!store) throw new Error('SettingsContext belum tersedia');
  return store;
}
