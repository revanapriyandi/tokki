import clsx from 'clsx';
import { ChevronDown, Plus, RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { EmptyState } from '@/components/ui/EmptyState';
import { useShortList } from '@/components/ui/Expand';
import { ListSkeleton } from '@/components/ui/Loading';
import { matches, SearchField } from '@/components/ui/SearchField';
import { Segmented } from '@/components/ui/Segmented';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { toolName } from '@/lib/tools';
import type { ModelPrice, Price } from '@/lib/types';
import { Section, ToggleField } from './fields';
import { PriceEditor } from './PriceEditor';

type Filter = 'used' | 'missing' | 'custom' | 'all';
const NEW = '';
const VISIBLE = 40;
const COLUMNS = 'grid-cols-[minmax(0,1fr)_repeat(5,4.75rem)_1.5rem]';

/** Menyamakan dengan harga resmi, dan mengisi harga satu per satu. */
export function PriceSection() {
  return (
    <>
      <PriceSync />
      <PriceTable />
    </>
  );
}

function PriceSync() {
  const { t, f } = useText();
  const now = useNow();
  const { settings, update } = useSettings();
  const { data: updatedAt, reload } = useLive(api.pricesUpdatedAt, 'usage-changed');
  const [state, setState] = useState<'idle' | 'busy' | 'failed' | number>('idle');
  const refresh = () => {
    setState('busy');
    api.refreshPrices().then(
      (changed) => {
        setState(changed);
        reload();
      },
      () => setState('failed'),
    );
  };
  const status = () => {
    if (state === 'failed') return t('settings.pricesFailed');
    if (state === 0) return t('prices.same');
    if (typeof state === 'number') return t('prices.changed', { count: state });
    return updatedAt
      ? t('settings.pricesUpdated', { time: f.relative(updatedAt, now) })
      : t('settings.pricesBundled');
  };
  return (
    <Section title={t('prices.syncTitle')}>
      <div className="flex items-center justify-between gap-4">
        <p role="status" className="text-muted">
          {status()}
        </p>
        <Button variant="solid" busy={state === 'busy'} onClick={refresh}>
          {state !== 'busy' && <RefreshCw aria-hidden className="size-4" />}
          {t('prices.sync')}
        </Button>
      </div>
      <ToggleField
        label={t('prices.auto')}
        hint={t('settings.updatePricesHint')}
        checked={settings.updatePrices}
        onChange={(updatePrices) => update({ updatePrices })}
      />
    </Section>
  );
}

function PriceTable() {
  const { t } = useText();
  const { settings, update } = useSettings();
  const { data, reload } = useLive(api.priceList, 'usage-changed');
  const [filter, setFilter] = useState<Filter>('used');
  const [query, setQuery] = useState('');
  const [editing, setEditing] = useState<string | null>(null);
  const list = data ?? [];
  const isMissing = (entry: ModelPrice) =>
    entry.totals.tokens > 0 && !entry.official && !settings.prices[entry.model];
  const shows: Record<Filter, (entry: ModelPrice) => boolean> = {
    used: (entry) => entry.totals.tokens > 0,
    missing: isMissing,
    custom: (entry) => Boolean(settings.prices[entry.model]),
    all: () => true,
  };
  // Model yang sedang disunting tidak boleh hilang dari daftar.
  const found = list.filter(
    (entry) =>
      entry.model === editing || (shows[filter](entry) && matches(query.trim(), entry.model)),
  );
  const [visible, showAll] = useShortList(found, VISIBLE);

  /** Model terpakai berikutnya yang belum punya harga, supaya pengisiannya berurutan. */
  const nextAfter = (model: string) => {
    const at = list.findIndex((entry) => entry.model === model) + 1;
    return [...list.slice(at), ...list.slice(0, at)].find(
      (entry) => entry.model !== model && isMissing(entry),
    );
  };
  const save = (model: string, price: Price) => {
    const next = nextAfter(model);
    update({ prices: { ...settings.prices, [model]: price } });
    setEditing(next?.model ?? null);
    reload();
  };
  const remove = (model: string) => {
    const prices = { ...settings.prices };
    delete prices[model];
    update({ prices });
    setEditing(null);
  };
  const editor = (entry?: ModelPrice) => (
    <PriceEditor
      key={entry?.model ?? NEW}
      entry={entry}
      known={list}
      custom={entry && settings.prices[entry.model]}
      hasNext={Boolean(nextAfter(entry?.model ?? NEW))}
      onSave={save}
      onRemove={remove}
      onCancel={() => setEditing(null)}
    />
  );

  return (
    <Section title={t('prices.yours')} hint={t('prices.unit')}>
      <div className="flex flex-wrap items-center gap-3">
        <Segmented
          label={t('prices.filter')}
          value={filter}
          onChange={setFilter}
          options={(['used', 'missing', 'custom', 'all'] as const).map((value) => ({
            value,
            label: `${t(`prices.${value}`)} ${list.filter(shows[value]).length}`,
          }))}
        />
        <div className="ml-auto flex items-center gap-2">
          <SearchField label={t('prices.search')} value={query} onChange={setQuery} />
          <Button onClick={() => setEditing(NEW)}>
            <Plus aria-hidden className="size-4" />
            {t('prices.add')}
          </Button>
        </div>
      </div>
      {editing === NEW && editor()}
      {!data && <ListSkeleton rows={6} title={false} />}
      {data && found.length === 0 && (
        <EmptyState
          cat={filter === 'missing' ? 'calm' : 'curious'}
          title={t(filter === 'missing' && !query ? 'prices.done' : 'prices.none')}
          small
        />
      )}
      {found.length > 0 && (
        <div>
          <div
            aria-hidden
            className={clsx('grid gap-x-2 border-b pb-1.5 text-right text-xs text-muted', COLUMNS)}
          >
            <span />
            <span>{t('price.input')}</span>
            <span>{t('price.output')}</span>
            <span>{t('price.cacheRead')}</span>
            <span>{t('price.cacheWrite')}</span>
            <span>{t('prices.usage')}</span>
          </div>
          <ul>
            {visible.map((entry) => (
              <li key={entry.model} className="border-b">
                <PriceRow
                  entry={entry}
                  custom={settings.prices[entry.model]}
                  open={editing === entry.model}
                  onToggle={() => setEditing(editing === entry.model ? null : entry.model)}
                />
                {editing === entry.model && editor(entry)}
              </li>
            ))}
          </ul>
          {showAll}
        </div>
      )}
    </Section>
  );
}

type RowProps = { entry: ModelPrice; custom?: Price; open: boolean; onToggle: () => void };

function PriceRow({ entry, custom, open, onToggle }: RowProps) {
  const { t, f } = useText();
  const price = custom ?? entry.official;
  const [badge, color] = custom
    ? (['prices.custom', 'text-focus'] as const)
    : entry.official
      ? (['prices.official', 'text-muted'] as const)
      : (['prices.missing', 'text-warn'] as const);
  const values = price && [price.input, price.output, price.cacheRead, price.cacheWrite5m];
  return (
    <button
      type="button"
      aria-expanded={open}
      aria-label={t('prices.edit', { model: entry.model })}
      onClick={onToggle}
      className={clsx(
        'grid w-full items-center gap-x-2 rounded-md py-1.5 text-right tabular-nums transition-colors hover:bg-sunken',
        COLUMNS,
      )}
    >
      <span className="min-w-0 pl-2 text-left">
        <span className="block truncate font-medium">{entry.model}</span>
        <span className="block truncate text-xs text-muted">
          <span className={clsx('font-medium', color)}>{t(badge)}</span>{' '}
          {entry.tools.map(toolName).join(', ')}
        </span>
      </span>
      {[0, 1, 2, 3].map((index) => (
        <span key={index} className={index < 2 ? 'font-medium' : undefined}>
          {values ? f.rate(values[index]!) : '–'}
        </span>
      ))}
      <span className="text-muted">
        {entry.totals.tokens > 0 ? f.compact(entry.totals.tokens) : '–'}
      </span>
      <ChevronDown
        aria-hidden
        className={clsx('size-4 text-muted transition-transform', open && 'rotate-180')}
      />
    </button>
  );
}
