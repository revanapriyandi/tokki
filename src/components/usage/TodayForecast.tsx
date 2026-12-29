import { Sparkles } from 'lucide-react';
import { useLive } from '@/hooks/useLive';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Measure } from '@/lib/types';

/** Perkiraan total hari ini, dipelajari dari kebiasaan pengguna. Tidak tampil sebelum riwayatnya cukup. */
export function TodayForecast({ measure }: { measure: Measure }) {
  const { t, f } = useText();
  const { data } = useLive(api.forecasts, 'usage-changed');
  const forecast = measure === 'cost' ? data?.costToday : data?.tokensToday;
  if (!forecast) return null;
  const amount = measure === 'cost' ? f.money : f.compact;
  return (
    <p className="flex items-start gap-2 text-xs text-pretty text-muted" title={t('forecast.how')}>
      <Sparkles aria-hidden className="mt-0.5 size-3.5 shrink-0" />
      <span>
        {t('forecast.today', {
          expected: amount(forecast.expected),
          low: amount(forecast.low),
          high: amount(forecast.high),
        })}
      </span>
    </p>
  );
}
