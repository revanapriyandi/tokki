import { Download } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { Segmented } from '@/components/ui/Segmented';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { folderName, isoDay } from '@/lib/format';
import type { Filter, Measure, Summary } from '@/lib/types';
import { BreakdownTable, type Row } from './BreakdownTable';

export type Grouping = 'model' | 'project' | 'session' | 'day';

type Props = {
  summary: Summary;
  measure: Measure;
  filter: Filter;
  grouping: Grouping;
  onGrouping: (grouping: Grouping) => void;
  onFilter: (change: Partial<Filter>) => void;
};

export function Breakdown({ summary, measure, filter, grouping, onGrouping, onFilter }: Props) {
  const { t, f } = useText();
  const [message, setMessage] = useState('');
  const timeLabel = t(summary.hourly ? 'breakdown.hour' : 'breakdown.day');

  const rows = useMemo<Row[]>(() => {
    if (grouping === 'model') {
      return summary.models.map((group) => ({
        ...group,
        key: `${group.tool}/${group.name}`,
        label: group.name,
      }));
    }
    if (grouping === 'project') {
      return summary.projects.map((group) => ({
        ...group,
        key: `${group.tool}/${group.name}`,
        label: group.name ? folderName(group.name) : t('breakdown.noProject'),
        detail: group.name,
        onOpen: group.name && !filter.project ? () => onFilter({ project: group.name }) : undefined,
      }));
    }
    if (grouping === 'session') {
      return summary.topSessions.map((session) => ({
        ...session,
        key: `${session.tool}/${session.id}`,
        label: `${folderName(session.project) || t('breakdown.noProject')}, ${f.dateTime(session.startedAt)}`,
        detail: session.id,
      }));
    }
    return summary.buckets.map(({ start, tools }) => {
      const all = Object.values(tools);
      const sum = (pick: 'tokens' | 'cost' | 'requests' | 'unpricedTokens') =>
        all.reduce((total, item) => total + item[pick], 0);
      return {
        key: String(start),
        label: summary.hourly ? f.dateTime(start) : f.weekday(start),
        order: start,
        tokens: sum('tokens'),
        cost: sum('cost'),
        requests: sum('requests'),
        unpricedTokens: sum('unpricedTokens'),
        onOpen: summary.hourly ? undefined : () => onFilter({ day: isoDay(start) }),
      };
    });
  }, [grouping, summary, filter.project, onFilter, t, f]);

  const exportCsv = () =>
    api.exportCsv(filter).then(
      (path) => setMessage(t('breakdown.exported', { path })),
      (error: unknown) => setMessage(t('app.failed', { error: String(error) })),
    );

  return (
    <section>
      <div className="mb-3 flex flex-wrap items-center gap-3">
        <h2 className="mr-auto text-[15px] font-semibold">{t('breakdown.title')}</h2>
        <p role="status" className="min-w-0 truncate text-xs text-muted">
          {message}
        </p>
        <Button variant="quiet" onClick={exportCsv}>
          <Download aria-hidden className="size-4" />
          {t('breakdown.export')}
        </Button>
        <Segmented
          label={t('breakdown.by')}
          value={grouping}
          onChange={onGrouping}
          options={[
            { value: 'model', label: t('breakdown.model') },
            { value: 'project', label: t('breakdown.project') },
            { value: 'session', label: t('breakdown.session') },
            { value: 'day', label: timeLabel },
          ]}
        />
      </div>
      <BreakdownTable
        key={grouping}
        rows={rows}
        measure={measure}
        firstColumn={grouping === 'day' ? timeLabel : t(`breakdown.${grouping}`)}
      />
    </section>
  );
}
