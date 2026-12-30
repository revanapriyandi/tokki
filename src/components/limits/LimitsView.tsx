import { useState } from 'react';
import { EmptyState } from '@/components/ui/EmptyState';
import { Button } from '@/components/ui/Button';
import { Notice } from '@/components/ui/Notice';
import { useLiveTools } from '@/hooks/useLiveTools';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { highest, isCurrent, isRequested } from '@/lib/limits';
import { nth } from '@/lib/motion';
import { toolName } from '@/lib/tools';
import type { Account } from '@/lib/types';
import { LiveDot } from '@/components/LiveTools';
import { AccountLimits } from './AccountLimits';
import { AccountStrip } from './AccountStrip';
import { windowName } from './windowName';

type Props = { accounts: Account[]; onConnections: () => void };

/** Alat berlangganan yang sedang bekerja, tetapi akunnya belum disambungkan. */
function Unlinked({ accounts, onConnections }: Props) {
  const { t } = useText();
  const tools = useLiveTools()
    .map((one) => one.tool)
    .filter((tool) => ['claude', 'codex', 'copilot'].includes(tool))
    .filter((tool) => !accounts.some((one) => one.tool === tool && one.active && one.allowed));
  const connect = (tool: string) => {
    // Akun yang sudah ditemukan cukup disetujui. Selain itu, pengguna masuk dulu.
    const found = accounts.find((one) => one.tool === tool && one.active);
    if (found && ['pending', 'declined'].includes(found.status)) void api.decide([found.id], []);
    else onConnections();
  };
  return tools.map((tool) => (
    <Notice
      key={tool}
      action={<Button onClick={() => connect(tool)}>{t('connections.connect')}</Button>}
    >
      {t('limits.unlinked', { tool: toolName(tool) })}
    </Notice>
  ));
}

export function LimitsView({ accounts, onConnections }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const now = useNow();
  const queued = accounts.filter(isRequested).length;

  const known = accounts
    .filter((account) => account.allowed && account.limits.some((limit) => isCurrent(limit, now)))
    .toSorted((a, b) => (highest(b, now)?.used ?? -1) - (highest(a, now)?.used ?? -1));
  const live = useLiveTools().map((one) => one.tool);
  const isLive = (account: Account) => live.includes(account.tool);
  // Akun yang alatnya sedang bekerja didahulukan.
  const inUse = known
    .filter((account) => account.active)
    .toSorted((a, b) => Number(isLive(b)) - Number(isLive(a)));
  const others = known.filter((account) => !account.active);
  // Kalimat utama tetap tentang akun yang paling mendesak, bukan yang paling baru dipakai.
  const top = known.find((account) => account.active) ?? others[0];
  const limit = top && highest(top, now);
  const hidden = accounts.filter(
    (account) => account.allowed && account.origin !== 'key' && !known.includes(account),
  ).length;

  if (known.length === 0) {
    return (
      <>
        <Unlinked accounts={accounts} onConnections={onConnections} />
        <EmptyState cat="calm" title={t('limits.empty')} hint={t('limits.emptyHint')}>
          {accounts.some((account) => account.checkable) && (
            <Button onClick={() => void api.check(null)}>{t('limits.checkAll')}</Button>
          )}
          <Button variant="solid" onClick={onConnections}>
            {t('limits.openConnections')}
          </Button>
        </EmptyState>
      </>
    );
  }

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
    <div className="scenes grid gap-9">
      <Unlinked accounts={accounts} onConnections={onConnections} />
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
      <InUse accounts={inUse} live={live} now={now} />
      <Others accounts={others} now={now} />
    </div>
  );
}

type GroupProps = { accounts: Account[]; now: number };

function InUse({ accounts, live, now }: GroupProps & { live: string[] }) {
  const { t } = useText();
  if (accounts.length === 0) return null;
  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">{t('limits.inUse')}</h2>
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,380px),1fr))] gap-3">
        {accounts.map((account, index) => (
          <li
            key={account.id}
            style={nth(index)}
            className="rise rounded-xl border p-5 transition hover:border-edge hover:shadow-lg"
          >
            {live.includes(account.tool) && (
              <p className="mb-3 flex items-center gap-2 text-xs font-medium text-good">
                <LiveDot />
                {t('live.now')}
              </p>
            )}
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
