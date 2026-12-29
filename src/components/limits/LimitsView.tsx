import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { highest, isCurrent, isRequested } from '@/lib/limits';
import { toolName } from '@/lib/tools';
import type { Account } from '@/lib/types';
import { AccountLimits } from './AccountLimits';
import { AccountStrip } from './AccountStrip';
import { windowName } from './windowName';

export function LimitsView({ accounts }: { accounts: Account[] }) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const now = useNow();
  const queued = accounts.filter(isRequested).length;

  const known = accounts
    .filter((account) => account.allowed && account.limits.some((limit) => isCurrent(limit, now)))
    .toSorted((a, b) => (highest(b, now)?.used ?? -1) - (highest(a, now)?.used ?? -1));
  const inUse = known.filter((account) => account.active);
  const others = known.filter((account) => !account.active);
  const top = inUse[0] ?? others[0];
  const limit = top && highest(top, now);
  const hidden = accounts.filter((account) => account.allowed).length - known.length;

  const headline = () => {
    if (!top || !limit) return t('limits.none');
    if (limit.used < settings.warnPercent) {
      return t(top.active ? 'limits.calm' : 'limits.calmAll', {
        percent: f.wholePercent(settings.warnPercent / 100),
      });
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
            {queued > 0
              ? t('limits.queued', { count: f.number(queued) })
              : hidden > 0 && t('limits.hidden', { count: f.number(hidden) })}
          </p>
        </div>
        <Button
          disabled={!accounts.some((account) => account.checkable)}
          onClick={() => void api.check(null)}
        >
          {t('limits.checkAll')}
        </Button>
      </header>
      <InUse accounts={inUse} now={now} />
      <Others accounts={others} now={now} />
    </div>
  );
}

type GroupProps = { accounts: Account[]; now: number };

function InUse({ accounts, now }: GroupProps) {
  const { t } = useText();
  if (accounts.length === 0) return null;
  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">{t('limits.inUse')}</h2>
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,380px),1fr))] gap-3">
        {accounts.map((account) => (
          <li
            key={account.id}
            className="rounded-xl border p-5 transition hover:border-edge hover:shadow-lg"
          >
            <AccountLimits account={account} now={now} />
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Akun yang belum terpakai sama sekali diringkas menjadi satu baris, karena isinya selalu 0%. */
function Others({ accounts, now }: GroupProps) {
  const { t, f } = useText();
  const [open, setOpen] = useState(false);
  if (accounts.length === 0) return null;
  const used = accounts.filter((account) => highest(account, now)!.used > 0);
  const unused = accounts.length - used.length;
  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">{t('limits.others')}</h2>
      <ul className="border-t">
        {(open ? accounts : used).map((account) => (
          <AccountStrip key={account.id} account={account} now={now} />
        ))}
      </ul>
      {unused > 0 && (
        <Button
          variant="quiet"
          className="mt-2"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          {open ? t('breakdown.less') : t('limits.unused', { count: f.number(unused) })}
        </Button>
      )}
    </section>
  );
}
