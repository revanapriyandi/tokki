import clsx from 'clsx';
import { ArrowDown, ArrowUp } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import { toolColor, toolName } from '@/lib/tools';
import type { Measure } from '@/lib/types';

const VISIBLE = 10;

type Column = 'label' | 'requests' | 'tokens' | 'cost';

export type Row = {
  key: string;
  label: string;
  detail?: string;
  tool?: string;
  /** Urutan alami, misalnya waktu. Tanpa ini baris diurutkan menurut nama. */
  order?: number;
  tokens: number;
  cost: number;
  requests: number;
  unpricedTokens: number;
  onOpen?: () => void;
};

type Props = { rows: Row[]; measure: Measure; firstColumn: string };

export function BreakdownTable({ rows, measure, firstColumn }: Props) {
  const { t, f } = useText();
  const byTime = rows[0]?.order !== undefined;
  const [sort, setSort] = useState<{ column: Column; descending: boolean } | null>(null);
  const [expanded, setExpanded] = useState(false);
  const { column, descending } = sort ?? { column: byTime ? 'label' : measure, descending: true };

  const compare = (a: Row, b: Row) =>
    column === 'label'
      ? a.order !== undefined && b.order !== undefined
        ? a.order - b.order
        : a.label.localeCompare(b.label)
      : a[column] - b[column];
  const sorted = rows.toSorted((a, b) => (descending ? compare(b, a) : compare(a, b)));
  const visible = expanded ? sorted : sorted.slice(0, VISIBLE);
  const total = rows.reduce((sum, row) => sum + row[measure], 0);
  const largest = Math.max(...rows.map((row) => row[measure]), 0);

  const header = (name: Column, label: string, className?: string) => (
    <th
      scope="col"
      aria-sort={column === name ? (descending ? 'descending' : 'ascending') : 'none'}
      className={clsx('font-normal', className)}
    >
      <button
        type="button"
        className="inline-flex h-8 items-center gap-1 rounded hover:text-ink"
        onClick={() =>
          setSort({ column: name, descending: column === name ? !descending : name !== 'label' })
        }
      >
        {label}
        {column === name &&
          (descending ? (
            <ArrowDown aria-hidden className="size-3" />
          ) : (
            <ArrowUp aria-hidden className="size-3" />
          ))}
      </button>
    </th>
  );

  return (
    <>
      <table className="w-full table-fixed tabular-nums">
        <thead className="border-b text-left text-muted">
          <tr>
            {header('label', firstColumn)}
            {header('requests', t('breakdown.requests'), 'hidden w-28 text-right sm:table-cell')}
            {header('cost', t('breakdown.cost'), 'w-28 text-right')}
            <th scope="col" className="hidden w-20 text-right font-normal sm:table-cell">
              {t('breakdown.share')}
            </th>
            {header('tokens', t('breakdown.tokens'), 'w-24 text-right')}
          </tr>
        </thead>
        <tbody>
          {visible.map((row) => (
            <tr key={row.key} className="border-b transition-colors hover:bg-sunken">
              <th scope="row" className="py-2.5 pr-6 text-left font-normal">
                <Name row={row} />
                <span aria-hidden className="mt-1.5 block h-0.5">
                  <span
                    data-mark
                    className="block h-full min-w-0.5 rounded-full"
                    style={{
                      width: `${largest > 0 ? (row[measure] / largest) * 100 : 0}%`,
                      background: row.tool ? toolColor(row.tool) : 'var(--edge)',
                    }}
                  />
                </span>
              </th>
              <td className="hidden text-right text-muted sm:table-cell">
                {f.number(row.requests)}
              </td>
              <td className={clsx('text-right', measure === 'cost' ? 'font-medium' : 'text-muted')}>
                {row.tokens > 0 && row.unpricedTokens === row.tokens
                  ? t('breakdown.noPrice')
                  : f.money(row.cost)}
              </td>
              <td className="hidden text-right text-muted sm:table-cell">
                {f.percent(total > 0 ? row[measure] / total : 0)}
              </td>
              <td
                className={clsx('text-right', measure === 'tokens' ? 'font-medium' : 'text-muted')}
              >
                {f.compact(row.tokens)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {rows.length > VISIBLE && (
        <Button
          variant="quiet"
          className="mt-2"
          aria-expanded={expanded}
          onClick={() => setExpanded(!expanded)}
        >
          {expanded ? t('breakdown.less') : t('breakdown.all', { count: rows.length })}
        </Button>
      )}
    </>
  );
}

function Name({ row }: { row: Row }) {
  return (
    <span className="flex min-w-0 items-baseline gap-2" title={row.detail}>
      {row.onOpen ? (
        <button
          type="button"
          className="truncate font-medium underline decoration-edge underline-offset-4 hover:decoration-ink"
          onClick={row.onOpen}
        >
          {row.label}
        </button>
      ) : (
        <span className="truncate font-medium">{row.label}</span>
      )}
      {row.tool && <span className="shrink-0 text-xs text-muted">{toolName(row.tool)}</span>}
    </span>
  );
}
