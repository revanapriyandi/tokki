import { useState } from 'react';
import { SwitchDialog } from '@/components/connections/SwitchDialog';
import { AccountName, useEmail } from '@/components/AccountName';
import { Expand } from '@/components/ui/Expand';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { highest } from '@/lib/limits';
import type { Account } from '@/lib/types';
import { AccountLimits } from './AccountLimits';
import { Bar, levelColor } from './MiniMeter';
import { windowName } from './windowName';

/** Akun cadangan dalam satu baris. Semua limitnya terlihat setelah dibuka. */
export function AccountStrip({ account, now }: { account: Account; now: number }) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const email = useEmail();
  const [open, setOpen] = useState(false);
  const limit = highest(account, now)!;
  return (
    <li className="border-b">
      <div className="grid items-center gap-x-6 py-2.5 grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)_11rem_auto]">
        <AccountName account={account} />
        <div className="text-xs">
          <p className="flex justify-between gap-2">
            <span className="truncate text-muted">{windowName(t, limit)}</span>
            <span className="font-medium tabular-nums">{f.wholePercent(limit.used / 100)}</span>
          </p>
          <Bar used={limit.used} color={levelColor(limit.used, settings)} />
        </div>
        <p className="text-right text-xs text-muted">
          {limit.resetsAt !== null && t('limits.resets', { time: f.relative(limit.resetsAt, now) })}
        </p>
        <div className="flex w-19 justify-end gap-3">
          {account.switchable && <SwitchDialog account={account} name={email(account.email)} />}
          <Expand open={open} label={email(account.email)} onToggle={() => setOpen(!open)} />
        </div>
      </div>
      {open && (
        <div className="mb-3 rounded-lg bg-sunken p-4 transition duration-200 starting:-translate-y-1 starting:opacity-0">
          <AccountLimits account={account} now={now} />
        </div>
      )}
    </li>
  );
}
