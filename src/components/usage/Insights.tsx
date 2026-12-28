import { useMemo } from 'react';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import { folderName, isoDay } from '@/lib/format';
import { insights } from '@/lib/insights';
import type { Filter, Summary } from '@/lib/types';

type Props = { summary: Summary; filter: Filter; onFilter: (change: Partial<Filter>) => void };

export function Insights({ summary, filter, onFilter }: Props) {
  const { t, f } = useText();
  const found = useMemo(() => insights(summary), [summary]);
  if (found.length === 0) return null;

  const name = (project: string) => folderName(project) || t('breakdown.noProject');
  const items = found.map((insight) => {
    switch (insight.kind) {
      case 'spike':
        return {
          text: t('insight.spike', {
            day: f.weekday(insight.start),
            tokens: f.compact(insight.tokens),
            usual: f.compact(insight.usual),
          }),
          action: t('insight.openDay'),
          change: { day: isoDay(insight.start) },
        };
      case 'cache':
        return {
          text: t('insight.cache', {
            project: name(insight.project),
            ratio: f.wholePercent(insight.ratio),
            overall: f.wholePercent(insight.overall),
          }),
          action: t('insight.openProject'),
          change: { project: insight.project },
        };
      case 'session':
        return {
          text: t('insight.session', {
            project: name(insight.project),
            share: f.wholePercent(insight.share),
            tokens: f.compact(insight.tokens),
          }),
          action: t('insight.openProject'),
          change: { project: insight.project },
        };
    }
  });

  return (
    <section>
      <h2 className="mb-1 text-[15px] font-semibold">{t('insight.title')}</h2>
      <ul>
        {items.map((item) => (
          <li
            key={item.text}
            className="flex flex-wrap items-center justify-between gap-x-6 gap-y-1 border-b py-2.5 last:border-0"
          >
            <p className="max-w-[75ch] text-pretty">{item.text}</p>
            {!(item.change.project && filter.project) && (
              <Button variant="quiet" onClick={() => onFilter(item.change)}>
                {item.action}
              </Button>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
