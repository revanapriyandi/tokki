import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { ListSkeleton } from '@/components/ui/Loading';
import { Toggle } from '@/components/ui/Toggle';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useProgress } from '@/hooks/useProgress';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { toolName } from '@/lib/tools';
import { PickerField, Section } from './fields';

const SCAN_SECONDS = [10, 30, 60, 300];

/** Kapan setiap data terakhir disamakan dengan sumbernya, dan apa saja yang dibaca. */
export function SyncSection() {
  const { t, f } = useText();
  const { settings, update } = useSettings();
  const now = useNow();
  const progress = useProgress();
  const { data: status, reload } = useLive(api.syncStatus, 'usage-changed');
  const [syncing, setSyncing] = useState(false);
  const [failed, setFailed] = useState(false);
  const busy = syncing || (progress?.scanning ?? false);

  const run = (work: Promise<unknown>) => {
    setSyncing(true);
    setFailed(false);
    work.then(reload, () => setFailed(true)).finally(() => setSyncing(false));
  };
  const setSource = (tool: string, enabled: boolean) =>
    update({
      disabledSources: enabled
        ? settings.disabledSources.filter((one) => one !== tool)
        : [...settings.disabledSources, tool],
    });
  const ago = (time: number | null | undefined) => (time ? f.relative(time, now) : t('sync.never'));

  return (
    <>
      <Section title={t('sync.title')}>
        <dl className="grid grid-cols-3 gap-4">
          {[
            [t('sync.logs'), ago(progress?.finishedAt)],
            [t('sync.prices'), ago(status?.pricesUpdatedAt)],
            [t('sync.accounts'), ago(status?.accountsCheckedAt)],
          ].map(([label, value]) => (
            <div key={label}>
              <dt className="text-xs text-muted">{label}</dt>
              <dd className="font-medium">{value}</dd>
            </div>
          ))}
        </dl>
        <div className="flex items-center gap-3">
          <Button
            variant="solid"
            busy={busy}
            onClick={() => run(Promise.all([api.rescan(), api.refreshPrices()]))}
          >
            {t('sync.now')}
          </Button>
          <p role="status" className="text-xs text-pretty text-muted">
            {t(failed ? 'sync.failed' : 'sync.nowHint')}
          </p>
        </div>
        <PickerField
          label={t('sync.every')}
          value={settings.scanSeconds}
          options={SCAN_SECONDS.map((value) => ({
            value,
            label:
              value < 60
                ? t('unit.seconds', { count: value })
                : t('unit.minutes', { count: value / 60 }),
          }))}
          onChange={(scanSeconds) => update({ scanSeconds })}
        />
      </Section>
      <Section title={t('sync.sources')} hint={t('sync.sourcesHint')}>
        {!status && <ListSkeleton rows={5} title={false} />}
        <ul className="border-t">
          {status?.sources.map((source) => (
            <li key={source.tool} className="flex items-center gap-4 border-b py-2.5">
              <div className="min-w-0 flex-1">
                <p className="font-medium">{toolName(source.tool)}</p>
                <p className="truncate text-xs text-muted" title={source.location}>
                  {source.requests > 0
                    ? t('sync.source', {
                        count: f.number(source.requests),
                        time: ago(source.lastUsed),
                      })
                    : t(source.present ? 'sync.unused' : 'sync.absent')}
                </p>
              </div>
              <Toggle
                checked={!settings.disabledSources.includes(source.tool)}
                label={t('sync.read', { tool: toolName(source.tool) })}
                onChange={(enabled) => setSource(source.tool, enabled)}
              />
            </li>
          ))}
        </ul>
      </Section>
      <Section
        title={t('sync.data')}
        hint={status ? t('sync.dataHint', { size: f.bytes(status.databaseBytes) }) : undefined}
      >
        <div className="flex gap-2">
          <Button onClick={() => void api.openDataFolder()}>{t('sync.openFolder')}</Button>
          <Button disabled={busy} onClick={() => run(api.readEverythingAgain())}>
            {t('sync.readAgain')}
          </Button>
        </div>
      </Section>
    </>
  );
}
