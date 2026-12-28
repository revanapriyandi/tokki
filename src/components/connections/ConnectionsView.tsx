import { Plus } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { Notice } from '@/components/ui/Notice';
import { Segmented } from '@/components/ui/Segmented';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import type { Account, Connections } from '@/lib/types';
import { AccountRow } from './AccountRow';
import { ServerList } from './ServerList';
import { STATUS, type StatusGroup } from './status';
import { ToolGrid } from './ToolGrid';

const RANK = Object.keys(STATUS);
const ORDER: StatusGroup[] = ['ready', 'attention', 'idle'];

type Props = {
  accounts: Account[];
  connections: Connections | null;
  onConnect: () => void;
  onReview: () => void;
};

export function ConnectionsView({ accounts, connections, onConnect, onReview }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const [group, setGroup] = useState<StatusGroup | 'all'>('all');
  const groupOf = (account: Account) => STATUS[account.status].group;
  const count = (name: StatusGroup) =>
    accounts.filter((account) => groupOf(account) === name).length;
  const visible = accounts
    .filter((account) => group === 'all' || groupOf(account) === group)
    .toSorted(
      (a, b) =>
        Number(b.active) - Number(a.active) ||
        RANK.indexOf(a.status) - RANK.indexOf(b.status) ||
        a.tool.localeCompare(b.tool),
    );
  const waiting = accounts.filter((account) => account.status === 'pending').length;
  const paused = !settings.autoCheck
    ? 'off'
    : settings.pauseOnMetered && connections?.metered && 'metered';

  return (
    <div className="grid gap-12">
      <section>
        <div className="mb-4 flex flex-wrap items-end justify-between gap-4">
          <div>
            <h1 className="text-[28px] leading-tight font-semibold tracking-tight">
              {t('connections.accounts')}
            </h1>
            <p className="mt-1 text-muted">{t('connections.accountsHint')}</p>
          </div>
          <Button variant="solid" onClick={onConnect}>
            <Plus aria-hidden className="size-4" />
            {t('connections.add')}
          </Button>
        </div>
        <div className="mb-4">
          <Segmented
            label={t('connections.filter')}
            value={group}
            onChange={setGroup}
            options={[
              { value: 'all', label: `${t('connections.all')} ${f.number(accounts.length)}` },
              ...ORDER.map((name) => ({
                value: name,
                label: `${t(`connections.${name}`)} ${f.number(count(name))}`,
              })),
            ]}
          />
        </div>
        {waiting > 0 && (
          <div className="mb-3">
            <Notice action={<Button onClick={onReview}>{t('review.open')}</Button>}>
              {t('review.waiting', { count: f.number(waiting) })}
            </Notice>
          </div>
        )}
        {paused && <Notice>{t(`connections.${paused}`)}</Notice>}
        <ul className="mt-3 border-t">
          {visible.map((account) => (
            <AccountRow key={account.id} account={account} paused={Boolean(paused)} />
          ))}
        </ul>
        {visible.length === 0 && (
          <p className="py-6 text-muted">
            {t(accounts.length === 0 ? 'connections.noAccounts' : 'connections.noneMatch')}
          </p>
        )}
      </section>
      {connections && (
        <>
          <ToolGrid tools={connections.tools} />
          <ServerList servers={connections.servers} />
        </>
      )}
    </div>
  );
}
