import { Keyboard, RefreshCw, Search, Settings as SettingsIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/Button';
import { LoadingBar } from '@/components/ui/Loading';
import { Picker } from '@/components/ui/Picker';
import { Segmented } from '@/components/ui/Segmented';
import { useProgress } from '@/hooks/useProgress';
import { useText, type Key } from '@/i18n';
import { folderName } from '@/lib/format';
import { toolName, USAGE_TOOLS } from '@/lib/tools';
import type { Filter } from '@/lib/types';

export const VIEWS = ['tokens', 'cost', 'limits', 'connections'] as const;
export type View = (typeof VIEWS)[number];

export const RANGES = ['1', '7', '30', '90', '365'] as const;
const ALL = '*';

type Props = {
  view: View;
  onView: (view: View) => void;
  /** Akun yang menunggu persetujuan. */
  pending: number;
  filter: Filter;
  onFilter: (change: Partial<Filter>) => void;
  projects: string[];
  loading: boolean;
  onSearch: () => void;
  onRefresh: () => void;
  onSettings: () => void;
  onShortcuts: () => void;
};

/** Satu bilah alat untuk seluruh aplikasi: tampilan, saringan pemakaian, dan perintah. */
export function Header(props: Props) {
  const { t } = useText();
  const scanning = useProgress()?.scanning ?? false;
  const filtered = props.view === 'tokens' || props.view === 'cost';
  return (
    <header className="relative flex h-14 shrink-0 items-center gap-4 border-b px-8">
      <Segmented
        label={t('view.label')}
        value={props.view}
        onChange={props.onView}
        className="shrink-0"
        options={VIEWS.map((value) => ({
          value,
          label: t(`view.${value}`),
          badge: value === 'connections' && props.pending > 0 ? String(props.pending) : undefined,
        }))}
      />
      {filtered && <Filters {...props} />}
      <div className="ml-auto flex shrink-0 items-center gap-1">
        <Command label={t('palette.title')} keys="Ctrl+K" onClick={props.onSearch}>
          <Search aria-hidden className="size-4" />
        </Command>
        <Command label={t('app.refresh')} keys="R" onClick={props.onRefresh}>
          <RefreshCw
            aria-hidden
            className={scanning ? 'size-4 motion-safe:animate-spin' : 'size-4'}
          />
        </Command>
        <Command label={t('app.shortcuts')} keys="?" onClick={props.onShortcuts}>
          <Keyboard aria-hidden className="size-4" />
        </Command>
        <Command label={t('app.settings')} keys="," onClick={props.onSettings}>
          <SettingsIcon aria-hidden className="size-4" />
        </Command>
      </div>
      <LoadingBar active={props.loading || scanning} />
    </header>
  );
}

type CommandProps = { label: string; keys: string; onClick: () => void; children: ReactNode };

function Command({ label, keys, onClick, children }: CommandProps) {
  return (
    <Button variant="icon" aria-label={label} title={`${label} (${keys})`} onClick={onClick}>
      {children}
    </Button>
  );
}

function Filters({ filter, onFilter, projects }: Props) {
  const { t } = useText();
  // Proyek terpilih tetap ada di daftar walau tidak dipakai dalam rentang ini.
  const known = [...new Set([...(filter.project ? [filter.project] : []), ...projects])];
  return (
    <>
      <div className="flex min-w-0 items-center">
        <Picker
          variant="quiet"
          label={t('filter.tool')}
          value={filter.tool ?? ALL}
          onChange={(value) => onFilter({ tool: value === ALL ? null : value })}
          options={[
            { value: ALL, label: t('filter.allTools') },
            ...USAGE_TOOLS.map((value) => ({ value, label: toolName(value) })),
          ]}
        />
        <span aria-hidden className="text-muted">
          /
        </span>
        <Picker
          variant="quiet"
          label={t('filter.project')}
          value={filter.project ?? ALL}
          onChange={(value) => onFilter({ project: value === ALL ? null : value })}
          options={[
            { value: ALL, label: t('filter.allProjects') },
            ...known.map((value) => ({ value, label: folderName(value), hint: value })),
          ]}
        />
      </div>
      <Segmented
        className="shrink-0"
        label={t('filter.range')}
        value={filter.day ? null : (String(filter.days) as (typeof RANGES)[number])}
        onChange={(value) => onFilter({ days: Number(value), day: null })}
        options={RANGES.map((value) => ({ value, label: t(`range.${value}` as Key) }))}
      />
    </>
  );
}
