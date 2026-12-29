import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { api } from '@/lib/api';

/** Sepadan dengan `LIVE_MS` di `live.rs`. */
const LIVE_MS = 10 * 60_000;

/** Alat yang baru saja bekerja menurut lognya. Yang terakhir bekerja ada di depan. */
export function useLiveTools() {
  const { data } = useLive(api.liveTools, 'usage-changed');
  const now = useNow();
  return (data ?? []).filter((one) => now - one.lastUsed < LIVE_MS);
}
