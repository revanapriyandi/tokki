import { useEffect, useState } from 'react';
import { AccountName, useEmail } from '@/components/AccountName';
import { Button } from '@/components/ui/Button';
import { Toggle } from '@/components/ui/Toggle';
import { useNow } from '@/hooks/useNow';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import type { Account } from '@/lib/types';
import { DisconnectDialog } from './DisconnectDialog';
import { STATUS } from './status';
import { useConnect } from './useConnect';

/** Cek yang tidak terjawab dalam waktu ini dianggap selesai agar tombol tidak macet. */
const CHECK_TIMEOUT = 30_000;

export function AccountRow({ account, paused }: { account: Account; paused: boolean }) {
  const { t, f } = useText();
  const now = useNow();
  const email = useEmail();
  const [checkingSince, setCheckingSince] = useState<number | null>(null);
  const checking = checkingSince !== null && (account.checkedAt ?? 0) < checkingSince;
  const { icon: Icon, color } = STATUS[account.status];
  const name = email(account.email);
  const unusable = account.status === 'disabled' || account.status === 'signedOut';

  useEffect(() => {
    if (checkingSince === null) return;
    const timer = setTimeout(() => setCheckingSince(null), CHECK_TIMEOUT);
    return () => clearTimeout(timer);
  }, [checkingSince]);

  const hint = t(hintKey(account), {
    source: account.source,
    time:
      account.status === 'rateLimited'
        ? account.nextAt
          ? f.relative(account.nextAt, now)
          : ''
        : account.expiresAt
          ? f.dateTime(account.expiresAt)
          : '',
  });
  const next =
    !paused && account.autoCheck && account.checkable && account.nextAt
      ? account.nextAt <= now
        ? t('connections.soon')
        : t('connections.next', { time: f.relative(account.nextAt, now) })
      : null;

  const check = () => {
    setCheckingSince(Date.now());
    void api.check(account.id);
  };

  return (
    <li className="grid items-center gap-x-6 gap-y-2 border-b py-3 md:grid-cols-[minmax(0,1.1fr)_minmax(0,1.5fr)_8.5rem_auto]">
      <AccountName account={account} />
      <div className="flex min-w-0 gap-2.5">
        <Icon aria-hidden className={`mt-0.5 size-4 shrink-0 ${color}`} />
        <div className="min-w-0">
          <p className="font-medium">{t(`status.${account.status}`)}</p>
          <p className="text-xs text-pretty text-muted">{hint}</p>
        </div>
      </div>
      <div className="text-xs text-muted">
        <p>
          {account.checkedAt
            ? t('connections.lastCheck', { time: f.relative(account.checkedAt, now) })
            : t('connections.never')}
        </p>
        {next && <p>{next}</p>}
      </div>
      <div className="flex items-center gap-3 md:justify-self-end">
        {account.allowed && (
          <Toggle
            checked={account.autoCheck && !unusable}
            disabled={unusable}
            label={t('connections.autoFor', { account: name })}
            onChange={(enabled) => void api.setAutoCheck(account.id, enabled)}
          />
        )}
        <MainAction account={account} name={name} checking={checking} onCheck={check} />
        {account.allowed && <DisconnectDialog account={account} name={name} />}
      </div>
    </li>
  );
}

/** Kunci API dan login lewat Tokki punya langkah perbaikan yang berbeda dari login bawaan. */
function hintKey({ status, origin }: Account): Key {
  if (origin === 'key' && (status === 'connected' || status === 'rejected'))
    return `statusHint.${status}Key`;
  if (origin === 'login' && (status === 'expired' || status === 'rejected'))
    return 'statusHint.expiredLogin';
  if (origin === 'github') {
    if (status === 'connected') return 'statusHint.connectedGithub';
    if (status === 'rejected' || status === 'signedOut') return 'statusHint.rejectedGithub';
  }
  return `statusHint.${status}`;
}

type ActionProps = { account: Account; name: string; checking: boolean; onCheck: () => void };

/** Satu tindakan yang paling dibutuhkan akun pada keadaannya sekarang. */
function MainAction({ account, name, checking, onCheck }: ActionProps) {
  const { t } = useText();
  const connect = useConnect();
  if (!account.allowed && (account.status === 'pending' || account.status === 'declined')) {
    return (
      <Button
        className="w-28"
        aria-label={t('connections.connectFor', { account: name })}
        onClick={() => void api.decide([account.id], [])}
      >
        {t('connections.connect')}
      </Button>
    );
  }
  if (account.origin === 'login' && ['expired', 'rejected', 'signedOut'].includes(account.status)) {
    return (
      <Button
        className="w-28"
        disabled={connect.busy}
        title={connect.message}
        aria-label={t('connections.signInFor', { account: name })}
        onClick={() =>
          void connect.run(
            account.tool,
            () => api.connectLogin(account.tool, account.id),
            t('connect.waiting'),
          )
        }
      >
        {t('connections.signIn')}
      </Button>
    );
  }
  return (
    <Button
      className="w-28"
      disabled={!account.checkable || checking}
      aria-label={t('connections.checkFor', { account: name })}
      onClick={onCheck}
    >
      {t(checking ? 'connections.checking' : 'connections.check')}
    </Button>
  );
}
