import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { highest, isCurrent } from '@/lib/limits';
import { toolName } from '@/lib/tools';
import type { Account } from '@/lib/types';
import { AccountLimits } from './AccountLimits';
import { windowName } from './windowName';

export function LimitsView({ accounts }: { accounts: Account[] }) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const now = useNow();
  const [queued, setQueued] = useState(false);

  const known = accounts
    .filter((account) => account.allowed && account.limits.some((limit) => isCurrent(limit, now)))
    .toSorted((a, b) => (highest(b, now)?.used ?? -1) - (highest(a, now)?.used ?? -1));
  const inUse = known.filter((account) => account.active);
  const others = known.filter((account) => !account.active);
  const top = inUse[0];
  const limit = top && highest(top, now);
  const hidden = accounts.filter((account) => account.allowed).length - known.length;

  const headline = () => {
    if (!top || !limit) return t('limits.none');
    if (limit.used < settings.warnPercent) {
      return t('limits.calm', { percent: f.wholePercent(settings.warnPercent / 100) });
    }
    return t('limits.highest', {
      tool: toolName(top.tool),
      window: windowName(t, limit).toLowerCase(),
      percent: f.wholePercent(limit.used / 100),
    });
  };

  return (
    <div className="grid gap-9">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div className="max-w-2xl">
          <h1 className="text-[28px] leading-tight font-semibold tracking-tight">{headline()}</h1>
          <p role="status" className="mt-1.5 text-muted">
            {queued
              ? t('limits.queued')
              : hidden > 0 && t('limits.hidden', { count: f.number(hidden) })}
          </p>
        </div>
        <Button onClick={() => void api.check(null).then(() => setQueued(true))}>
          {t('limits.checkAll')}
        </Button>
      </header>
      <Group title={t('limits.inUse')} accounts={inUse} now={now} large />
      <Group title={t('limits.others')} accounts={others} now={now} />
    </div>
  );
}

type GroupProps = { title: string; accounts: Account[]; now: number; large?: boolean };

function Group({ title, accounts, now, large }: GroupProps) {
  if (accounts.length === 0) return null;
  const width = large ? 380 : 290;
  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">{title}</h2>
      <ul
        className="grid gap-3"
        style={{ gridTemplateColumns: `repeat(auto-fill, minmax(min(100%, ${width}px), 1fr))` }}
      >
        {accounts.map((account) => (
          <li key={account.id} className="rounded-xl border p-5">
            <AccountLimits account={account} now={now} />
          </li>
        ))}
      </ul>
    </section>
  );
}
