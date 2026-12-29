import clsx from 'clsx';
import { ArrowDown, ArrowUp } from 'lucide-react';
import { Fragment, useState } from 'react';
import { Expand, useShortList } from '@/components/ui/Expand';
import { useText } from '@/i18n';
import { toolColor, toolName } from '@/lib/tools';
import { nth } from '@/lib/motion';
import type { Measure, Totals } from '@/lib/types';
import { RowDetails } from './RowDetails';

const VISIBLE = 5;

type Column = 'label' | 'requests' | 'tokens' | 'cost';

export type Row = Totals & {
  key: string;
  label: string;
  detail?: string;
  tool?: string;
  /** Urutan alami, misalnya waktu. Tanpa ini baris diurutkan menurut nama. */
  order?: number;
  onOpen?: () => void;
};

type Props = { rows: Row[]; measure: Measure; firstColumn: string };

export function BreakdownTable({ rows, measure, firstColumn }: Props) {
  const { t, f } = useText();
  const byTime = rows[0]?.order !== undefined;
  const [sort, setSort] = useState<{ column: Column; descending: boolean } | null>(null);
  const [opened, setOpened] = useState<string | null>(null);
  const { column, descending } = sort ?? { column: byTime ? 'label' : measure, descending: true };

  const compare = (a: Row, b: Row) =>
    column === 'label'
      ? a.order !== undefined && b.order !== undefined
        ? a.order - b.order
        : a.label.localeCompare(b.label)
      : a[column] - b[column];
  const sorted = rows.toSorted((a, b) => (descending ? compare(b, a) : compare(a, b)));
  const [visible, showAll] = useShortList(sorted, VISIBLE);
  const toggle = (key: string) => setOpened(opened === key ? null : key);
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
            {header('requests', t('breakdown.requests'), 'w-28 text-right')}
            {header('cost', t('breakdown.cost'), 'w-28 text-right')}
            <th scope="col" className="w-20 text-right font-normal">
              {t('breakdown.share')}
            </th>
            {header('tokens', t('breakdown.tokens'), 'w-24 text-right')}
            <td className="w-10" />
          </tr>
        </thead>
        <tbody>
          {visible.map((row, index) => (
            <Fragment key={row.key}>
              <tr className="rise border-b transition-colors hover:bg-sunken" style={nth(index)}>
                <th scope="row" className="py-2.5 pr-6 text-left font-normal">
                  <Name row={row} onToggle={() => toggle(row.key)} />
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
                <td className="text-right text-muted">{f.number(row.requests)}</td>
                <td
                  className={clsx('text-right', measure === 'cost' ? 'font-medium' : 'text-muted')}
                >
                  {row.tokens > 0 && row.unpricedTokens === row.tokens
                    ? t('breakdown.noPrice')
                    : f.money(row.cost)}
                </td>
                <td className="text-right text-muted">
                  {f.percent(total > 0 ? row[measure] / total : 0)}
                </td>
                <td
                  className={clsx(
                    'text-right',
                    measure === 'tokens' ? 'font-medium' : 'text-muted',
                  )}
                >
                  {f.compact(row.tokens)}
                </td>
                <td className="text-right">
                  <Expand
                    open={opened === row.key}
                    label={row.label}
                    onToggle={() => toggle(row.key)}
                  />
                </td>
              </tr>
              {opened === row.key && (
                <tr className="border-b bg-sunken">
                  <td colSpan={6} className="p-4">
                    <RowDetails row={row} />
                  </td>
                </tr>
              )}
            </Fragment>
          ))}
        </tbody>
      </table>
      {showAll}
    </>
  );
}

/** Nama membuka tampilan yang tersaring bila ada, atau rincian baris itu. */
function Name({ row, onToggle }: { row: Row; onToggle: () => void }) {
  return (
    <span className="flex min-w-0 items-baseline gap-2" title={row.detail}>
      <button
        type="button"
        className={clsx(
          'truncate text-left font-medium',
          row.onOpen && 'underline decoration-edge underline-offset-4 hover:decoration-ink',
        )}
        onClick={row.onOpen ?? onToggle}
      >
        {row.label}
      </button>
      {row.tool && <span className="shrink-0 text-xs text-muted">{toolName(row.tool)}</span>}
    </span>
  );
}
