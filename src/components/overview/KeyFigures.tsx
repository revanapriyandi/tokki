import { area, curveMonotoneX, line } from 'd3-shape';
import { ArrowDownRight, ArrowUpRight } from 'lucide-react';
import { useText } from '@/i18n';
import { nth } from '@/lib/motion';
import { cacheRatio } from '@/lib/overview';
import type { Summary, Totals } from '@/lib/types';
import { COMPARABLE } from '../usage/Headline';
import { Card } from './Card';

/** Perubahan yang akan tertulis 0 tidak ditampilkan. */
const LEAST = 0.0005;

type Figure = {
  name: string;
  value: string;
  note: string;
  change: { up: boolean; text: string } | null;
  /** Naiknya selalu kabar baik, jadi boleh diberi warna. */
  isBetterHigher?: boolean;
  series: number[];
};

/** Empat angka utama dengan perubahannya dan garis kecil sepanjang rentang. */
export function KeyFigures({ summary }: { summary: Summary }) {
  const { t, f } = useText();
  const { totals: now, previous: before, buckets } = summary;
  const series = (pick: (totals: Totals) => number) =>
    buckets.map((bucket) =>
      Object.values(bucket.tools).reduce((sum, totals) => sum + pick(totals), 0),
    );
  const change = (key: 'tokens' | 'cost' | 'requests') => {
    const share = now[key] / before[key] - 1;
    const usable = before[key] > 0 && now[key] < before[key] * COMPARABLE;
    return usable && Math.abs(share) >= LEAST
      ? { up: share >= 0, text: f.percent(Math.abs(share)) }
      : null;
  };
  // Hari sebelum log pertama tidak ikut membagi rata-rata.
  const first = buckets.findIndex((bucket) => Object.keys(bucket.tools).length > 0);
  const days = summary.hourly ? 1 : Math.max(1, buckets.length - Math.max(0, first));
  const cached = cacheRatio(now);
  const gap = cached - cacheRatio(before);
  const [read, prompt] = [
    series((one) => one.cacheRead),
    series((one) => one.input + one.cacheRead + one.cacheWrite),
  ];

  const figures: Figure[] = [
    {
      name: t('breakdown.tokens'),
      value: f.compact(now.tokens),
      note: before.tokens > 0 ? t('overview.before', { value: f.compact(before.tokens) }) : '',
      change: change('tokens'),
      series: series((one) => one.tokens),
    },
    {
      name: t('overview.cost'),
      value: f.money(now.cost),
      note: t('overview.perDay', { value: f.money(now.cost / days) }),
      change: change('cost'),
      series: series((one) => one.cost),
    },
    {
      name: t('overview.cache'),
      value: f.percent(cached),
      note: t('overview.saved', { value: f.money(now.savings) }),
      change:
        before.tokens > 0 && Math.abs(gap) >= LEAST
          ? {
              up: gap >= 0,
              text: t('overview.points', { value: f.percent(Math.abs(gap)).replace('%', '') }),
            }
          : null,
      // Selisih yang kecil bukan kabar baik maupun buruk.
      isBetterHigher: Math.abs(gap) >= 0.01,
      series: read.map((tokens, index) => tokens / Math.max(1, prompt[index]!)),
    },
    {
      name: t('totals.requests'),
      value: f.number(now.requests),
      note: t('usage.sessions', { count: f.number(summary.sessions) }),
      change: change('requests'),
      series: series((one) => one.requests),
    },
  ];

  return (
    <Card className="grid grid-cols-4 divide-x overflow-hidden">
      {figures.map((figure, index) => (
        <div key={figure.name} className="rise relative h-25 px-4 pt-3.5" style={nth(index)}>
          <Spark values={figure.series} />
          <div className="flex items-center justify-between text-xs">
            <h2 className="text-muted">{figure.name}</h2>
            {figure.change && <Change {...figure} change={figure.change} />}
          </div>
          <p className="relative mt-1 text-[22px] leading-7 font-semibold tabular-nums">
            {figure.value}
          </p>
          <p className="relative mt-1 w-[54%] truncate text-xs text-muted">{figure.note}</p>
        </div>
      ))}
    </Card>
  );
}

type ChangeProps = { change: NonNullable<Figure['change']>; isBetterHigher?: boolean };

function Change({ change, isBetterHigher }: ChangeProps) {
  const Icon = change.up ? ArrowUpRight : ArrowDownRight;
  const color = !isBetterHigher ? 'text-muted' : change.up ? 'text-good' : 'text-warn';
  return (
    <span className={`flex items-center gap-0.5 font-medium tabular-nums ${color}`}>
      <Icon aria-hidden className="size-3.5" />
      <span className="sr-only">{change.up ? '+' : '-'}</span>
      {change.text}
    </span>
  );
}

function Spark({ values }: { values: number[] }) {
  const most = Math.max(...values, 0);
  if (most <= 0 || values.length < 2) return null;
  const x = (_: number, index: number) => (index / (values.length - 1)) * 100;
  const y = (value: number) => 41 - (value / most) * 40;
  return (
    <svg
      aria-hidden
      viewBox="0 0 100 42"
      preserveAspectRatio="none"
      className="wipe absolute right-4 bottom-4 h-10.5 w-[38%]"
    >
      <path
        d={area<number>(x, 42, y).curve(curveMonotoneX)(values) ?? ''}
        fill="var(--ink)"
        opacity={0.05}
      />
      <path
        d={line<number>(x, y).curve(curveMonotoneX)(values) ?? ''}
        fill="none"
        stroke="var(--ink)"
        strokeWidth={1.25}
        opacity={0.6}
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  );
}
