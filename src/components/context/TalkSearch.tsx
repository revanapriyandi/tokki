import { useRef, useState } from 'react';
import { Logo } from '@/components/Logo';
import { Button } from '@/components/ui/Button';
import { useShortList } from '@/components/ui/Expand';
import { SearchField } from '@/components/ui/SearchField';
import { useNow } from '@/hooks/useNow';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { folderName } from '@/lib/format';
import { toolName } from '@/lib/tools';
import type { Talk } from '@/lib/types';
import type { SessionKey } from '../session/SessionDialog';

const VISIBLE = 6;
/** Sepadan dengan `SHORTEST` di `search.rs`. */
const SHORTEST = 2;

/** Pencarian di dalam percakapan semua alat. Lognya baru dibaca setelah tombolnya ditekan. */
export function TalkSearch({ onOpen }: { onOpen: (session: SessionKey) => void }) {
  const { t } = useText();
  const [query, setQuery] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [result, setResult] = useState<{ query: string; talks: Talk[] } | null>(null);
  const turn = useRef(0);
  const search = () => {
    const wanted = query.trim();
    if (wanted.length < SHORTEST) return;
    const now = ++turn.current;
    setBusy(true);
    setError('');
    api
      .searchTalks(wanted)
      .then(
        (talks) => now === turn.current && talks && setResult({ query: wanted, talks }),
        (reason: unknown) => now === turn.current && setError(String(reason)),
      )
      .finally(() => now === turn.current && setBusy(false));
  };
  const [visible, showAll] = useShortList(result?.talks ?? [], VISIBLE);
  return (
    <section>
      <h2 className="text-[15px] font-semibold">{t('talks.title')}</h2>
      <p className="mt-0.5 mb-3 text-muted">{t('talks.hint')}</p>
      <form
        className="flex items-center gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          search();
        }}
      >
        <div className="w-105 max-w-full">
          <SearchField fill label={t('talks.label')} value={query} onChange={setQuery} />
        </div>
        <Button type="submit" disabled={busy} aria-busy={busy}>
          {t('talks.search')}
        </Button>
      </form>
      <p role="status" className="mt-3 text-muted empty:hidden">
        {error
          ? t('app.failed', { error })
          : result &&
            t(result.talks.length === 0 ? 'talks.none' : 'talks.found', {
              count: result.talks.length,
              query: result.query,
            })}
      </p>
      {visible.length > 0 && (
        <ul className="mt-2 divide-y border-y">
          {visible.map((talk) => (
            <li key={`${talk.tool}/${talk.session}`}>
              <button
                type="button"
                onClick={() => onOpen({ id: talk.session, tool: talk.tool })}
                className="flex h-15 w-full items-center gap-3 rounded-md text-left transition-colors hover:bg-sunken"
              >
                <Row talk={talk} />
              </button>
            </li>
          ))}
        </ul>
      )}
      {showAll}
    </section>
  );
}

function Row({ talk }: { talk: Talk }) {
  const { t, f } = useText();
  const now = useNow();
  const detail = [
    toolName(talk.tool),
    t(talk.mine ? 'talks.you' : 'talks.ai'),
    f.relative(talk.at, now),
    talk.count > 1 && t('talks.messages', { count: talk.count }),
  ];
  return (
    <>
      <Logo name={talk.tool} />
      <span className="block min-w-0 flex-1">
        <span className="flex items-baseline gap-2.5">
          <span className="truncate font-medium">
            {folderName(talk.project) || t('breakdown.noProject')}
          </span>
          <span className="shrink-0 text-xs text-muted">{detail.filter(Boolean).join(' · ')}</span>
        </span>
        <span className="block truncate text-xs">{talk.text}</span>
      </span>
    </>
  );
}
