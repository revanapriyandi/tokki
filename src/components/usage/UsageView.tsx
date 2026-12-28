import clsx from 'clsx';
import { useCallback, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { Notice } from '@/components/ui/Notice';
import { useText } from '@/i18n';
import { isoDay } from '@/lib/format';
import type { Filter, Measure, Summary } from '@/lib/types';
import { ActivityGrid } from './ActivityGrid';
import { Breakdown, type Grouping } from './Breakdown';
import { BudgetMeter } from './BudgetMeter';
import { Headline } from './Headline';
import { Insights } from './Insights';
import { ToolList } from './ToolList';
import { TotalsRow } from './TotalsRow';
import { TypeBar } from './TypeBar';
import { UsageChart } from './UsageChart';

type Props = {
  summary: Summary;
  measure: Measure;
  filter: Filter;
  loading: boolean;
  onFilter: (change: Partial<Filter>) => void;
  onSetPrices: () => void;
};

export function UsageView({ summary, measure, filter, loading, onFilter, onSetPrices }: Props) {
  const { t, f } = useText();
  // Data lama tetap terlihat saat memuat, tetapi diredupkan bila tunggunya terasa.
  const [grouping, setGrouping] = useState<Grouping>('model');
  const openDay = useCallback((start: number) => onFilter({ day: isoDay(start) }), [onFilter]);

  if (summary.totals.tokens === 0) {
    return (
      <div className="grid justify-items-start gap-3 py-16">
        <h2 className="text-xl font-semibold">{t('usage.empty')}</h2>
        <p className="text-muted">{t('usage.emptyHint')}</p>
        {(filter.tool || filter.project || filter.day) && (
          <Button onClick={() => onFilter({ tool: null, project: null, day: null })}>
            {t('usage.clearFilters')}
          </Button>
        )}
      </div>
    );
  }

  return (
    <div
      aria-busy={loading}
      className={clsx('grid gap-10 transition-opacity delay-200', loading && 'opacity-60')}
    >
      <section className="grid gap-x-10 gap-y-8 lg:grid-cols-[minmax(270px,1fr)_minmax(0,2.3fr)]">
        <div className="grid content-start gap-7">
          <Headline summary={summary} measure={measure} filter={filter} />
          <ToolList
            summary={summary}
            measure={measure}
            selected={filter.tool}
            onSelect={(tool) => onFilter({ tool })}
          />
        </div>
        <UsageChart summary={summary} measure={measure} onOpenDay={openDay} />
      </section>
      {measure === 'cost' && summary.totals.unpricedTokens > 0 && (
        <Notice action={<Button onClick={onSetPrices}>{t('usage.setPrices')}</Button>}>
          {t('usage.unpriced', { tokens: f.compact(summary.totals.unpricedTokens) })}
        </Notice>
      )}
      <Insights summary={summary} filter={filter} onFilter={onFilter} />
      {measure === 'cost' && <BudgetMeter />}
      <TotalsRow summary={summary} measure={measure} />
      {measure === 'tokens' && <TypeBar totals={summary.totals} />}
      {!summary.hourly && <ActivityGrid summary={summary} measure={measure} />}
      <Breakdown
        summary={summary}
        measure={measure}
        filter={filter}
        grouping={grouping}
        onGrouping={setGrouping}
        onFilter={onFilter}
      />
    </div>
  );
}
