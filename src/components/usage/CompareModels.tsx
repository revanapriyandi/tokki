import { useCallback, useState } from 'react';
import { ListSkeleton } from '@/components/ui/Loading';
import { Picker } from '@/components/ui/Picker';
import { matches, SearchField } from '@/components/ui/SearchField';
import { Segmented } from '@/components/ui/Segmented';
import { useLive } from '@/hooks/useLive';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { normalizeModel } from '@/lib/compare';
import type { Filter, Summary } from '@/lib/types';

const VISIBLE = 8;
const ALL = '*';
const SHARES = ['25', '50', '75', '100'] as const;
type Share = (typeof SHARES)[number];

type Props = { summary: Summary; filter: Filter };

/** Biaya bila pemakaian yang sama dikerjakan model lain. Hanya harganya yang dibandingkan. */
export function CompareModels({ summary, filter }: Props) {
  const { t } = useText();
  const [picked, setPicked] = useState<string | null>(null);
  const [share, setShare] = useState<Share>('100');
  const [query, setQuery] = useState('');
  // Bila halamannya sudah disaring menurut model, model itulah yang diganti.
  const known = picked && summary.modelOptions.includes(picked) ? picked : null;
  const source = filter.model ?? known;
  const load = useCallback(() => api.compareModels({ ...filter, model: source }), [filter, source]);
  const { data, loading } = useLive(load, 'usage-changed');

  const current = summary.totals.cost;
  const search = query.trim();
  const rows = (data?.candidates ?? [])
    .filter((one) => !source || one.model !== normalizeModel(source))
    .filter((one) => (search ? matches(search, one.model) : one.used))
    .slice(0, VISIBLE)
    .map(({ model, cost }) => ({
      model,
      cost: current - (Number(share) / 100) * (data!.actual - cost),
    }));
  const most = Math.max(current, ...rows.map((row) => row.cost), 1e-9);

  return (
    <section>
      <h2 className="text-[15px] font-semibold">{t('compare.title')}</h2>
      <p className="mt-0.5 mb-3.5 max-w-[110ch] text-pretty text-muted">{t('compare.hint')}</p>
      <div className="mb-4 flex items-center gap-4">
        <span className="flex items-center gap-2.5">
          {t('compare.replace')}
          {filter.model ? (
            <strong className="font-medium">{filter.model}</strong>
          ) : (
            <Picker
              label={t('compare.replace')}
              value={source ?? ALL}
              onChange={(value) => setPicked(value === ALL ? null : value)}
              options={[
                { value: ALL, label: t('filter.allModels') },
                ...summary.modelOptions.map((value) => ({ value, label: value })),
              ]}
            />
          )}
        </span>
        <Segmented
          label={t('compare.share')}
          value={share}
          onChange={setShare}
          options={SHARES.map((value) => ({ value, label: `${value}%` }))}
        />
        <span className="ml-auto">
          <SearchField label={t('compare.search')} value={query} onChange={setQuery} />
        </span>
      </div>
      {loading || !data ? (
        <ListSkeleton rows={4} title={false} />
      ) : (
        <ul className="divide-y border-t">
          <Row name={t('compare.now')} cost={current} most={most} />
          {rows.map((row) => (
            <Row
              key={row.model}
              name={row.model}
              cost={row.cost}
              change={row.cost - current}
              most={most}
            />
          ))}
          {rows.length === 0 && <li className="py-2.5 text-muted">{t('compare.none')}</li>}
        </ul>
      )}
    </section>
  );
}

type RowProps = { name: string; cost: number; change?: number; most: number };

function Row({ name, cost, change, most }: RowProps) {
  const { t, f } = useText();
  const cents = change === undefined ? null : Math.round(change * 100);
  return (
    <li className="grid h-10 grid-cols-[32fr_34fr_14fr_20fr] items-center tabular-nums">
      <span className="truncate pr-4 font-medium">{name}</span>
      <span aria-hidden className="h-1.5 rounded-full bg-sunken">
        <span
          data-mark
          className="grow-x block h-full min-w-1 rounded-full"
          style={{
            width: `${Math.max(0, cost / most) * 100}%`,
            background: cents === null ? 'var(--ink)' : 'var(--activity)',
          }}
        />
      </span>
      <span className="text-right">{f.money(cost)}</span>
      <span className={`text-right ${cents !== null && cents < 0 ? 'text-good' : 'text-muted'}`}>
        {cents !== null &&
          (cents === 0
            ? t('compare.same')
            : t(cents < 0 ? 'compare.cheaper' : 'compare.dearer', {
                value: f.money(Math.abs(change!)),
              }))}
      </span>
    </li>
  );
}
