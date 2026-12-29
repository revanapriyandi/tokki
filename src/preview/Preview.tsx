import { listen } from '@tauri-apps/api/event';
import clsx from 'clsx';
import { useCallback, useEffect, useRef, useState, type PointerEvent } from 'react';
import { MiniMeter } from '@/components/limits/MiniMeter';
import { Button } from '@/components/ui/Button';
import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { isoDay } from '@/lib/format';
import { highest, isCurrent } from '@/lib/limits';
import { toolColor, toolName } from '@/lib/tools';
import type { Summary } from '@/lib/types';

/** Garis tepi atas dan bawah pembungkusnya. */
const BORDERS = 2;
const TOP_MODELS = 3;
const TOP_ACCOUNTS = 3;

/** Ringkasan hari ini yang terbuka dari taskbar atau menu bar. */
export function Preview() {
  const { t, f } = useText();
  const now = useNow();
  const day = isoDay(now);
  const load = useCallback(() => api.summary({ days: 1, day, tool: null, project: null }), [day]);
  const { data: today, error } = useLive(load, 'usage-changed');
  const { data: accounts } = useLive(api.accounts, 'accounts-changed');
  const panel = useRef<HTMLElement>(null);
  const [open, setOpen] = useState(false);
  const [upward, setUpward] = useState(true);
  const ready = (today !== null || error !== null) && accounts !== null;

  // Jendelanya mengikuti tinggi isi, dan baru ditampilkan setelah datanya ada.
  useEffect(() => {
    if (!ready || !panel.current) return;
    const element = panel.current;
    const observer = new ResizeObserver(() => {
      api.previewFit(element.offsetHeight + BORDERS).then(
        (up) => {
          setUpward(up);
          setOpen(true);
        },
        // Jendelanya sudah ditutup sebelum sempat tampil.
        () => undefined,
      );
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [ready]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => event.key === 'Escape' && void api.previewClose();
    addEventListener('keydown', onKeyDown);
    return () => removeEventListener('keydown', onKeyDown);
  }, []);

  useEffect(() => {
    const subscription = listen('preview-closing', () => setOpen(false));
    return () => void subscription.then((stop) => stop());
  }, []);

  if (!ready) return null;
  const measured = accounts
    .filter((account) => account.allowed && highest(account, now))
    .toSorted(
      (a, b) =>
        Number(b.active) - Number(a.active) || highest(b, now)!.used - highest(a, now)!.used,
    );
  // Akun cadangan hanya disebut bila tidak ada akun yang sedang dipakai.
  const active = measured.filter((account) => account.active);
  const shown = (active.length > 0 ? active : measured).slice(0, TOP_ACCOUNTS);

  return (
    <div className="h-full p-3">
      <div
        className={clsx(
          'h-full overflow-y-auto overscroll-contain rounded-xl border bg-raised shadow-[0_4px_12px_rgb(0_0_0/0.35)]',
          'transition duration-[130ms] ease-out',
          !open && 'opacity-0',
          !open && (upward ? 'translate-y-2' : '-translate-y-2'),
        )}
      >
        <main ref={panel} className="grid gap-4 p-4">
          <header>
            <h1 className="flex items-baseline justify-between gap-3">
              <span className="text-3xl font-semibold tracking-tight">
                {f.compact(today?.totals.tokens ?? 0)}
              </span>
              <span className="text-base font-medium tabular-nums">
                {f.money(today?.totals.cost ?? 0)}
              </span>
            </h1>
            <p className="flex justify-between gap-3 text-xs text-muted">
              <span>{t('preview.today')}</span>
              <span>{t('usage.cost')}</span>
            </p>
          </header>
          {error && <p role="alert">{t('app.failed', { error })}</p>}
          {today && today.totals.tokens > 0 && <Usage today={today} now={now} />}
          <section className="grid gap-3 border-t pt-3">
            <h2 className="font-semibold">{t('view.limits')}</h2>
            {shown.length === 0 && <p className="text-xs text-muted">{t('limits.none')}</p>}
            {shown.flatMap((account) =>
              account.limits
                .filter((limit) => isCurrent(limit, now))
                .slice(0, TOP_ACCOUNTS)
                .map((limit) => (
                  <MiniMeter
                    key={`${account.id}|${limit.window}`}
                    tool={account.tool}
                    limit={limit}
                    showReset
                  />
                )),
            )}
          </section>
          <Button onClick={() => void api.showMain()}>{t('mascot.open')}</Button>
        </main>
      </div>
    </div>
  );
}

function Usage({ today, now }: { today: Summary; now: number }) {
  const { t, f } = useText();
  const hours = today.buckets.map(({ start, tools }) => ({
    start,
    tokens: Object.values(tools).reduce((sum, tool) => sum + tool.tokens, 0),
  }));
  const peak = hours.reduce((top, hour) => (hour.tokens > top.tokens ? hour : top));
  const [touched, setTouched] = useState<number | null>(null);
  const hour = touched === null ? null : hours[touched];
  /** Jari atau kursor bisa digeser di sepanjang grafik. */
  const pick = (event: PointerEvent<HTMLDivElement>) => {
    const area = event.currentTarget.getBoundingClientRect();
    const index = Math.floor(((event.clientX - area.left) / area.width) * hours.length);
    setTouched(Math.min(hours.length - 1, Math.max(0, index)));
  };
  const busiest = t('preview.busiest', { time: f.time(peak.start), value: f.compact(peak.tokens) });
  return (
    <>
      <div>
        <div
          role="img"
          aria-label={busiest}
          className="flex h-12 touch-none items-end gap-0.5"
          onPointerDown={pick}
          onPointerMove={pick}
          onPointerLeave={() => setTouched(null)}
        >
          {hours.map((hour, index) => (
            <span
              key={hour.start}
              data-mark
              className={clsx(
                'min-h-0.5 flex-1 rounded-sm transition-opacity',
                touched !== null && touched !== index && 'opacity-40',
              )}
              style={{
                height: `${(hour.tokens / peak.tokens) * 100}%`,
                background: hour.start > now ? 'var(--line)' : 'var(--activity)',
              }}
            />
          ))}
        </div>
        <p className="mt-1 text-xs text-muted">
          {hour ? `${f.time(hour.start)}: ${f.compact(hour.tokens)}` : busiest}
        </p>
      </div>
      <ul className="grid gap-1.5">
        {today.tools.map((tool) => (
          <li key={tool.tool} className="flex items-center gap-2 tabular-nums">
            <span
              aria-hidden
              data-mark
              className="size-2.5 rounded-full"
              style={{ background: toolColor(tool.tool) }}
            />
            <span className="mr-auto font-medium">{toolName(tool.tool)}</span>
            <span>{f.compact(tool.tokens)}</span>
            <span className="w-20 text-right text-muted">{f.money(tool.cost)}</span>
          </li>
        ))}
      </ul>
      <ul aria-label={t('breakdown.model')} className="grid gap-1 border-t pt-3 text-xs">
        {today.models.slice(0, TOP_MODELS).map((model) => (
          <li key={`${model.tool}/${model.name}`} className="flex gap-2 tabular-nums">
            <span className="mr-auto truncate">{model.name}</span>
            <span>{f.compact(model.tokens)}</span>
            <span className="w-20 text-right text-muted">
              {f.percent(model.tokens / today.totals.tokens)}
            </span>
          </li>
        ))}
      </ul>
    </>
  );
}
