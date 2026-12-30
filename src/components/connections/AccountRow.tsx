import { useEffect, useState } from 'react';
import { AccountName, useEmail } from '@/components/AccountName';
import { Button } from '@/components/ui/Button';
import { Expand, Facts } from '@/components/ui/Expand';
import { Toggle } from '@/components/ui/Toggle';
import { windowName } from '@/components/limits/windowName';
import { useNow } from '@/hooks/useNow';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import { isCurrent, isRequested } from '@/lib/limits';
import { nth } from '@/lib/motion';
import type { Account } from '@/lib/types';
import { Modal } from '@/components/ui/Modal';
import { toolName } from '@/lib/tools';
import { DisconnectDialog } from './DisconnectDialog';
import { LoginWaiting } from './LoginWaiting';
import { SwitchDialog } from './SwitchDialog';
import { STATUS } from './status';
import { useConnect } from './useConnect';

/** Cek yang tidak terjawab dalam waktu ini dianggap selesai agar tombol tidak macet. */
const CHECK_TIMEOUT = 30_000;

type RowProps = { account: Account; paused: boolean; order: number };

export function AccountRow({ account, paused, order }: RowProps) {
  const { t, f } = useText();
  const now = useNow();
  const email = useEmail();
  const [open, setOpen] = useState(false);
  const [checkingSince, setCheckingSince] = useState<number | null>(null);
  const checking = checkingSince !== null && (account.checkedAt ?? 0) < checkingSince;
  const { icon: Icon, color } = STATUS[account.status];
  const name = email(account.email);
  const saved = account.tool === 'antigravity';
  const unusable = account.status === 'disabled' || account.status === 'signedOut' || saved;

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
    (isRequested(account) || (!paused && account.autoCheck && account.checkable)) && account.nextAt
      ? account.nextAt <= now
        ? t('connections.soon')
        : t('connections.next', { time: f.relative(account.nextAt, now) })
      : null;

  const check = () => {
    setCheckingSince(Date.now());
    void api.check(account.id);
  };

  return (
    <li className="rise border-b" style={nth(order)}>
      <div className="grid items-center gap-x-6 gap-y-2 py-3 grid-cols-[minmax(0,1fr)_minmax(0,1.6fr)_23rem]">
        <AccountName account={account} />
        <div className="flex min-w-0 gap-2.5">
          <Icon aria-hidden className={`mt-0.5 size-4 shrink-0 ${color}`} />
          <div className="min-w-0">
            <p className="truncate">
              <span className="font-medium">{t(`status.${account.status}`)}</span>
              <span className="text-xs text-muted">
                {account.checkedAt &&
                  ` · ${t('connections.lastCheck', { time: f.relative(account.checkedAt, now) })}`}
                {next && ` · ${next}`}
              </span>
            </p>
            <p className="text-xs text-pretty text-muted">{hint}</p>
          </div>
        </div>
        <div className="flex items-center gap-3 justify-self-end">
          {account.allowed && (
            <Toggle
              checked={account.autoCheck && !unusable}
              disabled={unusable}
              label={t('connections.autoFor', { account: name })}
              onChange={(enabled) => void api.setAutoCheck(account.id, enabled)}
            />
          )}
          <MainAction account={account} name={name} checking={checking} onCheck={check} />
          {account.switchable && <SwitchDialog account={account} name={name} />}
          {/* Untuk akun yang ditambahkan sendiri, memutuskan sama dengan menghapus. */}
          {account.allowed && account.origin === 'detected' && (
            <DisconnectDialog account={account} name={name} />
          )}
          <DisconnectDialog account={account} name={name} remove />
          <Expand open={open} label={name} onToggle={() => setOpen(!open)} />
        </div>
      </div>
      {open && <AccountDetails account={account} now={now} />}
    </li>
  );
}

function AccountDetails({ account, now }: { account: Account; now: number }) {
  const { t, f } = useText();
  const facts: [string, string][] = [
    [t('details.source'), account.source || t('origin.key')],
    [t('details.plan'), account.plan ?? '–'],
    [t('details.expires'), account.expiresAt ? f.dateTime(account.expiresAt) : '–'],
    [t('details.checked'), account.checkedAt ? f.dateTime(account.checkedAt) : '–'],
    ...account.limits.map((limit): [string, string] => [
      windowName(t, limit),
      !isCurrent(limit, now)
        ? t('limits.stale')
        : [
            t('limits.used', { percent: f.wholePercent(limit.used / 100) }),
            limit.resetsAt !== null && t('limits.resets', { time: f.dateTime(limit.resetsAt) }),
          ]
            .filter(Boolean)
            .join('. '),
    ]),
  ];
  return (
    <div className="mb-3 rounded-lg bg-sunken p-4 transition duration-200 starting:-translate-y-1 starting:opacity-0">
      <Facts items={facts} />
    </div>
  );
}

/** Kunci API dan login lewat Tokki punya langkah perbaikan yang berbeda dari login bawaan. */
function hintKey({ status, origin, tool, source }: Account): Key {
  if (status === 'signedOut' && source === 'Claude Desktop') return 'statusHint.signedOutDesktop';
  if (tool === 'antigravity' && status === 'connected') return 'statusHint.connectedSaved';
  if (origin === 'key' && (status === 'connected' || status === 'rejected'))
    return `statusHint.${status}Key`;
  if (origin === 'login' && tool === 'claude' && status === 'connected')
    return 'statusHint.connectedRenewed';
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
      <>
        <Button
          className="w-28"
          busy={connect.busy}
          title={connect.message}
          aria-label={t('connections.signInFor', { account: name })}
          onClick={() =>
            void connect.run(account.tool, () => api.connectLogin(account.tool, account.id))
          }
        >
          {t('connections.signIn')}
        </Button>
        <Modal
          open={connect.busy}
          onClose={() => void api.loginCancel()}
          title={t('connect.loginWith', { tool: toolName(account.tool) })}
        >
          <LoginWaiting tool={account.tool} />
        </Modal>
      </>
    );
  }
  return (
    <Button
      className="w-28"
      busy={checking}
      disabled={!account.checkable}
      aria-label={t('connections.checkFor', { account: name })}
      onClick={onCheck}
    >
      {t(checking ? 'connections.checking' : 'connections.check')}
    </Button>
  );
}
