import { Download } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { EmptyState } from '@/components/ui/EmptyState';
import { matches, SearchField } from '@/components/ui/SearchField';
import { Segmented } from '@/components/ui/Segmented';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { folderName, isoDay } from '@/lib/format';
import { toolName } from '@/lib/tools';
import type { Filter, Measure, Summary, Totals } from '@/lib/types';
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

const NOTHING: Totals = {
  tokens: 0,
  input: 0,
  cacheRead: 0,
  cacheWrite: 0,
  output: 0,
  thinking: 0,
  requests: 0,
  cost: 0,
  savings: 0,
  unpricedTokens: 0,
};

function addUp(all: Totals[]) {
  const sum = { ...NOTHING };
  for (const item of all) {
    for (const field of Object.keys(NOTHING) as (keyof Totals)[]) sum[field] += item[field];
  }
  return sum;
}

export function Breakdown({ summary, measure, filter, grouping, onGrouping, onFilter }: Props) {
  const { t, f } = useText();
  const [message, setMessage] = useState('');
  const [exporting, setExporting] = useState(false);
  const [query, setQuery] = useState('');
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
      return {
        ...addUp(Object.values(tools)),
        key: String(start),
        label: summary.hourly ? f.dateTime(start) : f.weekday(start),
        order: start,
        onOpen: summary.hourly ? undefined : () => onFilter({ day: isoDay(start) }),
      };
    });
  }, [grouping, summary, filter.project, onFilter, t, f]);

  const searchable = grouping !== 'day' && rows.length > 5;
  const found =
    searchable && query
      ? rows.filter((row) => matches(query, row.label, row.detail, toolName(row.tool ?? '')))
      : rows;

  const exportCsv = () => {
    setExporting(true);
    void api
      .exportCsv(filter)
      .then(
        (path) => setMessage(t('breakdown.exported', { path })),
        (error: unknown) => setMessage(t('app.failed', { error: String(error) })),
      )
      .finally(() => setExporting(false));
  };

  return (
    <section>
      <div className="mb-3 flex flex-wrap items-center gap-3">
        <h2 className="mr-auto text-[15px] font-semibold">{t('breakdown.title')}</h2>
        <p role="status" className="min-w-0 truncate text-xs text-muted">
          {message}
        </p>
        {searchable && <SearchField label={t('filter.search')} value={query} onChange={setQuery} />}
        <Button variant="quiet" busy={exporting} onClick={exportCsv}>
          {!exporting && <Download aria-hidden className="size-4" />}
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
        rows={found}
        measure={measure}
        firstColumn={grouping === 'day' ? timeLabel : t(`breakdown.${grouping}`)}
      />
      {found.length === 0 && <EmptyState cat="curious" title={t('palette.empty')} small />}
    </section>
  );
}
