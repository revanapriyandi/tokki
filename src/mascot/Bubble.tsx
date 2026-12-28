import { X } from 'lucide-react';
import { Button } from '@/components/ui/Button';
import { windowName } from '@/components/limits/windowName';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { highest } from '@/lib/limits';
import { toolName } from '@/lib/tools';
import type { Account, Summary } from '@/lib/types';

type Props = { accounts: Account[]; today: Summary | null; now: number; onClose: () => void };

export function Bubble({ accounts, today, now, onClose }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  return (
    <section
      aria-label={t('mascot.title')}
      className="relative mx-1.5 mb-2 grid gap-3 rounded-2xl border bg-raised p-4 shadow-lg transition duration-200 starting:translate-y-2 starting:opacity-0"
    >
      <header className="flex items-start justify-between">
        <p>
          <strong className="text-xl font-semibold">{f.compact(today?.totals.tokens ?? 0)}</strong>{' '}
          <span className="text-muted">{t('mascot.today')}</span>
          <span className="block text-xs text-muted">{f.money(today?.totals.cost ?? 0)}</span>
        </p>
        <Button
          variant="icon"
          className="-mt-1 -mr-1"
          aria-label={t('app.close')}
          onClick={onClose}
        >
          <X aria-hidden className="size-4" />
        </Button>
      </header>
      {accounts.length === 0 && <p className="text-muted">{t('mascot.noAccounts')}</p>}
      {accounts.slice(0, 2).map((account) => {
        const limit = highest(account, now);
        if (!limit) return null;
        const color =
          limit.used >= settings.criticalPercent
            ? 'bad'
            : limit.used >= settings.warnPercent
              ? 'warn'
              : 'good';
        return (
          <div key={account.id} className="text-xs">
            <p className="flex justify-between gap-2">
              <span className="truncate font-medium">
                {toolName(account.tool)}, {windowName(t, limit).toLowerCase()}
              </span>
              <span className="tabular-nums">{f.wholePercent(limit.used / 100)}</span>
            </p>
            <span
              aria-hidden
              className="mt-1 block h-1.5 overflow-hidden rounded-full"
              style={{ background: `color-mix(in oklab, var(--${color}-fill) 24%, var(--bg))` }}
            >
              <span
                className="block h-full rounded-full"
                style={{
                  width: `${Math.min(100, limit.used)}%`,
                  background: `var(--${color}-fill)`,
                }}
              />
            </span>
          </div>
        );
      })}
      <footer className="flex gap-2">
        <Button className="flex-1" onClick={() => void api.showMain()}>
          {t('mascot.open')}
        </Button>
        <Button variant="quiet" onClick={() => void api.mascotDismiss()}>
          {t('mascot.hide')}
        </Button>
      </footer>
    </section>
  );
}
