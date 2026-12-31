import { useText, type Key } from '@/i18n';
import type { Filter } from '@/lib/types';

/** Rentang yang sedang tampil, misalnya `30 hari` atau `Kamis, 1 Januari`. */
export function usePeriod({ day, days }: Pick<Filter, 'day' | 'days'>) {
  const { t, f } = useText();
  return day ? f.weekday(new Date(`${day}T00:00`).getTime()) : t(`range.${days}` as Key);
}
