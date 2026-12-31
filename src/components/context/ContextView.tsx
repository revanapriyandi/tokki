import { Button } from '@/components/ui/Button';
import { ListSkeleton } from '@/components/ui/Loading';
import { Notice } from '@/components/ui/Notice';
import { useLive } from '@/hooks/useLive';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { SessionKey } from '../session/SessionDialog';
import { MemoryList } from './MemoryList';
import { SessionList } from './SessionList';

type Props = { onSession: (session: SessionKey) => void };

/** Seberapa penuh konteks tiap sesi, dan memori yang dibaca alat AI. */
export function ContextView({ onSession }: Props) {
  const { t } = useText();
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
      {data && <SessionList sessions={data.sessions} onOpen={onSession} />}
      {data && <MemoryList files={data.files} />}
    </div>
  );
}
