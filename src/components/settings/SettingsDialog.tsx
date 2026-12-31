import {
  AlarmClock,
  Bell,
  Cat,
  CircleDollarSign,
  RefreshCw,
  SlidersHorizontal,
  UsersRound,
  type LucideIcon,
} from 'lucide-react';
import { RadioGroup } from 'radix-ui';
import { useCallback, useState, type ComponentType } from 'react';
import { matches, SearchField } from '@/components/ui/SearchField';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
import { useLive } from '@/hooks/useLive';
import { useSettings } from '@/hooks/useSettings';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import { NumberField, PickerField, Section, ToggleField } from './fields';
import { MascotSection } from './MascotSection';
import { PriceSection } from './PriceSection';
import { RemindersSection } from './RemindersSection';
import { SyncSection } from './SyncSection';

const INTERVALS = [30, 60, 120, 240, 480];
const GAPS = [30, 60, 120, 300];
const ZOOMS = [0.9, 1, 1.1, 1.25, 1.5];
const LEVELS = [50, 60, 70, 75, 80, 85, 90, 95];

type Tab = {
  icon: LucideIcon;
  /** Hanya kategori yang terbuka yang dimuat, jadi maskot 3D tidak digambar saat tidak dilihat. */
  content: ComponentType;
  /** Pengaturan di dalamnya, untuk pencarian. */
  labels: Key[];
};

const TABS = {
  general: {
    icon: SlidersHorizontal,
    content: GeneralTab,
    labels: [
      'settings.language',
      'settings.theme',
      'settings.hideEmails',
      'settings.taskbar',
      'settings.autostart',
      'settings.closeToTray',
      'settings.checkUpdates',
      'updates.notify',
      'settings.zoom',
      'settings.reduceMotion',
      'settings.taskbarShows',
      'settings.export',
      'settings.import',
    ],
  },
  sync: {
    icon: RefreshCw,
    content: SyncSection,
    labels: ['sync.now', 'sync.every', 'sync.sources', 'sync.openFolder', 'sync.readAgain'],
  },
  accounts: {
    icon: UsersRound,
    content: CheckSection,
    labels: ['settings.autoCheck', 'settings.interval', 'settings.gap', 'settings.pauseOnMetered'],
  },
  alerts: {
    icon: Bell,
    content: NotifySection,
    labels: [
      'settings.notify',
      'settings.warn',
      'settings.critical',
      'settings.notifyResets',
      'settings.budget',
      'settings.notifyBudget',
      'settings.notifyContext',
      'settings.notifyWeekly',
      'settings.notifyFinished',
    ],
  },
  reminders: {
    icon: AlarmClock,
    content: RemindersSection,
    labels: [
      'reminders.bedtime',
      'reminders.prayer',
      'reminders.city',
      'reminders.own',
      'mascot.weather',
    ],
  },
  prices: {
    icon: CircleDollarSign,
    content: PriceSection,
    labels: ['prices.sync', 'prices.auto', 'prices.yours', 'prices.add'],
  },
  mascot: {
    icon: Cat,
    content: MascotSection,
    labels: [
      'mascot.when',
      'mascot.kind',
      'mascot.coat',
      'mascot.size',
      'mascot.follows',
      'mascot.walk',
      'mascot.desk',
      'mascot.talks',
      'mascot.ai',
      'mascot.make',
    ],
  },
} satisfies Record<string, Tab>;
export type SettingsTab = keyof typeof TABS;
const NAMES = Object.keys(TABS) as SettingsTab[];

type Props = {
  open: boolean;
  tab: SettingsTab;
  onTab: (tab: SettingsTab) => void;
  onClose: () => void;
};

function GeneralTab() {
  return (
    <>
      <DisplaySection />
      <AppSection />
      <BackupSection />
    </>
  );
}

export function SettingsDialog({ open, tab, onTab, onClose }: Props) {
  const { t } = useText();
  const { error } = useSettings();
  const [query, setQuery] = useState('');
  const { content: Content } = TABS[tab];
  const found = NAMES.map((name) => ({
    name,
    labels: query.trim()
      ? TABS[name].labels
          .map((key) => t(key))
          .filter((label) => matches(query.trim(), label, t(`settingsTab.${name}`)))
      : [],
  })).filter((one) => !query.trim() || one.labels.length > 0);

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={t('settings.title')}
      note={error ? t('settings.saveFailed', { error }) : t('settings.saved')}
      aside={
        <div className="grid gap-3">
          <SearchField label={t('settings.search')} value={query} onChange={setQuery} fill />
          <RadioGroup.Root
            aria-label={t('settings.sections')}
            value={tab}
            onValueChange={(next) => onTab(next as SettingsTab)}
            orientation="vertical"
            className="grid gap-0.5"
          >
            {found.map(({ name, labels }) => {
              const Icon = TABS[name].icon;
              return (
                <RadioGroup.Item
                  key={name}
                  value={name}
                  className="grid w-full grid-cols-[auto_1fr] items-center gap-x-3 rounded-lg px-3 py-2 text-left transition-colors hover:bg-sunken data-[state=checked]:bg-selected"
                >
                  <Icon aria-hidden className="size-4 text-muted" />
                  <span className="font-medium">{t(`settingsTab.${name}`)}</span>
                  {labels.slice(0, 3).map((label) => (
                    <span key={label} className="col-start-2 truncate text-xs text-muted">
                      {label}
                    </span>
                  ))}
                </RadioGroup.Item>
              );
            })}
          </RadioGroup.Root>
          {found.length === 0 && <p className="px-3 text-muted">{t('palette.empty')}</p>}
        </div>
      }
    >
      <div
        key={tab}
        className="transition duration-200 starting:translate-y-1 starting:opacity-0 [&_[data-rows]>*+*]:border-t [&_[data-rows]>*+*]:pt-4"
      >
        <Content />
      </div>
    </Modal>
  );
}

function DisplaySection() {
  const { t, f } = useText();
  const { settings, update } = useSettings();
  return (
    <Section title={t('settings.display')}>
      <PickerField
        label={t('settings.language')}
        value={settings.language}
        options={[
          { value: 'id', label: 'Bahasa Indonesia' },
          { value: 'en', label: 'English' },
        ]}
        onChange={(language) => update({ language })}
      />
      <PickerField
        label={t('settings.theme')}
        value={settings.theme}
        options={(['system', 'light', 'dark'] as const).map((value) => ({
          value,
          label: t(`theme.${value}`),
        }))}
        onChange={(theme) => update({ theme })}
      />
      <PickerField
        label={t('settings.zoom')}
        value={settings.zoom}
        options={ZOOMS.map((value) => ({ value, label: f.wholePercent(value) }))}
        onChange={(zoom) => update({ zoom })}
      />
      <ToggleField
        label={t('settings.reduceMotion')}
        hint={t('settings.reduceMotionHint')}
        checked={settings.reduceMotion}
        onChange={(reduceMotion) => update({ reduceMotion })}
      />
      <ToggleField
        label={t('settings.hideEmails')}
        hint={t('settings.hideEmailsHint')}
        checked={settings.hideEmails}
        onChange={(hideEmails) => update({ hideEmails })}
      />
    </Section>
  );
}

function CheckSection() {
  const { t } = useText();
  const { settings, update } = useSettings();
  const minutes = (count: number) =>
    count < 60 ? t('unit.minutes', { count }) : t('unit.hours', { count: count / 60 });
  return (
    <Section title={t('settings.checks')}>
      <ToggleField
        label={t('settings.autoCheck')}
        hint={t('settings.autoCheckHint')}
        checked={settings.autoCheck}
        onChange={(autoCheck) => update({ autoCheck })}
      />
      <PickerField
        label={t('settings.interval')}
        value={settings.intervalMinutes}
        options={INTERVALS.map((value) => ({ value, label: minutes(value) }))}
        onChange={(intervalMinutes) => update({ intervalMinutes })}
      />
      <PickerField
        label={t('settings.gap')}
        value={settings.gapSeconds}
        options={GAPS.map((value) => ({
          value,
          label: value < 60 ? t('unit.seconds', { count: value }) : minutes(value / 60),
        }))}
        onChange={(gapSeconds) => update({ gapSeconds })}
      />
      <ToggleField
        label={t('settings.pauseOnMetered')}
        hint={t('settings.pauseOnMeteredHint')}
        checked={settings.pauseOnMetered}
        onChange={(pauseOnMetered) => update({ pauseOnMetered })}
      />
    </Section>
  );
}

function NotifySection() {
  const { t, f } = useText();
  const { settings, update } = useSettings();
  const levels = (allowed: (value: number) => boolean) =>
    LEVELS.filter(allowed).map((value) => ({ value, label: f.wholePercent(value / 100) }));
  return (
    <Section title={t('settings.notifications')}>
      <ToggleField
        label={t('settings.notify')}
        checked={settings.notify}
        onChange={(notify) => update({ notify })}
      />
      <PickerField
        label={t('settings.warn')}
        value={settings.warnPercent}
        options={levels((value) => value < settings.criticalPercent)}
        onChange={(warnPercent) => update({ warnPercent })}
      />
      <PickerField
        label={t('settings.critical')}
        value={settings.criticalPercent}
        options={levels((value) => value > settings.warnPercent)}
        onChange={(criticalPercent) => update({ criticalPercent })}
      />
      <ToggleField
        label={t('settings.notifyResets')}
        hint={t('settings.notifyResetsHint')}
        checked={settings.notifyResets}
        onChange={(notifyResets) => update({ notifyResets })}
      />
      <NumberField
        label={t('settings.budget')}
        hint={t('settings.budgetHint')}
        value={settings.monthlyBudget}
        onChange={(monthlyBudget) => update({ monthlyBudget })}
      />
      <ToggleField
        label={t('settings.notifyBudget')}
        checked={settings.notifyBudget}
        onChange={(notifyBudget) => update({ notifyBudget })}
      />
      <ToggleField
        label={t('settings.notifyContext')}
        hint={t('settings.notifyContextHint')}
        checked={settings.notifyContext}
        onChange={(notifyContext) => update({ notifyContext })}
      />
      <ToggleField
        label={t('settings.notifyWeekly')}
        hint={t('settings.notifyWeeklyHint')}
        checked={settings.notifyWeekly}
        onChange={(notifyWeekly) => update({ notifyWeekly })}
      />
      <ToggleField
        label={t('settings.notifyFinished')}
        hint={t('settings.notifyFinishedHint')}
        checked={settings.notifyFinished}
        onChange={(notifyFinished) => update({ notifyFinished })}
      />
    </Section>
  );
}

function AppSection() {
  const { t } = useText();
  const { settings, update } = useSettings();
  const load = useCallback(() => api.autostart(), []);
  const autostart = useLive(load);
  return (
    <Section title={t('settings.app')}>
      <ToggleField
        label={t('settings.taskbar')}
        hint={t('settings.taskbarHint')}
        checked={settings.taskbar}
        onChange={(taskbar) => update({ taskbar })}
      />
      {settings.taskbar && (
        <PickerField
          label={t('settings.taskbarShows')}
          value={settings.taskbarShows}
          options={(['tokens', 'cost'] as const).map((value) => ({
            value,
            label: t(`taskbarShows.${value}`),
          }))}
          onChange={(taskbarShows) => update({ taskbarShows })}
        />
      )}
      <ToggleField
        label={t('settings.autostart')}
        hint={t('settings.autostartHint')}
        checked={autostart.data ?? false}
        onChange={(enabled) => void api.setAutostart(enabled).finally(autostart.reload)}
      />
      <ToggleField
        label={t('settings.closeToTray')}
        hint={t('settings.closeToTrayHint')}
        checked={settings.closeToTray}
        onChange={(closeToTray) => update({ closeToTray })}
      />
      <ToggleField
        label={t('settings.checkUpdates')}
        hint={t('settings.checkUpdatesHint')}
        checked={settings.checkUpdates}
        onChange={(checkUpdates) => update({ checkUpdates })}
      />
      <ToggleField
        label={t('updates.notify')}
        hint={t('updates.notifyHint')}
        checked={settings.notifyUpdates}
        onChange={(notifyUpdates) => update({ notifyUpdates })}
      />
    </Section>
  );
}

function BackupSection() {
  const { t } = useText();
  const [note, setNote] = useState('');
  const run = (work: Promise<string>) =>
    void work.then(setNote, () => setNote(t('settings.importFailed')));
  return (
    <Section title={t('settings.backup')} hint={t('settings.backupHint')}>
      <div className="flex flex-wrap items-center gap-2">
        <Button
          onClick={() =>
            run(
              api
                .exportSettings()
                .then((path) => (path ? t('breakdown.exported', { path }) : ''))
                .catch((error: unknown) => t('settings.saveFailed', { error: String(error) })),
            )
          }
        >
          {t('settings.export')}
        </Button>
        <Button
          onClick={() =>
            run(api.importSettings().then((used) => (used ? t('settings.imported') : '')))
          }
        >
          {t('settings.import')}
        </Button>
        <p role="status" className="min-w-0 text-xs text-muted">
          {note}
        </p>
      </div>
    </Section>
  );
}
