import { Plus, Trash } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Button } from '@/components/ui/Button';
import { Picker } from '@/components/ui/Picker';
import { useLive } from '@/hooks/useLive';
import { useSettings } from '@/hooks/useSettings';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import type { Reminder } from '@/lib/types';
import { PickerField, Section, ToggleField } from './fields';

const BEDTIMES = ['', '21:00', '22:00', '22:30', '23:00', '23:30', '00:00'];
const BEFORE = [0, 5, 10, 15, 30];
const DAYS = ['daily', 'workdays', 'weekend', 'once'] as const;
const PRAYERS = ['fajr', 'dhuhr', 'asr', 'maghrib', 'isha'] as const;
const MOST = 30;

/** Istirahat dan keadaan laptop hanya ada di Windows, karena sistem lain tidak memberi tahu keadaannya. */
export function RemindersSection() {
  const { t } = useText();
  const { settings, update } = useSettings();
  const { data } = useLive(api.prayerTimes, 'settings-changed');
  const [cities, times] = data ?? [[settings.city], []];
  return (
    <>
      <Section title={t('settingsTab.reminders')} hint={t('reminders.hint')}>
        <PickerField
          label={t('reminders.bedtime')}
          value={settings.bedtime || 'off'}
          options={BEDTIMES.map((time) => ({
            value: time || 'off',
            label: time ? time.replace(':', '.') : t('reminders.off'),
          }))}
          onChange={(time) => update({ bedtime: time === 'off' ? '' : time })}
        />
        <ToggleField
          label={t('reminders.prayer')}
          hint={t('reminders.prayerHint')}
          checked={settings.prayer}
          onChange={(prayer) => update({ prayer })}
        />
        <PickerField
          label={t('reminders.city')}
          value={settings.city}
          options={cities.map((city) => ({ value: city, label: city }))}
          onChange={(city) => update({ city })}
        />
        {settings.prayer && (
          <PickerField
            label={t('reminders.before')}
            value={settings.prayerBefore}
            options={BEFORE.map((count) => ({
              value: count,
              label: count ? t('unit.minutes', { count }) : t('reminders.onTime'),
            }))}
            onChange={(prayerBefore) => update({ prayerBefore })}
          />
        )}
        {settings.prayer && times.length > 0 && (
          <dl className="grid grid-cols-5 rounded-[10px] bg-sunken px-4 py-3">
            {PRAYERS.map((name, index) => (
              <div key={name}>
                <dt className="text-xs text-muted">{t(`prayer.${name}`)}</dt>
                <dd className="font-medium tabular-nums">{times[index]}</dd>
              </div>
            ))}
          </dl>
        )}
      </Section>
      <Own reminders={settings.reminders} onChange={(reminders) => update({ reminders })} />
    </>
  );
}

type OwnProps = { reminders: Reminder[]; onChange: (reminders: Reminder[]) => void };

function Own({ reminders, onChange }: OwnProps) {
  const { t } = useText();
  const [text, setText] = useState('');
  const [time, setTime] = useState('');
  const [days, setDays] = useState<Reminder['days']>('daily');
  const add = (event: FormEvent) => {
    event.preventDefault();
    onChange([...reminders, { id: String(Date.now()), text: text.trim(), time, days }]);
    setText('');
    setTime('');
  };
  const field = 'h-8 rounded-md border border-edge bg-transparent px-3 placeholder:text-muted';
  return (
    <Section title={t('reminders.own')} hint={t('reminders.ownHint')}>
      <form className="flex items-center gap-2" onSubmit={add}>
        <input
          required
          pattern=".*\S.*"
          maxLength={120}
          aria-label={t('reminders.text')}
          placeholder={t('reminders.text')}
          value={text}
          onChange={(event) => setText(event.target.value)}
          className={`${field} min-w-0 flex-1`}
        />
        <input
          required
          type="time"
          aria-label={t('reminders.time')}
          value={time}
          onChange={(event) => setTime(event.target.value)}
          className={field}
        />
        <Picker
          label={t('reminders.days')}
          value={days}
          options={DAYS.map((value) => ({ value, label: t(`reminders.${value}` as Key) }))}
          onChange={(next) => setDays(next as Reminder['days'])}
        />
        <Button type="submit" disabled={reminders.length >= MOST}>
          <Plus aria-hidden className="size-4" />
          {t('reminders.add')}
        </Button>
      </form>
      {reminders.length > 0 && (
        <ul className="divide-y">
          {reminders.map((one) => (
            <li key={one.id} className="flex h-12 items-center gap-4">
              <span className="w-10 font-medium tabular-nums">{one.time.replace(':', '.')}</span>
              <span className="min-w-0 flex-1 truncate">{one.text}</span>
              <span className="text-xs text-muted">{t(`reminders.${one.days}`)}</span>
              <Button
                variant="icon"
                aria-label={t('reminders.remove', { text: one.text })}
                onClick={() => onChange(reminders.filter(({ id }) => id !== one.id))}
              >
                <Trash aria-hidden className="size-4" />
              </Button>
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}
