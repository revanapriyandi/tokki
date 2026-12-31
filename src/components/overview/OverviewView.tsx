import clsx from 'clsx';
import { useCallback } from 'react';
import { useText, type Key } from '@/i18n';
import { isoDay } from '@/lib/format';
import { sceneOf } from '@/lib/motion';
import type { Filter, Group, Summary } from '@/lib/types';
import type { SessionKey } from '../session/SessionDialog';
import { Bars } from './Bars';
import { BudgetCard } from './BudgetCard';
import { CalendarCard } from './CalendarCard';
import { KeyFigures } from './KeyFigures';
import { Models } from './Models';
import { ReportCard } from './ReportCard';
import { Sessions } from './Sessions';
import { ShareCard } from './ShareCard';
import { Waiting } from './Waiting';
import type { WaitingProps } from './useWaiting';

type Props = WaitingProps & {
  summary: Summary;
  filter: Filter;
  loading: boolean;
  onFilter: (change: Partial<Filter>) => void;
  onSetBudget: () => void;
  onSession: (session: SessionKey) => void;
};

/** Angka utama, porsi tiap alat dan model, grafik batang, hal yang menunggu, sesi, anggaran, dan laporan. */
export function OverviewView({
  summary,
  filter,
  loading,
  onFilter,
  onSetBudget,
  onSession,
  ...actions
}: Props) {
  const { t, f } = useText();
  const period = filter.day
    ? f.weekday(new Date(`${filter.day}T00:00`).getTime())
    : t(`range.${filter.days}` as Key);
  const { onView } = actions;
  // Pemakaian tanpa folder tidak bisa disaring menurut proyek, jadi alatnya yang dipakai.
  const openProject = useCallback(
    ({ name, tool }: Pick<Group, 'name' | 'tool'>) => {
      onView('tokens');
      onFilter(name ? { project: name } : { tool });
    },
    [onView, onFilter],
  );
  return (
    <div
      key={sceneOf(summary, 'tokens')}
      aria-busy={loading}
      className={clsx('scenes grid gap-3 transition-opacity delay-200', loading && 'opacity-60')}
    >
      <h1 className="sr-only">{t('view.overview')}</h1>
      <KeyFigures summary={summary} />
      <ShareCard
        summary={summary}
        period={period}
        onProject={openProject}
        onOpen={(tool) => {
          onView('tokens');
          if (tool) onFilter({ tool });
        }}
      />
      <div className="grid grid-cols-[61fr_39fr] gap-3">
        <Bars summary={summary} onOpenDay={(start) => onFilter({ day: isoDay(start) })} />
        <Waiting summary={summary} {...actions} />
      </div>
      <Models
        summary={summary}
        onOpen={({ tool, name }) => {
          onView('tokens');
          onFilter({ tool, model: name });
        }}
      />
      <div className="grid grid-cols-[61fr_39fr] gap-3">
        <Sessions timeline={summary.timeline} day={filter.day ? period : null} onOpen={onSession} />
        <BudgetCard onSetBudget={onSetBudget} />
      </div>
      <CalendarCard onOpenDay={(start) => onFilter({ day: isoDay(start) })} />
      <ReportCard />
    </div>
  );
}
