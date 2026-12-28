import { useText } from '@/i18n';
import { toolName, USAGE_TOOLS } from '@/lib/tools';
import type { Measure, Summary } from '@/lib/types';

type Props = {
  summary: Summary;
  measure: Measure;
  title: string;
  onOpen?: (start: number) => void;
};

export function ChartTable({ summary, measure, title, onOpen }: Props) {
  const { t, f } = useText();
  const tools = USAGE_TOOLS.filter((tool) => summary.buckets.some((bucket) => bucket.tools[tool]));
  const amount = measure === 'cost' ? f.money : f.compact;
  const label = summary.hourly ? f.dateTime : f.weekday;

  return (
    <div
      // eslint-disable-next-line jsx-a11y/no-noninteractive-tabindex -- wilayah gulir harus terjangkau papan ketik
      tabIndex={0}
      role="region"
      aria-label={title}
      className="h-[330px] overflow-auto rounded-md"
    >
      <table className="w-full tabular-nums">
        <thead className="sticky top-0 bg-bg text-left text-muted">
          <tr>
            <th className="py-1.5 pr-4 font-normal">{t('chart.when')}</th>
            {tools.map((tool) => (
              <th key={tool} className="py-1.5 pl-4 text-right font-normal">
                {toolName(tool)}
              </th>
            ))}
            <th className="py-1.5 pr-2 pl-4 text-right font-normal">{t('chart.total')}</th>
          </tr>
        </thead>
        <tbody>
          {summary.buckets.toReversed().map((bucket) => {
            const total = tools.reduce(
              (sum, tool) => sum + (bucket.tools[tool]?.[measure] ?? 0),
              0,
            );
            return (
              <tr key={bucket.start} className="border-t">
                <th scope="row" className="py-1.5 pr-4 text-left font-normal whitespace-nowrap">
                  {onOpen ? (
                    <button
                      type="button"
                      className="underline decoration-edge underline-offset-4 hover:decoration-ink"
                      onClick={() => onOpen(bucket.start)}
                    >
                      {label(bucket.start)}
                    </button>
                  ) : (
                    label(bucket.start)
                  )}
                </th>
                {tools.map((tool) => (
                  <td key={tool} className="py-1.5 pl-4 text-right">
                    {amount(bucket.tools[tool]?.[measure] ?? 0)}
                  </td>
                ))}
                <td className="py-1.5 pr-2 pl-4 text-right font-medium">{amount(total)}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
