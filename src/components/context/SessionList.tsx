import { Bubbles } from 'lucide-react';
import { Logo } from '@/components/Logo';
import { Bar, levelColor } from '@/components/limits/MiniMeter';
import { Button } from '@/components/ui/Button';
import { EmptyState } from '@/components/ui/EmptyState';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { folderName } from '@/lib/format';
import { nth } from '@/lib/motion';
import { toolName } from '@/lib/tools';
import type { SessionKey } from '../session/SessionDialog';
import type { SessionContext } from '@/lib/types';

type Props = {
  sessions: SessionContext[];
  onOpen: (session: SessionKey) => void;
  onMap: () => void;
};

/** Prompt terakhir tiap sesi dibanding batas modelnya. */
export function SessionList({ sessions, onOpen, onMap }: Props) {
  const { t } = useText();
  return (
    <section>
      <div className="mb-3 flex items-start justify-between gap-4">
        <div>
          <h2 className="text-[15px] font-semibold">{t('context.sessions')}</h2>
          <p className="mt-0.5 text-muted">{t('context.sessionsHint')}</p>
        </div>
        <Button onClick={onMap}>
          <Bubbles aria-hidden className="size-4" />
          {t('bubbles.open')}
        </Button>
      </div>
      {sessions.length === 0 && <EmptyState small cat="sleep" title={t('context.noSessions')} />}
      {sessions.length > 0 && (
        <ul className="divide-y border-y">
          {sessions.map((session, index) => (
            <li key={`${session.tool}/${session.id}`} className="rise" style={nth(index)}>
              <button
                type="button"
                onClick={() => onOpen(session)}
                className="grid h-15 w-full grid-cols-2 items-center gap-6 rounded-md text-left transition-colors hover:bg-sunken"
              >
                <Session session={session} />
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function Session({ session }: { session: SessionContext }) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const now = useNow();
  const { window, tokens } = session;
  const used = window === null ? null : tokens / window;
  return (
    <>
      <span className="flex min-w-0 items-center gap-3">
        <Logo name={session.tool} />
        <span className="block min-w-0">
          <span className="block truncate font-medium">
            {folderName(session.project) || t('breakdown.noProject')}
          </span>
          <span className="block truncate text-xs text-muted">
            {toolName(session.tool)} · {session.model} · {f.relative(session.lastUsed, now)}
          </span>
        </span>
      </span>
      <span className="block">
        <span className="flex justify-between gap-3 tabular-nums">
          <span>
            {window === null
              ? t('context.tokens', { tokens: f.compact(tokens) })
              : t('context.of', { tokens: f.compact(tokens), window: f.compact(window) })}
          </span>
          {used !== null && <span className="font-medium">{f.wholePercent(used)}</span>}
        </span>
        {used === null ? (
          <span className="block text-xs text-muted">{t('context.unknown')}</span>
        ) : (
          <Bar used={used * 100} color={levelColor(used * 100, settings)} />
        )}
      </span>
    </>
  );
}
