import { useState } from 'react';
import { AccountName } from '@/components/AccountName';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import type { Account } from '@/lib/types';
import { LimitMeter } from './LimitMeter';

const VISIBLE = 3;

export function AccountLimits({ account, now }: { account: Account; now: number }) {
  const { t, f } = useText();
  const [expanded, setExpanded] = useState(false);
  const limits = expanded ? account.limits : account.limits.slice(0, VISIBLE);
  const latest = account.limits.reduce((a, b) => (a.observedAt > b.observedAt ? a : b));
  const origin = { api: '', log: t('limits.fromLog'), cache: t('limits.fromCache') }[latest.origin];

  return (
    <article className="grid h-full content-start gap-5">
      <AccountName account={account} heading />
      {limits.map((limit) => (
        <LimitMeter
          key={limit.window}
          limit={limit}
          points={account.history[limit.window] ?? []}
          now={now}
        />
      ))}
      <footer className="flex flex-wrap items-center justify-between gap-2 text-xs text-muted">
        <span>
          {t('limits.observed', { time: f.relative(latest.observedAt, now) })} {origin}
        </span>
        {account.limits.length > VISIBLE && (
          <Button variant="quiet" aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
            {expanded ? t('breakdown.less') : t('breakdown.all', { count: account.limits.length })}
          </Button>
        )}
      </footer>
    </article>
  );
}
