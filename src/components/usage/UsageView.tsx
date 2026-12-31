import clsx from 'clsx';
import { useCallback, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { EmptyState } from '@/components/ui/EmptyState';
import { Notice } from '@/components/ui/Notice';
import { useText } from '@/i18n';
import { isoDay } from '@/lib/format';
import type { Filter, Measure, Summary } from '@/lib/types';
import { ActivityGrid } from './ActivityGrid';
import { Breakdown, type Grouping } from './Breakdown';
import { ProjectBudgets } from './ProjectBudgets';
import { CompareModels } from './CompareModels';
import { BudgetMeter } from './BudgetMeter';
import { Headline } from './Headline';
import { Insights } from './Insights';
import { TodayForecast } from './TodayForecast';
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
      <EmptyState cat="sleep" title={t('usage.empty')} hint={t('usage.emptyHint')}>
        {(filter.tool || filter.project || filter.model || filter.day) && (
          <Button onClick={() => onFilter({ tool: null, project: null, model: null, day: null })}>
            {t('usage.clearFilters')}
          </Button>
        )}
        {filter.days < 365 && (
          <Button onClick={() => onFilter({ days: 365, day: null })}>{t('usage.widen')}</Button>
        )}
      </EmptyState>
    );
  }

  return (
    <div
      aria-busy={loading}
      className={clsx('scenes grid gap-10 transition-opacity delay-200', loading && 'opacity-60')}
    >
      <section className="grid gap-x-10 gap-y-8 grid-cols-[minmax(270px,1fr)_minmax(0,2.3fr)]">
        <div className="grid content-start gap-7">
          <Headline summary={summary} measure={measure} filter={filter} />
          {!filter.day && !filter.tool && !filter.project && !filter.model && (
            <TodayForecast measure={measure} />
          )}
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
      {measure === 'cost' && <ProjectBudgets />}
      <TotalsRow summary={summary} measure={measure} />
      {measure === 'cost' && <CompareModels summary={summary} filter={filter} />}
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
