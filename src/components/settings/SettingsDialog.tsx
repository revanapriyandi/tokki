import { useCallback } from 'react';
import { Modal } from '@/components/ui/Modal';
import { useLive } from '@/hooks/useLive';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { NumberField, PickerField, Section, ToggleField } from './fields';
import { MascotSection } from './MascotSection';
import { PriceSection } from './PriceSection';

const INTERVALS = [30, 60, 120, 240, 480];
const GAPS = [30, 60, 120, 300];
const LEVELS = [50, 60, 70, 75, 80, 85, 90, 95];

export function SettingsDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useText();
  const { error } = useSettings();
  return (
    <Modal
      open={open}
      onClose={onClose}
      title={t('settings.title')}
      note={error ? t('settings.saveFailed', { error }) : t('settings.saved')}
    >
      <DisplaySection />
      <MascotSection />
      <CheckSection />
      <NotifySection />
      <PriceSection />
      <AppSection />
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
    </Section>
  );
}
