import { useText } from '@/i18n';
import { nth, sceneOf } from '@/lib/motion';
import type { Measure, Summary } from '@/lib/types';

export function TotalsRow({ summary, measure }: { summary: Summary; measure: Measure }) {
  const { t, f } = useText();
  const { totals } = summary;
  const scene = sceneOf(summary, measure);
  // Hari sebelum log pertama tidak ikut membagi rata-rata.
  const first = summary.buckets.findIndex(({ tools }) => Object.keys(tools).length > 0);
  const days = summary.hourly ? 1 : summary.buckets.length - Math.max(0, first);
  const priced = totals.tokens - totals.unpricedTokens;
  const items =
    measure === 'tokens'
      ? [
          [t('totals.requests'), f.number(totals.requests)],
          [t('totals.cached'), f.compact(totals.cacheRead)],
          [t('totals.uncached'), f.compact(totals.input)],
          [t('totals.output'), f.compact(totals.output)],
          [t('totals.savings'), f.money(totals.savings)],
        ]
      : [
          [t('totals.perDay'), f.money(totals.cost / days)],
          [t('totals.perSession'), f.money(totals.cost / Math.max(1, summary.sessions))],
          [t('totals.perMillion'), priced > 0 ? f.money((totals.cost / priced) * 1e6) : '–'],
          [t('totals.savings'), f.money(totals.savings)],
        ];

  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">{t('totals.title')}</h2>
      <dl className="grid grid-cols-[repeat(auto-fit,minmax(130px,1fr))] gap-x-6 gap-y-5">
        {items.map(([label, value], index) => (
          <div key={`${scene}/${label}`} className="rise" style={nth(index)}>
            <dt className="text-muted">{label}</dt>
            <dd className="mt-0.5 text-xl font-medium">{value}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
