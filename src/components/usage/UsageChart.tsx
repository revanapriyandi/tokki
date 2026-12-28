import { useState } from 'react';
import { Segmented } from '@/components/ui/Segmented';
import { useText } from '@/i18n';
import type { Measure, Summary } from '@/lib/types';
import { ChartTable } from './ChartTable';
import { Plot } from './Plot';

type Props = { summary: Summary; measure: Measure; onOpenDay: (start: number) => void };

export function UsageChart({ summary, measure, onOpenDay }: Props) {
  const { t } = useText();
  const [display, setDisplay] = useState<'chart' | 'table'>('chart');
  const kind = measure === 'cost' ? 'cost' : 'tokens';
  const title = t(`chart.${kind}${summary.hourly ? 'Hourly' : 'Daily'}`);
  const open = summary.hourly ? undefined : onOpenDay;

  return (
    <figure className="min-w-0">
      <div className="mb-3 flex items-center justify-between gap-4">
        <figcaption>
          <h2 className="text-[15px] font-semibold">{title}</h2>
        </figcaption>
        <Segmented
          label={t('chart.display')}
          value={display}
          onChange={setDisplay}
          options={[
            { value: 'chart', label: t('chart.asChart') },
            { value: 'table', label: t('chart.asTable') },
          ]}
        />
      </div>
      {display === 'chart' ? (
        <Plot summary={summary} measure={measure} title={title} onOpen={open} />
      ) : (
        <ChartTable summary={summary} measure={measure} title={title} onOpen={open} />
      )}
    </figure>
  );
}
