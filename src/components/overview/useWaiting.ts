import { useLive } from '@/hooks/useLive';
import { useNow } from '@/hooks/useNow';
import { useSettings } from '@/hooks/useSettings';
import { useText, type Translate } from '@/i18n';
import { api } from '@/lib/api';
import { monthForecast, projectBudgets } from '@/lib/budget';
import { livePercent } from '@/lib/context';
import { folderName, maskEmail, type Formatter } from '@/lib/format';
import { highest, runsOutAt } from '@/lib/limits';
import { toolName } from '@/lib/tools';
import type { Account, Settings, Summary } from '@/lib/types';
import { windowName } from '../limits/windowName';
import type { View } from '../Header';

export type WaitingProps = {
  summary: Summary;
  accounts: Account[];
  onView: (view: View) => void;
  onReview: () => void;
  onSetPrices: () => void;
};

type Item = {
  id: string;
  title: string;
  note: string;
  /** Tindakan utamanya terakhir. */
  actions: { label: string; run: () => void }[];
};

type Text = { t: Translate; f: Formatter };

function limitNote(account: Account, settings: Settings, now: number, { t, f }: Text) {
  const limit = highest(account, now);
  if (!limit || limit.used < Math.min(100, settings.warnPercent)) return null;
  const names = { tool: toolName(account.tool), window: windowName(t, limit) };
  if (limit.used >= 100) {
    const time = limit.resetsAt && f.relative(limit.resetsAt, now);
    return { title: t('overview.full', names), note: time ? t('limits.resets', { time }) : '' };
  }
  const ends = runsOutAt(limit, now, account.history[limit.window]);
  return {
    title: t('overview.nearly', names),
    note: ends
      ? t('limits.runsOut', { time: f.relative(ends, now) })
      : t('limits.used', { percent: f.wholePercent(limit.used / 100) }),
  };
}

/** Sepadan dengan `overview/waiting.rs`. */
export function useWaiting({
  summary,
  accounts,
  onView,
  onReview,
  onSetPrices,
}: WaitingProps): Item[] {
  const text = useText();
  const { t, f } = text;
  const { settings } = useSettings();
  const now = useNow();
  const { data: spent } = useLive(api.monthCost, 'usage-changed');
  const { data: costs } = useLive(api.projectCosts, 'usage-changed');
  const { data: sessions } = useLive(api.sessionContexts, 'usage-changed');
  const { data: learned } = useLive(api.forecasts, 'usage-changed');

  const look = (view: View) => [{ label: t('overview.look'), run: () => onView(view) }];
  const email = (account: Account) =>
    settings.hideEmails ? maskEmail(account.email) : account.email;
  const used = accounts.filter((account) => account.active && account.allowed);
  const pending = accounts.filter((account) => account.status === 'pending');
  const items: Item[] = [];

  for (const account of used) {
    const found = limitNote(account, settings, now, text);
    if (found) items.push({ id: `limit:${account.id}`, ...found, actions: look('limits') });
  }
  if (pending.length > 1) {
    items.push({
      id: 'pending',
      title: t('overview.pendingMany', { count: pending.length }),
      note: '',
      actions: [{ label: t('review.open'), run: onReview }],
    });
  } else if (pending[0]) {
    const account = pending[0];
    items.push({
      id: `pending:${account.id}`,
      title: t('overview.pending', { tool: toolName(account.tool) }),
      note: email(account),
      actions: [
        { label: t('overview.decline'), run: () => void api.decide([], [account.id]) },
        { label: t('overview.allow'), run: () => void api.decide([account.id], []) },
      ],
    });
  }
  for (const session of sessions ?? []) {
    const percent = livePercent(session, now);
    if (percent === null || percent < settings.warnPercent) continue;
    items.push({
      id: `context:${session.id}`,
      title: t('overview.context', {
        name: folderName(session.project) || toolName(session.tool),
      }),
      note: t('limits.used', { percent: f.wholePercent(percent / 100) }),
      actions: look('context'),
    });
  }
  for (const account of used) {
    if (account.status !== 'expired' && account.status !== 'rejected') continue;
    items.push({
      id: `login:${account.id}`,
      title: t('overview.expired', { tool: toolName(account.tool) }),
      note: email(account),
      actions: look('connections'),
    });
  }
  const budget = settings.monthlyBudget;
  if (budget && spent !== null) {
    const forecast = monthForecast(spent, learned?.costMonth ?? null, now);
    if (forecast > budget) {
      items.push({
        id: 'budget',
        title: t('overview.overBudget'),
        note: t('overview.budgetHint', { forecast: f.money(forecast), budget: f.money(budget) }),
        actions: look('cost'),
      });
    }
  }
  for (const one of projectBudgets(settings.projectBudgets, costs ?? [], now)) {
    if (one.forecast <= one.budget) continue;
    items.push({
      id: `project:${one.path}`,
      title: t('projectBudget.over', { project: folderName(one.path) }),
      note: t('overview.budgetHint', {
        forecast: f.money(one.forecast),
        budget: f.money(one.budget),
      }),
      actions: look('cost'),
    });
  }
  if (summary.totals.unpricedTokens > 0) {
    items.push({
      id: 'prices',
      title: t('overview.unpriced', { tokens: f.compact(summary.totals.unpricedTokens) }),
      note: t('overview.unpricedHint'),
      actions: [{ label: t('usage.setPrices'), run: onSetPrices }],
    });
  }
  return items;
}
