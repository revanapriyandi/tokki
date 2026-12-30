import { Plus } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { useShortList } from '@/components/ui/Expand';
import { EmptyState } from '@/components/ui/EmptyState';
import { Notice } from '@/components/ui/Notice';
import { Picker } from '@/components/ui/Picker';
import { ListSkeleton } from '@/components/ui/Loading';
import { matches, SearchField } from '@/components/ui/SearchField';
import { Segmented } from '@/components/ui/Segmented';
import { useLive } from '@/hooks/useLive';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { toolName } from '@/lib/tools';
import type { Account, Connections } from '@/lib/types';
import { AccountRow } from './AccountRow';
import { ServerList } from './ServerList';
import { STATUS, type StatusGroup } from './status';
import { ToolGrid } from './ToolGrid';

const RANK = Object.keys(STATUS);
const ORDER: StatusGroup[] = ['ready', 'attention', 'idle'];
/** Yang perlu tindakan tidak boleh tersembunyi di bagian yang terpotong. */
const URGENCY: StatusGroup[] = ['attention', 'ready', 'idle'];
const VISIBLE = 6;
const ALL = '*';

type Props = {
  accounts: Account[];
  connections: Connections | null;
  onConnect: () => void;
  onReview: () => void;
};

export function ConnectionsView({ accounts, connections, onConnect, onReview }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const { data: removed } = useLive(api.removedAccounts, 'accounts-changed');
  const [query, setQuery] = useState('');
  const [tool, setTool] = useState(ALL);
  const [group, setGroup] = useState<StatusGroup | 'all'>('all');
  const groupOf = (account: Account) => STATUS[account.status].group;
  const count = (name: StatusGroup) =>
    accounts.filter((account) => groupOf(account) === name).length;
  const matching = accounts
    .filter(
      (account) =>
        (group === 'all' || groupOf(account) === group) &&
        (tool === ALL || account.tool === tool) &&
        matches(query, account.email, account.plan, account.source),
    )
    .toSorted(
      (a, b) =>
        Number(b.active) - Number(a.active) ||
        URGENCY.indexOf(groupOf(a)) - URGENCY.indexOf(groupOf(b)) ||
        RANK.indexOf(a.status) - RANK.indexOf(b.status) ||
        a.tool.localeCompare(b.tool),
    );
  const [visible, showAll] = useShortList(matching, VISIBLE);
  const waiting = accounts.filter((account) => account.status === 'pending').length;
  const paused = !settings.autoCheck
    ? 'off'
    : settings.pauseOnMetered && connections?.metered && 'metered';

  return (
    <div className="scenes grid gap-12">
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
        <div className="mb-4 flex items-center gap-3">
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
          <div className="ml-auto flex items-center gap-2">
            <Picker
              label={t('filter.tool')}
              value={tool}
              onChange={setTool}
              options={[
                { value: ALL, label: t('filter.allTools') },
                ...[...new Set(accounts.map((account) => account.tool))].map((value) => ({
                  value,
                  label: toolName(value),
                })),
              ]}
            />
            <SearchField label={t('filter.searchAccount')} value={query} onChange={setQuery} />
          </div>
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
          {visible.map((account, index) => (
            <AccountRow key={account.id} order={index} account={account} paused={Boolean(paused)} />
          ))}
        </ul>
        {showAll}
        {Boolean(removed) && (
          <Button variant="quiet" className="mt-2" onClick={() => void api.restoreAccounts()}>
            {t('connections.restore', { count: f.number(removed ?? 0) })}
          </Button>
        )}
        {accounts.length === 0 ? (
          <EmptyState cat="calm" title={t('connections.empty')} hint={t('connections.noAccounts')}>
            <Button variant="solid" onClick={onConnect}>
              {t('connections.add')}
            </Button>
          </EmptyState>
        ) : (
          visible.length === 0 && (
            <EmptyState cat="curious" title={t('connections.noneMatch')} small>
              <Button
                onClick={() => {
                  setGroup('all');
                  setTool(ALL);
                  setQuery('');
                }}
              >
                {t('usage.clearFilters')}
              </Button>
            </EmptyState>
          )
        )}
      </section>
      {!connections && <ListSkeleton rows={3} title={false} />}
      {connections && (
        <>
          <ToolGrid tools={connections.tools} />
          <ServerList servers={connections.servers} />
        </>
      )}
    </div>
  );
}
