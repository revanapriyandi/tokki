import { listen } from '@tauri-apps/api/event';
import { useCallback, useEffect, useRef, useState } from 'react';

type Loader<T> = () => Promise<T>;
type Result<T> = { data: T | null; error: string | null; from: Loader<T> | null };

/**
 * Memuat data, lalu memuatnya lagi setiap kali `event` datang. Data lama tetap tampil selama menunggu.
 * `loading` hanya benar saat permintaannya berganti, jadi pembaruan latar tidak meredupkan layar.
 */
export function useLive<T>(load: Loader<T>, event?: string) {
  const [result, setResult] = useState<Result<T>>({ data: null, error: null, from: null });
  const latest = useRef(0);

  const reload = useCallback(() => {
    const turn = ++latest.current;
    const finish = (change: Partial<Result<T>>) => {
      if (turn === latest.current) setResult((before) => ({ ...before, ...change, from: load }));
    };
    load().then(
      (data) => finish({ data, error: null }),
      (error: unknown) => finish({ error: String(error) }),
    );
  }, [load]);

  useEffect(() => {
    reload();
    if (!event) return;
    const subscription = listen(event, reload);
    return () => void subscription.then((stop) => stop());
  }, [reload, event]);

  return { data: result.data, error: result.error, loading: result.from !== load, reload };
}
