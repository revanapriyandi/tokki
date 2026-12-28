import { Keyboard, RefreshCw, Search, Settings as SettingsIcon } from 'lucide-react';
import { Button } from '@/components/ui/Button';
import { Picker } from '@/components/ui/Picker';
import { Segmented } from '@/components/ui/Segmented';
import { useText, type Key } from '@/i18n';
import { folderName } from '@/lib/format';
import { toolName, USAGE_TOOLS } from '@/lib/tools';
import type { Filter } from '@/lib/types';
import { UpdateButton } from './UpdateButton';
import { ScanStatus } from './ScanStatus';

export const VIEWS = ['tokens', 'cost', 'limits', 'connections'] as const;
export type View = (typeof VIEWS)[number];

export const RANGES = ['1', '7', '30', '90', '365'] as const;
const ALL = '*';

type Props = {
  view: View;
  onView: (view: View) => void;
  filter: Filter;
  onFilter: (change: Partial<Filter>) => void;
  projects: string[];
  /** Akun yang menunggu persetujuan. */
  pending: number;
  onSearch: () => void;
  onRefresh: () => void;
  onSettings: () => void;
  onShortcuts: () => void;
};

export function Header(props: Props) {
  const { t } = useText();
  const { view, onView } = props;
  const filtered = view === 'tokens' || view === 'cost';
  return (
    <header className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b px-6 py-3">
      <Segmented
        label={t('view.label')}
        value={view}
        onChange={onView}
        options={VIEWS.map((value) => ({
          value,
          label: t(`view.${value}`),
          badge: value === 'connections' && props.pending > 0 ? String(props.pending) : undefined,
        }))}
      />
      {filtered && <Filters {...props} />}
      <div className="ml-auto flex items-center gap-1">
        <ScanStatus />
        <UpdateButton />
        <Button
          variant="icon"
          aria-label={t('palette.title')}
          title={`${t('palette.title')} (Ctrl+K)`}
          onClick={props.onSearch}
        >
          <Search aria-hidden className="size-4" />
        </Button>
        <Button
          variant="icon"
          aria-label={t('app.refresh')}
          title={`${t('app.refresh')} (R)`}
          onClick={props.onRefresh}
        >
          <RefreshCw aria-hidden className="size-4" />
        </Button>
        <Button
          variant="icon"
          aria-label={t('app.shortcuts')}
          title={`${t('app.shortcuts')} (?)`}
          onClick={props.onShortcuts}
        >
          <Keyboard aria-hidden className="size-4" />
        </Button>
        <Button
          variant="icon"
          aria-label={t('app.settings')}
          title={`${t('app.settings')} (,)`}
          onClick={props.onSettings}
        >
          <SettingsIcon aria-hidden className="size-4" />
        </Button>
      </div>
    </header>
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
        label={t('filter.range')}
        value={filter.day ? null : (String(filter.days) as (typeof RANGES)[number])}
        onChange={(value) => onFilter({ days: Number(value), day: null })}
        options={RANGES.map((value) => ({ value, label: t(`range.${value}` as Key) }))}
      />
    </>
  );
}
