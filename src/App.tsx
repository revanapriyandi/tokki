import { X } from 'lucide-react';
import { MotionConfig } from 'motion/react';
import { useCallback, useMemo, useState } from 'react';
import { ConnectDialog } from '@/components/connections/ConnectDialog';
import { ReviewDialog } from '@/components/connections/ReviewDialog';
import { ConnectionsView } from '@/components/connections/ConnectionsView';
import { Header, VIEWS, type View } from '@/components/Header';
import { LimitsView } from '@/components/limits/LimitsView';
import { SettingsDialog } from '@/components/settings/SettingsDialog';
import { ShortcutsDialog } from '@/components/ShortcutsDialog';
import { Button } from '@/components/ui/Button';
import { Notice } from '@/components/ui/Notice';
import { UsageView } from '@/components/usage/UsageView';
import { useLive } from '@/hooks/useLive';
import { SettingsContext, useSettingsStore } from '@/hooks/useSettings';
import { useScrollMark } from '@/hooks/useScrollMark';
import { useShortcuts } from '@/hooks/useShortcuts';
import { useTheme } from '@/hooks/useTheme';
import { createText, TextContext, useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Filter } from '@/lib/types';

export function App() {
  const { settings, error, update } = useSettingsStore();
  useScrollMark();
  useTheme(settings?.theme, settings?.language);
  const text = useMemo(() => createText(settings?.language ?? 'id'), [settings?.language]);

  if (!settings) return error && <p className="p-6">{text.t('app.failed', { error })}</p>;
  return (
    <SettingsContext value={{ settings, error, update }}>
      <TextContext value={text}>
        <MotionConfig reducedMotion="user">
          <Dashboard />
        </MotionConfig>
      </TextContext>
    </SettingsContext>
  );
}

function Dashboard() {
  const { t, f } = useText();
  const [view, setView] = useState<View>('tokens');
  const [filter, setFilter] = useState<Filter>({ days: 7, day: null, tool: null, project: null });
  const [dialog, setDialog] = useState<'settings' | 'shortcuts' | 'connect' | 'review' | null>(
    null,
  );
  const [reviewed, setReviewed] = useState(false);

  const loadSummary = useCallback(() => api.summary(filter), [filter]);
  const usage = useLive(loadSummary, 'usage-changed');
  const accounts = useLive(api.accounts, 'accounts-changed');
  const connections = useLive(api.connections);

  const changeFilter = useCallback(
    (change: Partial<Filter>) => setFilter((before) => ({ ...before, ...change })),
    [],
  );
  const reloadConnections = connections.reload;
  const refresh = useCallback(() => {
    void api.rescan();
    reloadConnections();
  }, [reloadConnections]);

  const shortcuts = useMemo(
    () => ({
      ...Object.fromEntries(VIEWS.map((name, index) => [String(index + 1), () => setView(name)])),
      r: refresh,
      ',': () => setDialog('settings'),
      '?': () => setDialog('shortcuts'),
      Escape: () => changeFilter({ day: null }),
    }),
    [refresh, changeFilter],
  );
  useShortcuts(shortcuts);

  const pending = accounts.data?.filter((account) => account.status === 'pending') ?? [];
  // Terbuka sendiri hanya sebelum ada keputusan apa pun. Setelah itu cukup pengingat di Koneksi.
  const firstTime =
    !reviewed && pending.length > 0 && accounts.data!.every((account) => account.allowed === null);
  const closeReview = () => {
    setReviewed(true);
    setDialog(null);
  };

  const showsUsage = view === 'tokens' || view === 'cost';
  const failure = showsUsage
    ? usage
    : view === 'limits'
      ? accounts
      : accounts.error
        ? accounts
        : connections;

  return (
    <div className="flex h-full flex-col">
      <a
        href="#main"
        className="absolute top-2 left-2 z-50 -translate-y-16 rounded-md bg-ink px-3 py-1.5 text-bg focus:translate-y-0"
      >
        {t('app.skip')}
      </a>
      <Header
        view={view}
        onView={setView}
        filter={filter}
        onFilter={changeFilter}
        projects={usage.data?.projectOptions ?? []}
        onRefresh={refresh}
        onSettings={() => setDialog('settings')}
        onShortcuts={() => setDialog('shortcuts')}
      />
      <main id="main" tabIndex={-1} className="flex-1 overflow-y-auto outline-none">
        <div className="mx-auto grid max-w-6xl gap-6 px-6 py-8">
          {failure.error && (
            <Notice action={<Button onClick={failure.reload}>{t('app.retry')}</Button>}>
              <span role="alert">{t('app.failed', { error: failure.error })}</span>
            </Notice>
          )}
          {showsUsage && filter.day && (
            <Button className="justify-self-start" onClick={() => changeFilter({ day: null })}>
              <X aria-hidden className="size-4" />
              {t('filter.backToRange', {
                day: f.weekday(new Date(`${filter.day}T00:00`).getTime()),
              })}
            </Button>
          )}
          {showsUsage && usage.data && (
            <UsageView
              summary={usage.data}
              measure={view}
              filter={filter}
              loading={usage.loading}
              onFilter={changeFilter}
              onSetPrices={() => setDialog('settings')}
            />
          )}
          {view === 'limits' && accounts.data && <LimitsView accounts={accounts.data} />}
          {view === 'connections' && accounts.data && (
            <ConnectionsView
              accounts={accounts.data}
              connections={connections.data}
              onConnect={() => setDialog('connect')}
              onReview={() => setDialog('review')}
            />
          )}
        </div>
      </main>
      <SettingsDialog open={dialog === 'settings'} onClose={() => setDialog(null)} />
      <ConnectDialog open={dialog === 'connect'} onClose={() => setDialog(null)} />
      <ReviewDialog
        open={(firstTime || dialog === 'review') && pending.length > 0}
        accounts={pending}
        onClose={closeReview}
      />
      <ShortcutsDialog open={dialog === 'shortcuts'} onClose={() => setDialog(null)} />
    </div>
  );
}
