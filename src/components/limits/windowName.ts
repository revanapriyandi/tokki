import type { Key, Translate } from '@/i18n';
import type { Limit } from '@/lib/types';

const NAMED = new Set([
  'five_hour',
  'seven_day',
  'seven_day_opus',
  'seven_day_sonnet',
  'mcp',
  'credit',
  'premium',
]);

export function windowName(t: Translate, limit: Limit) {
  if (NAMED.has(limit.window)) return t(`window.${limit.window}` as Key);
  // Antigravity membagi jatah per model, jadi namanya sudah nama model.
  if (limit.minutes <= 0) return limit.window;
  return limit.minutes >= 1440
    ? t('window.days', { count: Math.round(limit.minutes / 1440) })
    : t('window.hours', { count: Math.round(limit.minutes / 60) });
}
