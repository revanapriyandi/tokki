import { getCurrentWindow } from '@tauri-apps/api/window';
import { useCallback, useEffect, useRef, useState, type PointerEvent } from 'react';
import { useLive } from '@/hooks/useLive';
import { useLiveTools } from '@/hooks/useLiveTools';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { hasReward } from '@/lib/level';
import { highest } from '@/lib/limits';
import { Bubble } from './Bubble';
import { feeling, followed } from './emotion';
import { natureOf } from './natures';
import { useStage } from './useStage';
import { useTalk } from './useTalk';
import { useTemper } from './useTemper';
import { useWander } from './useWander';

/** Geseran sependek ini masih dianggap klik. */
const DRAG_PIXELS = 4;
const LOOK_MS = 120;
/** Windows tidak melaporkan akhir geseran, jadi dianggap selesai setelah jendela diam selama ini. */
const SETTLE_MS = 400;
const TODAY = { days: 1, day: null, tool: null, project: null, model: null };
/** Tinggi maskot dalam piksel, sepadan dengan `mascot.rs`. */
const HEIGHT = { small: 139, medium: 202, large: 278 };
/** Alat yang mencatat pemakaian selama ini terakhir dianggap sedang bekerja. */
const WORKING_MS = 2 * 60_000;

export function Mascot() {
  const { t } = useText();
  const { settings } = useSettings();
  const now = useNow();
  const [open, setOpen] = useState(false);
  const [hovered, setHovered] = useState(false);
  const pressed = useRef<{ x: number; y: number } | null>(null);
  const dragging = useRef(false);
  const last = useRef<{ x: number; y: number } | null>(null);
  const loadToday = useCallback(() => api.summary(TODAY), []);
  const accounts = useLive(api.accounts, 'accounts-changed');
  const today = useLive(loadToday, 'usage-changed');
  const nature = natureOf(settings.mascotKind);
  const { data: level } = useLive(api.mascotLevel, 'usage-changed');
  // Topi dan payungnya mengikuti jam dan cuaca, jadi dilihat lagi setiap menit.
  const gear = useLive(api.mascotGear, 'mascot-changed');
  const { reload: dressAgain } = gear;
  useEffect(() => {
    const timer = setInterval(dressAgain, 60_000);
    return () => clearInterval(timer);
  }, [dressAgain, settings]);
  const { canvas, stage, still } = useStage({
    ...settings,
    worn: gear.data ?? '',
    twirls: hasReward(level, 'spin'),
    onReady: api.mascotReady,
  });
  const { reaction, react, poke, pet, lift, carried, drop } = useTemper(nature.habit);

  const tools = useLiveTools();
  const live = tools.map((one) => one.tool);
  const working = tools.some((one) => now - one.lastUsed < WORKING_MS);
  const watched = followed(accounts.data ?? [], settings.mascotAccount, live);
  const unknown = live.filter((tool) => !watched.some((account) => account.tool === tool));
  const [first = 0, second = 0] = watched.map((account) => highest(account, now)?.used ?? 0);
  const quiet = today.data?.buckets
    .slice(-2)
    .every((bucket) => Object.keys(bucket.tools).length === 0);
  const { emotion: felt, mood } = feeling(watched, settings, quiet ?? false, now);
  const emotion = reaction ?? (hovered && (felt === 'calm' || felt === 'sleep') ? 'curious' : felt);

  const [speech, speak] = useTalk(settings, nature.habit, !open && felt !== 'sleep', hovered);

  useWander(
    stage,
    settings.mascotWalk && !still && !open && !hovered && !reaction && felt !== 'sleep',
    nature.habit,
  );

  useEffect(() => {
    if (!stage) return;
    Object.assign(stage.state, { mood, emotion, working, levels: [first / 100, second / 100] });
    if (still) stage.start(false);
  }, [stage, still, mood, emotion, working, first, second]);

  useEffect(() => {
    if (!stage || still) return;
    const timer = setInterval(() => {
      void api.mascotLook().then((look) => {
        if (look) stage.state.look = { x: look[0], y: look[1] };
      });
    }, LOOK_MS);
    return () => clearInterval(timer);
  }, [stage, still]);

  // Sesekali menguap bosan bila lama tidak diajak bermain.
  useEffect(() => {
    if (felt !== 'calm' || open) return;
    const timer = setInterval(() => react('bored', 4000), nature.habit.bored * 1000);
    return () => clearInterval(timer);
  }, [felt, open, react, nature]);

  useEffect(() => {
    let timer = 0;
    const subscription = getCurrentWindow().onMoved(() => {
      if (open) return;
      if (dragging.current) carried();
      clearTimeout(timer);
      timer = window.setTimeout(() => {
        const wasDragged = dragging.current;
        dragging.current = false;
        void (async () => {
          if (wasDragged && settings.mascotDesk && !still) await api.mascotFall();
          if (wasDragged) {
            stage?.land();
            drop();
          }
          await api.mascotMoved();
        })();
      }, SETTLE_MS);
    });
    return () => {
      clearTimeout(timer);
      void subscription.then((stop) => stop());
    };
  }, [open, carried, drop, stage, still, settings.mascotDesk]);

  const toggle = useCallback((next: boolean) => {
    setOpen(next);
    void api.mascotOpen(next);
  }, []);

  useEffect(() => {
    if (!open) return;
    const close = () => toggle(false);
    const onKeyDown = (event: KeyboardEvent) => event.key === 'Escape' && close();
    addEventListener('blur', close);
    addEventListener('keydown', onKeyDown);
    return () => {
      removeEventListener('blur', close);
      removeEventListener('keydown', onKeyDown);
    };
  }, [open, toggle]);

  const onPointerMove = (event: PointerEvent) => {
    const point = { x: event.clientX, y: event.clientY };
    const from = pressed.current;
    if (from && Math.hypot(point.x - from.x, point.y - from.y) >= DRAG_PIXELS) {
      pressed.current = null;
      dragging.current = true;
      if (open) toggle(false);
      lift();
      stage?.lift();
      speak('lifted');
      void api.mascotDrag();
    } else if (!from && last.current) {
      pet(Math.hypot(point.x - last.current.x, point.y - last.current.y));
    }
    last.current = point;
  };

  return (
    <main className="flex h-full flex-col justify-end overflow-hidden select-none">
      {open && (
        <Bubble
          kind={settings.mascotKind}
          chats={settings.mascotAi !== 'off'}
          state={mood === 'calm' && working ? 'working' : mood}
          accounts={watched}
          unknown={unknown}
          today={today.data}
          now={now}
          onClose={() => toggle(false)}
        />
      )}
      {speech && !open && (
        <p
          role="status"
          className="mx-auto mb-1 max-w-60 rounded-2xl border bg-raised px-3.5 py-2.5 text-pretty shadow-lg transition duration-200 starting:opacity-0"
        >
          {speech}
        </p>
      )}
      <button
        type="button"
        aria-label={t('mascot.label')}
        aria-expanded={open}
        title={open ? undefined : t('mascot.hint')}
        className="mx-auto block min-h-0 w-full shrink-0 rounded-2xl outline-offset-[-4px]"
        style={{ height: HEIGHT[settings.mascotSize] }}
        onPointerEnter={() => setHovered(true)}
        onPointerLeave={() => {
          setHovered(false);
          pressed.current = null;
          last.current = null;
        }}
        onPointerDown={(event) => (pressed.current = { x: event.clientX, y: event.clientY })}
        onPointerMove={onPointerMove}
        onClick={() => {
          pressed.current = null;
          stage?.poke();
          poke();
          toggle(!open);
        }}
      >
        <canvas ref={canvas} aria-hidden className="pointer-events-none mx-auto size-full" />
      </button>
    </main>
  );
}
