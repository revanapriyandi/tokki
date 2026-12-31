import { X } from 'lucide-react';
import { Bar } from '@/components/limits/MiniMeter';
import { Button } from '@/components/ui/Button';
import { Picker } from '@/components/ui/Picker';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { budgetColor, monthForecast, projectBudgets, type ProjectBudget } from '@/lib/budget';
import { folderName } from '@/lib/format';

const NONE = '*';

/** Anggaran bulanan untuk proyek tertentu, disunting langsung di sini. */
export function ProjectBudgets() {
  const { t, f } = useText();
  const { settings, update } = useSettings();
  const now = useNow();
  const { data } = useLive(api.projectCosts, 'usage-changed');
  const costs = data ?? [];
  const budgets = projectBudgets(settings.projectBudgets, costs, now);
  const free = costs.filter(([path]) => !(path in settings.projectBudgets));

  const set = (path: string, value: number) =>
    update({ projectBudgets: { ...settings.projectBudgets, [path]: value } });
  const remove = (path: string) =>
    update({
      projectBudgets: Object.fromEntries(
        Object.entries(settings.projectBudgets).filter(([name]) => name !== path),
      ),
    });
  const add = (path: string) => {
    const spent = costs.find(([name]) => name === path)?.[1] ?? 0;
    // Angka awalnya sedikit di atas perkiraan bulan ini, lalu disesuaikan pengguna.
    const forecast = monthForecast(spent, null, now);
    void set(path, Math.max(1, Math.ceil((forecast * 1.2) / 10)) * 10);
  };

  return (
    <section>
      <div className="mb-3 flex items-center justify-between gap-4">
        <h2 className="text-[15px] font-semibold">{t('projectBudget.title')}</h2>
        <Picker
          label={t('projectBudget.add')}
          value={NONE}
          onChange={(path) => path !== NONE && add(path)}
          options={[
            { value: NONE, label: t('projectBudget.add') },
            ...free.map(([path, spent]) => ({
              value: path,
              label: folderName(path),
              hint: f.money(spent),
            })),
          ]}
        />
      </div>
      {budgets.length === 0 ? (
        <p className="text-muted">{t('projectBudget.empty')}</p>
      ) : (
        <ul className="divide-y border-y">
          {budgets.map((one) => (
            <li key={one.path}>
              <Row
                budget={one}
                onChange={(value) => void set(one.path, value)}
                onRemove={() => void remove(one.path)}
              />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

type RowProps = {
  budget: ProjectBudget;
  onChange: (value: number) => void;
  onRemove: () => void;
};

function Row({ budget: { path, budget, spent, forecast }, onChange, onRemove }: RowProps) {
  const { t, f } = useText();
  const project = folderName(path);
  return (
    <div className="flex items-center gap-3 py-2.5">
      <div className="mr-3 min-w-0 flex-1">
        <p className="flex justify-between gap-4">
          <span className="truncate font-medium" title={path}>
            {project}
          </span>
          <span className="tabular-nums">
            {t('budget.spent', { spent: f.money(spent), budget: f.money(budget) })}
          </span>
        </p>
        <Bar used={(spent / budget) * 100} color={budgetColor(spent, forecast, budget)} />
        <p className="mt-1 text-xs text-muted">
          {t(forecast > budget ? 'budget.over' : 'budget.under', { forecast: f.money(forecast) })}
        </p>
      </div>
      <input
        key={budget}
        type="number"
        min={0}
        step="any"
        aria-label={t('projectBudget.for', { project })}
        defaultValue={budget}
        onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
        onBlur={(event) => {
          const next = event.target.valueAsNumber;
          // Angka yang tidak sah dibuang, dan batas lamanya tetap berlaku.
          if (!(next > 0)) event.target.value = String(budget);
          else if (next !== budget) onChange(next);
        }}
        className="h-8 w-28 rounded-md border border-edge bg-transparent px-3 text-right tabular-nums"
      />
      <Button
        variant="icon"
        aria-label={t('projectBudget.remove', { project })}
        title={t('projectBudget.remove', { project })}
        onClick={onRemove}
      >
        <X aria-hidden className="size-4" />
      </Button>
    </div>
  );
}
