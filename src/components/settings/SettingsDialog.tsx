import {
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
import { Modal } from '@/components/ui/Modal';
import { useLive } from '@/hooks/useLive';
import { useSettings } from '@/hooks/useSettings';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import { NumberField, PickerField, Section, ToggleField } from './fields';
import { MascotSection } from './MascotSection';
import { PriceSection } from './PriceSection';
import { SyncSection } from './SyncSection';

const INTERVALS = [30, 60, 120, 240, 480];
const GAPS = [30, 60, 120, 300];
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
    labels: ['settings.notify', 'settings.warn', 'settings.critical', 'settings.budget'],
  },
  prices: {
    icon: CircleDollarSign,
    content: PriceSection,
    labels: ['settings.updatePrices', 'settings.pricesNow', 'settings.prices'],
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
  const { t } = useText();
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
      <NumberField
        label={t('settings.budget')}
        hint={t('settings.budgetHint')}
        value={settings.monthlyBudget}
        onChange={(monthlyBudget) => update({ monthlyBudget })}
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
