import { useText } from '@/i18n';
import type { Key } from '@/i18n';
import { nth, sceneOf } from '@/lib/motion';
import type { Filter, Measure, Summary } from '@/lib/types';

/** Lonjakan di atas ini hampir selalu berarti log periode sebelumnya tidak lengkap, bukan pemakaian yang naik. */
export const COMPARABLE = 10;

type Props = { summary: Summary; measure: Measure; filter: Filter };

export function Headline({ summary, measure, filter }: Props) {
  const { t, f } = useText();
  const scene = sceneOf(summary, measure);
  const value = summary.totals[measure];
  const before = summary.previous[measure];
  const period = filter.day ? t('usage.dayBefore') : t(`range.${filter.days}` as Key);
  const change = before > 0 && value < before * COMPARABLE ? value / before - 1 : null;

  return (
    <div>
      <h1>
        <span className="-my-1.5 block overflow-hidden py-1.5 text-[56px] leading-none font-semibold tracking-tight">
          <span key={scene} className="lift block">
            {measure === 'cost' ? f.money(value) : f.compact(value)}
          </span>
        </span>
        <span className="mt-2 block text-base">{t(`usage.${measure}`)}</span>
      </h1>
      <p key={scene} className="rise mt-1 text-muted" style={nth(2)}>
        {t('usage.sessions', { count: f.number(summary.sessions) })}
        {change !== null && (
          <>
            {' · '}
            {Math.abs(change) < 0.005
              ? t('usage.same', { period })
              : t(change > 0 ? 'usage.more' : 'usage.less', {
                  percent: f.wholePercent(Math.abs(change)),
                  period,
                })}
          </>
        )}
      </p>
      {measure === 'cost' && <p className="mt-1 text-muted">{t('usage.costNote')}</p>}
    </div>
  );
}
