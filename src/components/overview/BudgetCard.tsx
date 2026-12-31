import { Button } from '@/components/ui/Button';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { folderName } from '@/lib/format';
import { budgetColor, daysLeft, monthForecast, projectBudgets } from '@/lib/budget';
import { Bar } from '../limits/MiniMeter';
import { Card, CardTitle } from './Card';

/** Proyek yang muat di atas tombolnya. */
const PROJECTS = 2;

/** Biaya bulan ini terhadap anggaran, beserta sisa per hari sampai akhir bulan. */
export function BudgetCard({ onSetBudget }: { onSetBudget: () => void }) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const now = useNow();
  const { data: spent } = useLive(api.monthCost, 'usage-changed');
  const { data: learned } = useLive(api.forecasts, 'usage-changed');
  const { data: costs } = useLive(api.projectCosts, 'usage-changed');
  const budget = settings.monthlyBudget;
  const projects = projectBudgets(settings.projectBudgets, costs ?? [], now).slice(0, PROJECTS);

  return (
    <Card className="flex h-87 flex-col px-5 pt-4 pb-5">
      <CardTitle title={t('budget.title')} />
      <p className="mt-3 text-[28px] leading-9 font-semibold tabular-nums">
        {spent === null ? '–' : f.money(spent)}
      </p>
      {budget && spent !== null && (
        <Progress
          spent={spent}
          budget={budget}
          forecast={monthForecast(spent, learned?.costMonth ?? null, now)}
          days={daysLeft(now)}
        />
      )}
      {!budget && <p className="mt-1 text-pretty text-muted">{t('overview.noBudget')}</p>}
      <ul className="mt-1">
        {projects.map((one) => (
          <li key={one.path} className="mt-3 text-xs">
            <p className="flex justify-between gap-3">
              <span className="truncate">{folderName(one.path)}</span>
              <span className="text-muted tabular-nums">
                {f.wholePercent(one.spent / one.budget)}
              </span>
            </p>
            <Bar
              used={(one.spent / one.budget) * 100}
              color={budgetColor(one.spent, one.forecast, one.budget)}
            />
          </li>
        ))}
      </ul>
      <Button className="mt-auto self-start" onClick={onSetBudget}>
        {t(budget ? 'overview.changeBudget' : 'overview.setBudget')}
      </Button>
    </Card>
  );
}

type ProgressProps = { spent: number; budget: number; forecast: number; days: number };

function Progress({ spent, budget, forecast, days }: ProgressProps) {
  const { t, f } = useText();
  const color = budgetColor(spent, forecast, budget);
  const used = Math.min(100, (spent / budget) * 100);
  const left = budget - spent;
  return (
    <>
      <p className="flex justify-between">
        <span className="text-muted">{t('overview.ofBudget', { budget: f.money(budget) })}</span>
        <span className="font-medium tabular-nums">{f.wholePercent(spent / budget)}</span>
      </p>
      <div
        role="meter"
        aria-label={t('budget.title')}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(used)}
        aria-valuetext={t('budget.spent', { spent: f.money(spent), budget: f.money(budget) })}
        className="mt-3 h-2 shrink-0 overflow-hidden rounded-full"
        style={{ background: `color-mix(in oklab, var(--${color}-fill) 24%, var(--bg))` }}
      >
        <span
          data-mark
          className="grow-x block h-full rounded-full"
          style={{ width: `${used}%`, background: `var(--${color}-fill)` }}
        />
      </div>
      <p className="mt-3 text-xs text-pretty text-muted">
        {t(forecast > budget ? 'budget.over' : 'budget.under', { forecast: f.money(forecast) })}
      </p>
      {left > 0 && (
        <p className="mt-2 text-xs text-pretty">
          {t(days > 1 ? 'overview.budgetLeft' : 'overview.budgetToday', {
            left: f.money(left),
            daily: f.money(left / days),
          })}
        </p>
      )}
    </>
  );
}
