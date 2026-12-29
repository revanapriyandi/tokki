import { useCallback } from 'react';
import { ListSkeleton } from '@/components/ui/Loading';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';

export function BudgetMeter() {
  const { t, f } = useText();
  const { settings } = useSettings();
  const now = new Date(useNow());
  const load = useCallback(() => api.monthCost(), []);
  const { data: spent } = useLive(load, 'usage-changed');
  const { data: learned } = useLive(api.forecasts, 'usage-changed');
  const budget = settings.monthlyBudget;
  if (!budget) return null;
  if (spent === null) return <ListSkeleton rows={1} title={false} />;

  const start = new Date(now.getFullYear(), now.getMonth(), 1).getTime();
  const end = new Date(now.getFullYear(), now.getMonth() + 1, 1).getTime();
  // Garis lurus hanya dipakai selama riwayatnya belum cukup untuk dipelajari.
  const straight = spent / Math.max((now.getTime() - start) / (end - start), 1 / 31);
  const forecast = Math.max(spent, learned?.costMonth ?? straight);
  const color = spent >= budget ? 'bad' : forecast > budget ? 'warn' : 'good';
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
