import { useCallback, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { ListSkeleton } from '@/components/ui/Loading';
import { Notice } from '@/components/ui/Notice';
import { useLive } from '@/hooks/useLive';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { usePeriod } from '@/hooks/usePeriod';
import type { Item } from '@/lib/bubbles';
import type { Filter, Summary } from '@/lib/types';
import type { SessionKey } from '../session/SessionDialog';
import { BubbleDialog, type BubbleKind } from './BubbleDialog';
import { MemoryList } from './MemoryList';
import { SessionList } from './SessionList';
import { TalkSearch } from './TalkSearch';

type Props = {
  summary: Summary | null;
  filter: Filter;
  onSession: (session: SessionKey) => void;
  /** Membuka tab Token dengan saringan ini. */
  onUsage: (change: Partial<Filter>) => void;
};

/** Seberapa penuh konteks tiap sesi, dan memori yang dibaca alat AI. */
export function ContextView({ summary, filter, onSession, onUsage }: Props) {
  const { t } = useText();
  const period = usePeriod(filter);
  const [mapped, setMapped] = useState(false);
  const [wanted, setWanted] = useState<Item | null>(null);
  const open = useCallback(
    (kind: BubbleKind, item: Item) => {
      setMapped(false);
      const { name, tool } = item;
      if (kind === 'session') onSession({ id: name, tool });
      else if (kind === 'memory') setWanted(item);
      else if (kind === 'model') onUsage({ tool, model: name });
      else onUsage(name ? { project: name } : { tool });
    },
    [onSession, onUsage],
  );
  const { data, error, reload } = useLive(api.contextReport, 'usage-changed');
  return (
    <div className="scenes grid grid-cols-[minmax(0,1fr)] gap-10">
      <h1 className="sr-only">{t('view.context')}</h1>
      {error && (
        <Notice action={<Button onClick={reload}>{t('app.retry')}</Button>}>
          <span role="alert">{t('app.failed', { error })}</span>
        </Notice>
      )}
      {!data && !error && <ListSkeleton />}
      {data && (
        <SessionList sessions={data.sessions} onOpen={onSession} onMap={() => setMapped(true)} />
      )}
      {data && <TalkSearch onOpen={onSession} />}
      {data && <MemoryList key={wanted?.name} files={data.files} wanted={wanted} />}
      {data && (
        <BubbleDialog
          open={mapped}
          summary={summary}
          filter={filter}
          report={data}
          period={period}
          onClose={() => setMapped(false)}
          onOpen={open}
        />
      )}
    </div>
  );
}
