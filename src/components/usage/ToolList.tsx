import clsx from 'clsx';
import { useText } from '@/i18n';
import { nth, sceneOf } from '@/lib/motion';
import { toolColor, toolName } from '@/lib/tools';
import type { Measure, Summary } from '@/lib/types';

type Props = {
  summary: Summary;
  measure: Measure;
  selected: string | null;
  onSelect: (tool: string | null) => void;
};

/** Daftar alat sekaligus legenda grafik. Klik untuk menyaring seluruh halaman. */
export function ToolList({ summary, measure, selected, onSelect }: Props) {
  const { t, f } = useText();
  const scene = sceneOf(summary, measure);
  return (
    <ul className="-mx-3 grid gap-1">
      {summary.tools.map((group, index) => {
        const active = selected === group.tool;
        const name = toolName(group.tool);
        const main = measure === 'cost' ? f.money(group.cost) : f.compact(group.tokens);
        const other = measure === 'cost' ? f.compact(group.tokens) : f.money(group.cost);
        return (
          <li key={`${scene}/${group.tool}`} className="rise" style={nth(index + 2)}>
            <button
              type="button"
              aria-pressed={active}
              title={active ? t('usage.showAll') : t('usage.only', { tool: name })}
              onClick={() => onSelect(active ? null : group.tool)}
              className={clsx(
                'grid w-full grid-cols-[auto_1fr_auto] items-baseline gap-x-2.5 rounded-lg px-3 py-2 text-left transition-colors hover:bg-sunken',
                active && 'bg-sunken',
              )}
            >
              <span
                data-mark
                aria-hidden
                className="size-2.5 rounded-full"
                style={{ background: toolColor(group.tool) }}
              />
              <span className="text-[15px] font-medium">{name}</span>
              <span className="text-right text-[15px] font-medium tabular-nums">{main}</span>
              <span className="col-start-2 text-muted">
                {t('usage.share', { percent: f.percent(group.tokens / summary.totals.tokens) })}
                {' · '}
                {t('usage.sessions', { count: f.number(group.sessions) })}
              </span>
              <span className="text-right text-muted tabular-nums">{other}</span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}
