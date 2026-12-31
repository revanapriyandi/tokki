import {
  Cat,
  Keyboard,
  Moon,
  RefreshCw,
  Search,
  Settings as SettingsIcon,
  Sun,
} from 'lucide-react';
import clsx from 'clsx';
import { motion } from 'motion/react';
import { RadioGroup } from 'radix-ui';
import type { ReactNode } from 'react';
import logo from '@/assets/icon.svg';
import { IS_MAC } from '@/lib/platform';
import { Button } from '@/components/ui/Button';
import { LoadingBar } from '@/components/ui/Loading';
import { Picker } from '@/components/ui/Picker';
import { Segmented } from '@/components/ui/Segmented';
import { useIsDark } from '@/hooks/useTheme';
import { useSettings } from '@/hooks/useSettings';
import { useProgress } from '@/hooks/useProgress';
import { useText, type Key } from '@/i18n';
import { folderName } from '@/lib/format';
import { toolName, USAGE_TOOLS } from '@/lib/tools';
import type { Filter } from '@/lib/types';

export const VIEWS = ['overview', 'tokens', 'cost', 'limits', 'connections', 'context'] as const;
export type View = (typeof VIEWS)[number];
/** Tampilan yang isinya pemakaian, jadi memakai saringan. */
export const showsUsage = (view: View) =>
  view === 'overview' || view === 'tokens' || view === 'cost';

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
  models: string[];
  loading: boolean;
  onSearch: () => void;
  onRefresh: () => void;
  onSettings: () => void;
  onShortcuts: () => void;
  onMascot: () => void;
};

/** Bilah judul sekaligus navigasi, lalu saringan untuk tampilan pemakaian. Bagian kosongnya menggeser jendela. */
export function Header(props: Props) {
  const { t } = useText();
  const scanning = useProgress()?.scanning ?? false;
  const filtered = showsUsage(props.view);
  const { settings, update } = useSettings();
  const isDark = useIsDark(settings.theme);
  const Theme = isDark ? Sun : Moon;
  return (
    <header className="shrink-0">
      <div
        data-tauri-drag-region
        className={clsx('relative flex h-12 items-stretch border-b pl-5', IS_MAC && 'pl-22')}
      >
        <img
          src={logo}
          alt="Tokki"
          width={22}
          height={22}
          className="pointer-events-none mr-5 self-center"
        />
        <Views view={props.view} onView={props.onView} pending={props.pending} />
        <div className="ml-auto flex items-center gap-0.5 pr-2">
          <Command label={t('palette.title')} keys="Ctrl+K" onClick={props.onSearch}>
            <Search aria-hidden className="size-4" />
          </Command>
          <Command label={t('app.refresh')} keys="R" onClick={props.onRefresh}>
            <RefreshCw
              aria-hidden
              className={scanning ? 'size-4 motion-safe:animate-spin' : 'size-4'}
            />
          </Command>
          <Command
            label={t(isDark ? 'theme.toLight' : 'theme.toDark')}
            onClick={() => void update({ theme: isDark ? 'light' : 'dark' })}
          >
            <Theme aria-hidden className="size-4" />
          </Command>
          <Command label={t('mascot.toggle')} keys="M" onClick={props.onMascot}>
            <Cat aria-hidden className="size-4" />
          </Command>
          <Command label={t('app.shortcuts')} keys="?" onClick={props.onShortcuts}>
            <Keyboard aria-hidden className="size-4" />
          </Command>
          <Command label={t('app.settings')} keys="," onClick={props.onSettings}>
            <SettingsIcon aria-hidden className="size-4" />
          </Command>
        </div>
        <LoadingBar active={props.loading || scanning} />
      </div>
      {filtered && (
        <div className="flex h-13 items-center justify-between px-6">
          <Filters {...props} />
        </div>
      )}
    </header>
  );
}

/** Tampilan utama. Garis bawahnya meluncur ke tampilan yang dipilih. */
function Views({ view, onView, pending }: Pick<Props, 'view' | 'onView' | 'pending'>) {
  const { t } = useText();
  return (
    <RadioGroup.Root
      aria-label={t('view.label')}
      value={view}
      onValueChange={(next) => onView(next as View)}
      orientation="horizontal"
      className="flex shrink-0 gap-5"
    >
      {VIEWS.map((name) => (
        <RadioGroup.Item
          key={name}
          value={name}
          className="relative flex items-center gap-2 text-muted transition-colors hover:text-ink data-[state=checked]:font-medium data-[state=checked]:text-ink"
        >
          {t(`view.${name}`)}
          {name === 'connections' && pending > 0 && (
            <span className="grid h-5 min-w-5 place-items-center rounded-full bg-ink px-1 text-xs font-medium text-bg">
              {pending}
            </span>
          )}
          {name === view && (
            <motion.span
              layoutId="view"
              aria-hidden
              transition={{ type: 'spring', duration: 0.45, bounce: 0.15 }}
              className="absolute inset-x-0 -bottom-px h-0.5 rounded-full bg-ink"
            />
          )}
        </RadioGroup.Item>
      ))}
    </RadioGroup.Root>
  );
}

type CommandProps = { label: string; keys?: string; onClick: () => void; children: ReactNode };

function Command({ label, keys, onClick, children }: CommandProps) {
  return (
    <Button
      variant="icon"
      aria-label={label}
      title={keys ? `${label} (${keys})` : label}
      onClick={onClick}
    >
      {children}
    </Button>
  );
}

function Filters({ filter, onFilter, projects, models }: Props) {
  const { t } = useText();
  // Proyek terpilih tetap ada di daftar walau tidak dipakai dalam rentang ini.
  const known = [...new Set([...(filter.project ? [filter.project] : []), ...projects])];
  const knownModels = [...new Set([...(filter.model ? [filter.model] : []), ...models])];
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
        <span aria-hidden className="text-muted">
          /
        </span>
        <Picker
          variant="quiet"
          label={t('filter.model')}
          value={filter.model ?? ALL}
          onChange={(value) => onFilter({ model: value === ALL ? null : value })}
          options={[
            { value: ALL, label: t('filter.allModels') },
            ...knownModels.map((value) => ({ value, label: value })),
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
