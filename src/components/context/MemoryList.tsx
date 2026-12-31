import { FolderOpen, UsersRound } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { Logo } from '@/components/Logo';
import { Button } from '@/components/ui/Button';
import { EmptyState } from '@/components/ui/EmptyState';
import { Expand, useShortList } from '@/components/ui/Expand';
import { matches, SearchField } from '@/components/ui/SearchField';
import { Segmented } from '@/components/ui/Segmented';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { folderName } from '@/lib/format';
import { toolName } from '@/lib/tools';
import type { MemoryFile, MemoryHit } from '@/lib/types';

const VISIBLE = 12;
/** Jeda setelah ketikan terakhir sebelum isi berkasnya dicari. */
const PAUSE_MS = 200;
type Kind = 'all' | 'instructions' | 'memories' | 'untidy';

const isKind = (file: MemoryFile, kind: Kind) =>
  kind === 'all' ||
  (kind === 'untidy' ? file.issues.length > 0 : file.isMemory === (kind === 'memories'));

/** Cuplikan isi berkas yang memuat kata yang dicari, menurut letak berkasnya. */
function useHits(query: string): Map<string, string> {
  const [result, setResult] = useState<{ query: string; hits: MemoryHit[] }>({
    query: '',
    hits: [],
  });
  useEffect(() => {
    let active = true;
    const timer = setTimeout(() => {
      api.searchMemory(query).then(
        (hits) => active && setResult({ query, hits }),
        () => {},
      );
    }, PAUSE_MS);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [query]);
  return new Map(
    query && result.query === query ? result.hits.map((hit) => [hit.path, hit.text]) : [],
  );
}

/** `wanted` adalah berkas yang dipilih di peta gelembung, jadi langsung dicari dan dibuka. */
type ListProps = { files: MemoryFile[]; wanted: { name: string; title: string } | null };

/** Berkas instruksi dan memori. Isinya baru dibaca saat barisnya dibuka. */
export function MemoryList({ files, wanted }: ListProps) {
  const { t } = useText();
  const [kind, setKind] = useState<Kind>('all');
  const [query, setQuery] = useState(wanted?.title ?? '');
  const [opened, setOpened] = useState<string | null>(wanted?.name ?? null);
  const hits = useHits(query.trim());
  const found = files.filter(
    (file) =>
      isKind(file, kind) &&
      (hits.has(file.path) || matches(query.trim(), file.name, file.project, toolName(file.tool))),
  );
  const [visible, showAll] = useShortList(found, VISIBLE);
  const option = (value: Kind, label: string) => ({
    value,
    label: `${label} ${files.filter((file) => isKind(file, value)).length}`,
  });

  return (
    <section>
      <h2 className="text-[15px] font-semibold">{t('context.memory')}</h2>
      <p className="mt-0.5 mb-4 text-muted">{t('context.memoryHint')}</p>
      <div className="mb-4 flex items-center justify-between gap-4">
        <Segmented
          label={t('context.kind')}
          value={kind}
          onChange={setKind}
          options={[
            option('all', t('connections.all')),
            option('instructions', t('context.instructions')),
            option('memories', t('context.memories')),
            option('untidy', t('context.untidy')),
          ]}
        />
        <div className="w-60">
          <SearchField fill label={t('context.search')} value={query} onChange={setQuery} />
        </div>
      </div>
      {found.length === 0 ? (
        <EmptyState small cat="curious" title={t('context.noFiles')} />
      ) : (
        <ul className="divide-y border-y">
          {visible.map((file) => (
            <li key={file.path}>
              <Row
                file={file}
                hit={hits.get(file.path)}
                open={opened === file.path}
                onToggle={() => setOpened(opened === file.path ? null : file.path)}
              />
            </li>
          ))}
        </ul>
      )}
      {showAll}
    </section>
  );
}

type RowProps = { file: MemoryFile; hit?: string; open: boolean; onToggle: () => void };

function Row({ file, hit, open, onToggle }: RowProps) {
  const { t, f } = useText();
  const now = useNow();
  const place = file.project ? folderName(file.project) : t('context.everywhere');
  const detail = hit
    ? [place, hit]
    : [
        file.tool ? toolName(file.tool) : t('context.shared'),
        place,
        f.relative(file.modified, now),
      ];
  return (
    <>
      <div className="flex h-14 items-center gap-3">
        {file.tool ? (
          <Logo name={file.tool} />
        ) : (
          <UsersRound aria-hidden className="mx-0.5 size-4.5 shrink-0 text-muted" />
        )}
        <div className="min-w-0 flex-1" title={file.path}>
          <p className="truncate font-medium">{file.name}</p>
          <p className="truncate text-xs text-muted">
            {file.issues.length > 0 && (
              <span className="mr-2.5 text-warn">
                {file.issues.map((issue) => t(`context.${issue}`)).join(', ')}
              </span>
            )}
            {detail.join(' · ')}
          </p>
        </div>
        <span className="tabular-nums">
          {t('context.about', { tokens: f.compact(file.tokens) })}
        </span>
        <Expand open={open} label={file.name} onToggle={onToggle} />
      </div>
      {open && <Preview path={file.path} />}
    </>
  );
}

function Preview({ path }: { path: string }) {
  const { t } = useText();
  const load = useCallback(() => api.readMemory(path), [path]);
  const { data, error } = useLive(load);
  return (
    <div className="mb-4 ml-9">
      <p className="rounded-lg bg-sunken p-4 break-words whitespace-pre-wrap" aria-live="polite">
        {error ? t('app.failed', { error }) : (data?.text ?? t('app.loading'))}
      </p>
      <div className="mt-2 flex items-center gap-3">
        <Button onClick={() => void api.revealMemory(path)}>
          <FolderOpen aria-hidden className="size-4" />
          {t('context.reveal')}
        </Button>
        {data?.truncated && <span className="text-xs text-muted">{t('context.truncated')}</span>}
      </div>
    </div>
  );
}
