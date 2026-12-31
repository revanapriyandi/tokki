import { listen } from '@tauri-apps/api/event';
import { X } from 'lucide-react';
import { MotionConfig } from 'motion/react';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { ContextView } from '@/components/context/ContextView';
import { ConnectDialog } from '@/components/connections/ConnectDialog';
import { ReviewDialog } from '@/components/connections/ReviewDialog';
import { ConnectionsView } from '@/components/connections/ConnectionsView';
import { Opening } from '@/components/Opening';
import { CommandPalette, projectAction, type PaletteGroup } from '@/components/CommandPalette';
import { Header, RANGES, showsUsage as isUsage, VIEWS, type View } from '@/components/Header';
import { OverviewView } from '@/components/overview/OverviewView';
import { StatusBar } from '@/components/StatusBar';
import { LimitsView } from '@/components/limits/LimitsView';
import { SessionDialog, type SessionKey } from '@/components/session/SessionDialog';
import { SettingsDialog, type SettingsTab } from '@/components/settings/SettingsDialog';
import { ShortcutsDialog } from '@/components/ShortcutsDialog';
import { Button } from '@/components/ui/Button';
import { ListSkeleton, UsageSkeleton } from '@/components/ui/Loading';
import { Notice } from '@/components/ui/Notice';
import { UsageView } from '@/components/usage/UsageView';
import { useLive } from '@/hooks/useLive';
import { SettingsContext, useSettings, useSettingsStore } from '@/hooks/useSettings';
import { useScrollMark } from '@/hooks/useScrollMark';
import { usePaletteKey } from '@/hooks/usePaletteKey';
import { useStored } from '@/hooks/useStored';
import { useShortcuts } from '@/hooks/useShortcuts';
import { useIsDark, useTheme } from '@/hooks/useTheme';
import { createText, TextContext, useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Filter } from '@/lib/types';

export function App() {
  const { settings, error, update } = useSettingsStore();
  useScrollMark();
  useTheme(settings?.theme, settings?.language);
  useEffect(() => {
    document.documentElement.style.zoom = String(settings?.zoom ?? 1);
    document.documentElement.toggleAttribute('data-still', settings?.reduceMotion ?? false);
  }, [settings?.zoom, settings?.reduceMotion]);
  const text = useMemo(() => createText(settings?.language ?? 'id'), [settings?.language]);

  if (!settings) return error && <p className="p-6">{text.t('app.failed', { error })}</p>;
  return (
    <SettingsContext value={{ settings, error, update }}>
      <TextContext value={text}>
        <MotionConfig reducedMotion={settings.reduceMotion ? 'always' : 'user'}>
          <Opening />
          <Dashboard />
        </MotionConfig>
      </TextContext>
    </SettingsContext>
  );
}

function Dashboard() {
  const { t, f } = useText();
  const { settings, update } = useSettings();
  const isDark = useIsDark(settings.theme);
  const toggleTaskbar = useCallback(
    () => void update({ taskbar: !settings.taskbar }),
    [settings.taskbar, update],
  );
  const [view, setView] = useStored<View>('view', VIEWS, 'overview');
  const [days, setDays] = useStored('days', RANGES, '7');
  const [scope, setScope] = useState<Omit<Filter, 'days'>>({
    day: null,
    tool: null,
    project: null,
    model: null,
  });
  const filter = useMemo<Filter>(() => ({ ...scope, days: Number(days) }), [scope, days]);
  const [palette, setPalette] = useState(false);
  const [dialog, setDialog] = useState<'settings' | 'shortcuts' | 'connect' | 'review' | null>(
    null,
  );
  const [session, setSession] = useState<SessionKey | null>(null);
  const [tab, setTab] = useState<SettingsTab>('general');
  const [reviewed, setReviewed] = useState(false);

  const loadSummary = useCallback(() => api.summary(filter), [filter]);
  const usage = useLive(loadSummary, 'usage-changed');
  const accounts = useLive(api.accounts, 'accounts-changed');
  const connections = useLive(api.connections);

  const changeFilter = useCallback(
    ({ days: range, ...change }: Partial<Filter>) => {
      if (range !== undefined) setDays(String(range) as (typeof RANGES)[number]);
      // Model milik alat lain hanya akan menghasilkan halaman kosong.
      const reset = change.tool !== undefined && change.model === undefined ? { model: null } : {};
      setScope((before) => ({ ...before, ...reset, ...change }));
    },
    [setDays],
  );
  const openUsage = useCallback(
    (change: Partial<Filter>) => {
      setView('tokens');
      changeFilter(change);
    },
    [setView, changeFilter],
  );
  const reloadConnections = connections.reload;
  const refresh = useCallback(() => {
    void api.rescan();
    reloadConnections();
  }, [reloadConnections]);

  /** Rentang yang lebih pendek atau lebih panjang dari sekarang. */
  const stepRange = useCallback(
    (step: number) => {
      const next = RANGES[RANGES.indexOf(days) + step];
      if (next) changeFilter({ days: Number(next), day: null });
    },
    [days, changeFilter],
  );
  const shortcuts = useMemo(
    () => ({
      ...Object.fromEntries(VIEWS.map((name, index) => [String(index + 1), () => setView(name)])),
      r: refresh,
      n: () => setDialog('connect'),
      c: () => void api.check(null),
      e: () => void api.exportCsv(filter),
      m: () => void api.mascotToggle(),
      t: toggleTaskbar,
      '[': () => stepRange(-1),
      ']': () => stepRange(1),
      '/': () => setPalette(true),
      ',': () => setDialog('settings'),
      '?': () => setDialog('shortcuts'),
      Escape: () => changeFilter({ day: null }),
    }),
    [refresh, changeFilter, setView, stepRange, filter, toggleTaskbar],
  );
  useShortcuts(shortcuts);
  usePaletteKey(useCallback(() => setPalette((open) => !open), []));

  // Klik di pratinjau atau maskot membuka jendela ini langsung di tempat yang dimaksud.
  useEffect(() => {
    const go = () =>
      void api.takeDestination().then((destination) => {
        if (!destination) return;
        if (destination.view === 'settings') return setDialog('settings');
        setView(destination.view);
        setDialog(null);
        changeFilter({
          tool: destination.tool,
          project: null,
          model: null,
          day: destination.day,
        });
      });
    go();
    const subscription = listen('navigate', go);
    return () => void subscription.then((stop) => stop());
  }, [setView, changeFilter]);

  const pending = accounts.data?.filter((account) => account.status === 'pending') ?? [];
  // Terbuka sendiri hanya sebelum ada keputusan apa pun. Setelah itu cukup pengingat di Koneksi.
  const firstTime =
    !reviewed && pending.length > 0 && accounts.data!.every((account) => account.allowed === null);
  const closeReview = () => {
    setReviewed(true);
    setDialog(null);
  };

  const showUsage = (change: Partial<Filter>) => {
    if (!isUsage(view)) setView('tokens');
    changeFilter(change);
  };
  const groups: PaletteGroup[] = [
    {
      title: t('view.label'),
      actions: VIEWS.map((name, index) => ({
        id: name,
        label: t(`view.${name}`),
        keys: String(index + 1),
        run: () => setView(name),
      })),
    },
    {
      title: t('palette.actions'),
      actions: [
        { id: 'connect', label: t('connections.add'), keys: 'N', run: () => setDialog('connect') },
        { id: 'check', label: t('limits.checkAll'), keys: 'C', run: () => void api.check(null) },
        { id: 'refresh', label: t('app.refresh'), keys: 'R', run: refresh },
        {
          id: 'export',
          label: t('breakdown.export'),
          keys: 'E',
          run: () => void api.exportCsv(filter),
        },
        { id: 'mascot', label: t('mascot.toggle'), keys: 'M', run: () => void api.mascotToggle() },
        { id: 'taskbar', label: t('taskbar.toggle'), keys: 'T', run: toggleTaskbar },
        {
          id: 'theme',
          label: t(isDark ? 'theme.toLight' : 'theme.toDark'),
          run: () => void update({ theme: isDark ? 'light' : 'dark' }),
        },
        { id: 'settings', label: t('app.settings'), keys: ',', run: () => setDialog('settings') },
        {
          id: 'shortcuts',
          label: t('app.shortcuts'),
          keys: '?',
          run: () => setDialog('shortcuts'),
        },
      ],
    },
    {
      title: t('filter.range'),
      actions: RANGES.map((range) => ({
        id: `range:${range}`,
        label: t(`range.${range}`),
        run: () => showUsage({ days: Number(range), day: null }),
      })),
    },
    {
      title: t('filter.project'),
      actions: (usage.data?.projectOptions ?? []).map((path) =>
        projectAction(path, () => showUsage({ project: path })),
      ),
    },
  ];

  const showsUsage = isUsage(view);
  const setPrices = () => {
    setTab('prices');
    setDialog('settings');
  };
  const source = showsUsage ? usage : accounts;
  const loading = source.loading || (view === 'connections' && connections.loading);
  const waiting = !source.data && !source.error;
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
        pending={pending.length}
        onSettings={() => setDialog('settings')}
        onShortcuts={() => setDialog('shortcuts')}
        onMascot={() => void api.mascotToggle()}
        filter={filter}
        onFilter={changeFilter}
        projects={usage.data?.projectOptions ?? []}
        models={usage.data?.modelOptions ?? []}
        loading={loading}
        onSearch={() => setPalette(true)}
        onRefresh={refresh}
      />
      <main id="main" tabIndex={-1} className="flex-1 overflow-y-auto outline-none">
        <div
          key={view === 'tokens' || view === 'cost' ? 'usage' : view}
          className="mx-auto grid max-w-7xl gap-6 px-8 pt-5 pb-7"
        >
          {failure.error && view !== 'context' && (
            <Notice action={<Button onClick={failure.reload}>{t('app.retry')}</Button>}>
              <span role="alert">{t('app.failed', { error: failure.error })}</span>
            </Notice>
          )}
          {waiting && view !== 'context' && (showsUsage ? <UsageSkeleton /> : <ListSkeleton />)}
          {showsUsage && filter.day && (
            <Button className="justify-self-start" onClick={() => changeFilter({ day: null })}>
              <X aria-hidden className="size-4" />
              {t('filter.backToRange', {
                day: f.weekday(new Date(`${filter.day}T00:00`).getTime()),
              })}
            </Button>
          )}
          {view === 'overview' && usage.data && usage.data.totals.tokens > 0 && (
            <OverviewView
              summary={usage.data}
              filter={filter}
              loading={usage.loading}
              onFilter={changeFilter}
              accounts={accounts.data ?? []}
              onView={setView}
              onReview={() => setDialog('review')}
              onSession={setSession}
              onSetPrices={setPrices}
              onSetBudget={() => {
                setTab('alerts');
                setDialog('settings');
              }}
            />
          )}
          {showsUsage && usage.data && (view !== 'overview' || usage.data.totals.tokens === 0) && (
            <UsageView
              summary={usage.data}
              measure={view === 'cost' ? 'cost' : 'tokens'}
              filter={filter}
              loading={usage.loading}
              onFilter={changeFilter}
              onSetPrices={setPrices}
            />
          )}
          {view === 'limits' && accounts.data && (
            <LimitsView accounts={accounts.data} onConnections={() => setView('connections')} />
          )}
          {view === 'context' && (
            <ContextView
              summary={usage.data}
              filter={filter}
              onSession={setSession}
              onUsage={openUsage}
            />
          )}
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
      <StatusBar onTool={(tool) => showUsage({ tool, project: null })} />
      <CommandPalette open={palette} onOpenChange={setPalette} groups={groups} />
      <SettingsDialog
        open={dialog === 'settings'}
        tab={tab}
        onTab={setTab}
        onClose={() => setDialog(null)}
      />
      <ConnectDialog
        open={dialog === 'connect'}
        accounts={accounts.data ?? []}
        onClose={() => setDialog(null)}
      />
      <ReviewDialog
        open={(firstTime || dialog === 'review') && pending.length > 0}
        accounts={pending}
        onClose={closeReview}
      />
      <SessionDialog
        session={session}
        onClose={() => setSession(null)}
        onProject={(project, tool) => {
          setSession(null);
          setView('tokens');
          changeFilter(project ? { project } : { tool });
        }}
      />
      <ShortcutsDialog open={dialog === 'shortcuts'} onClose={() => setDialog(null)} />
    </div>
  );
}
