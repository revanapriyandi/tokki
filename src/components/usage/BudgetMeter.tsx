import { useCallback } from 'react';
import { ListSkeleton } from '@/components/ui/Loading';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { budgetColor, monthForecast } from '@/lib/budget';

export function BudgetMeter() {
  const { t, f } = useText();
  const { settings } = useSettings();
  const now = useNow();
  const load = useCallback(() => api.monthCost(), []);
  const { data: spent } = useLive(load, 'usage-changed');
  const { data: learned } = useLive(api.forecasts, 'usage-changed');
  const budget = settings.monthlyBudget;
  if (!budget) return null;
  if (spent === null) return <ListSkeleton rows={1} title={false} />;

  const forecast = monthForecast(spent, learned?.costMonth ?? null, now);
  const color = budgetColor(spent, forecast, budget);
  const text = t('budget.spent', { spent: f.money(spent), budget: f.money(budget) });

  return (
    <section>
      <div className="flex flex-wrap items-baseline justify-between gap-x-6">
        <h2 id="budget" className="text-[15px] font-semibold">
          {t('budget.title')}
        </h2>
        <p className="tabular-nums">{text}</p>
      </div>
      <div
        role="meter"
        aria-labelledby="budget"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.min(100, Math.round((spent / budget) * 100))}
        aria-valuetext={text}
        className="my-2 h-2 overflow-hidden rounded-full"
        style={{ background: `color-mix(in oklab, var(--${color}-fill) 24%, var(--bg))` }}
      >
        <span
          data-mark
          className="block h-full rounded-full"
          style={{
            width: `${Math.min(100, (spent / budget) * 100)}%`,
            background: `var(--${color}-fill)`,
          }}
        />
      </div>
      <p className="text-muted">
        {t(forecast > budget ? 'budget.over' : 'budget.under', { forecast: f.money(forecast) })}
      </p>
    </section>
  );
}
