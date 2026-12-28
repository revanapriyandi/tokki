import { motion } from 'motion/react';
import { useId } from 'react';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { elapsed, isCurrent, runsOutAt } from '@/lib/limits';
import type { Limit, Point } from '@/lib/types';
import { LimitTrend } from './LimitTrend';
import { windowName } from './windowName';

type Props = { limit: Limit; points: Point[]; now: number };

export function LimitMeter({ limit, points, now }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const id = useId();
  const current = isCurrent(limit, now);
  const passed = current ? elapsed(limit, now) : null;
  const ending = current ? runsOutAt(limit, now, points) : null;
  const used = f.wholePercent(limit.used / 100);
  const color =
    limit.used >= settings.criticalPercent
      ? 'bad'
      : limit.used >= settings.warnPercent
        ? 'warn'
        : 'good';

  const note = () => {
    if (!current) return t('limits.stale');
    if (limit.resetsAt === null) return limit.used > 0 ? '' : t('limits.notStarted');
    if (limit.used >= 100) return t('limits.full');
    if (ending) return t('limits.runsOut', { time: f.dateTime(ending) });
    return passed !== null && limit.used > 0 ? t('limits.enough') : '';
  };

  return (
    <div>
      <div className="flex items-baseline justify-between gap-3">
        <h4 id={id} className="font-medium">
          {windowName(t, limit)}
        </h4>
        <span className="font-medium tabular-nums">
          {current ? t('limits.used', { percent: used }) : '–'}
        </span>
      </div>
      <div
        role="meter"
        aria-labelledby={id}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={current ? Math.round(limit.used) : 0}
        aria-valuetext={current ? t('limits.used', { percent: used }) : t('limits.stale')}
        className="relative my-2 h-2 rounded-full"
        style={{ background: `color-mix(in oklab, var(--${color}-fill) 24%, var(--bg))` }}
      >
        <motion.span
          data-mark
          className="absolute inset-y-0 left-0 rounded-full"
          style={{ background: `var(--${color}-fill)` }}
          initial={{ width: 0 }}
          animate={{ width: `${current ? Math.min(100, limit.used) : 0}%` }}
          transition={{ duration: 0.5, ease: [0.22, 1, 0.36, 1] }}
        />
        {passed !== null && limit.used > 0 && (
          <span
            title={t('limits.elapsed', { percent: f.wholePercent(passed) })}
            className="absolute -inset-y-1 w-0.5 -translate-x-1/2 rounded bg-ink"
            style={{ left: `${passed * 100}%` }}
          />
        )}
      </div>
      {current && limit.resetsAt !== null && limit.minutes > 0 && points.length > 1 && (
        <LimitTrend
          limit={limit}
          points={points}
          now={now}
          color={`var(--${color}-fill)`}
          runsOut={ending}
        />
      )}
      <p className="flex flex-wrap justify-between gap-x-4 text-xs text-muted">
        <span className={ending || limit.used >= 100 ? 'font-medium text-bad' : undefined}>
          {note()}
        </span>
        {current && limit.resetsAt !== null && (
          <span>{t('limits.resets', { time: f.dateTime(limit.resetsAt) })}</span>
        )}
      </p>
    </div>
  );
}
