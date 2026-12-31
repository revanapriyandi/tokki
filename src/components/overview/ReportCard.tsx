import { ArrowLeft, ArrowRight, Download } from 'lucide-react';
import { useCallback, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { useLive } from '@/hooks/useLive';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { folderName } from '@/lib/format';
import { nth } from '@/lib/motion';
import { bars } from '@/lib/overview';
import { largest, OLDEST_WEEK, type Largest } from '@/lib/report';
import { drawReport } from '@/lib/reportImage';
import { toolColor } from '@/lib/tools';
import type { Summary } from '@/lib/types';
import { COMPARABLE } from '../usage/Headline';
import { Card, CardTitle } from './Card';

/** Laporan satu minggu penuh, yang juga bisa disimpan sebagai gambar. */
export function ReportCard() {
  const { t } = useText();
  const [week, setWeek] = useState(1);
  const [saving, setSaving] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const load = useCallback(() => api.weeklyReport(week), [week]);
  const { data, error, loading } = useLive(load, 'usage-changed');
  const facts = useFacts(loading ? null : data);

  const save = () => {
    if (!facts) return;
    setSaving(true);
    setFailure(null);
    drawReport({ ...facts, title: t('report.title') })
      .then(api.saveReport)
      .catch((reason: unknown) => setFailure(String(reason)))
      .finally(() => setSaving(false));
  };
  const problem = failure ?? error;

  return (
    <Card className="h-75 px-5 pt-4 pb-5">
      <div className="flex items-start justify-between gap-4">
        <CardTitle title={t('report.title')} hint={facts?.dates} />
        {problem && (
          <p role="alert" className="mr-auto truncate text-xs text-bad">
            {t('app.failed', { error: problem })}
          </p>
        )}
        <div className="flex items-center gap-0.5">
          {week < OLDEST_WEEK && (
            <Button
              variant="icon"
              aria-label={t('report.previous')}
              title={t('report.previous')}
              onClick={() => setWeek(week + 1)}
            >
              <ArrowLeft aria-hidden className="size-4" />
            </Button>
          )}
          {week > 1 && (
            <Button
              variant="icon"
              aria-label={t('report.next')}
              title={t('report.next')}
              onClick={() => setWeek(week - 1)}
            >
              <ArrowRight aria-hidden className="size-4" />
            </Button>
          )}
          <Button className="ml-1.5" busy={saving} disabled={!facts} onClick={save}>
            {!saving && <Download aria-hidden className="size-4" />}
            {t('report.save')}
          </Button>
        </div>
      </div>
      {!loading && data?.totals.tokens === 0 && (
        <p className="pt-20 text-center text-muted">{t('report.empty')}</p>
      )}
      {facts && <Content key={week} facts={facts} />}
      {loading && !error && (
        <div className="mt-6 h-50 rounded-lg bg-sunken motion-safe:animate-pulse" />
      )}
    </Card>
  );
}

type Facts = Omit<Parameters<typeof drawReport>[0], 'title'>;

/** Semua tulisannya, dipakai bersama oleh kartu dan gambarnya. */
function useFacts(report: Summary | null): Facts | null {
  const { t, f } = useText();
  if (!report || report.totals.tokens === 0) return null;
  const { totals, previous, buckets } = report;
  const share = totals.tokens / previous.tokens - 1;
  const comparable = previous.tokens > 0 && totals.tokens < previous.tokens * COMPARABLE;
  const change = Math.abs(share) < 0.005 ? 'usage.same' : share > 0 ? 'usage.more' : 'usage.less';
  const ranked = (items: Largest[]) =>
    items.map(({ name, tokens }) => ({
      name,
      tokens: f.compact(tokens),
      share: tokens / Math.max(1, items[0]!.tokens),
    }));
  const projects = largest(report.projects).map(({ name, tokens }) => ({
    name: folderName(name) || t('breakdown.noProject'),
    tokens,
  }));
  return {
    dates: `${f.day(buckets[0]!.start)} – ${f.day(buckets.at(-1)!.start)}`,
    tokens: t('context.tokens', { tokens: f.compact(totals.tokens) }),
    change: comparable
      ? t(change, { percent: f.wholePercent(Math.abs(share)), period: t('report.week') })
      : '',
    facts: [
      [t('overview.cost'), f.money(totals.cost)],
      [t('totals.requests'), f.number(totals.requests)],
      [t('report.sessions'), f.number(report.sessions)],
      [t('totals.savings'), f.money(totals.savings)],
    ],
    days: bars(report).bars.map((bar) => ({
      bar,
      name: f.weekdayShort(bar.start),
      tokens: f.compact(bar.tokens.reduce((sum, tokens) => sum + tokens, 0)),
    })),
    tools: report.tools.map(({ tool }) => tool),
    rankings: [
      { title: t('report.projects'), items: ranked(projects) },
      { title: t('report.models'), items: ranked(largest(report.models)) },
    ],
  };
}

function Content({ facts }: { facts: Facts }) {
  const sum = (tokens: number[]) => tokens.reduce((all, one) => all + one, 0);
  const most = Math.max(1, ...facts.days.map((day) => sum(day.bar.tokens)));
  return (
    <div className="mt-2 grid grid-cols-4 gap-8">
      <div>
        <p className="text-[28px] leading-9 font-semibold tabular-nums">{facts.tokens}</p>
        <p className="h-9 text-xs text-pretty text-muted">{facts.change}</p>
        <dl className="divide-y border-t">
          {facts.facts.map(([name, value]) => (
            <div key={name} className="flex h-8 items-center justify-between gap-3">
              <dt className="text-muted">{name}</dt>
              <dd className="font-medium tabular-nums">{value}</dd>
            </div>
          ))}
        </dl>
      </div>
      <ul className="flex h-51 text-xs text-muted">
        {facts.days.map(({ bar, name, tokens }, index) => (
          <li key={bar.start} className="flex min-w-0 flex-1 flex-col text-center">
            <div className="flex flex-1 flex-col justify-end border-b">
              {sum(bar.tokens) > 0 && <span className="whitespace-nowrap">{tokens}</span>}
              <span
                aria-hidden
                data-mark
                className="grow-y mx-auto flex w-3/4 shrink-0 flex-col-reverse gap-px"
                style={{ ...nth(index), height: `${(sum(bar.tokens) / most) * 82}%` }}
              >
                {bar.tokens.map(
                  (part, order) =>
                    part > 0 && (
                      <span
                        key={facts.tools[order]}
                        className="rounded-[2.5px]"
                        style={{
                          flex: `${part} 0 0`,
                          background: toolColor(facts.tools[order]!),
                        }}
                      />
                    ),
                )}
              </span>
            </div>
            <span className="mt-2">{name}</span>
          </li>
        ))}
      </ul>
      {facts.rankings.map((ranking) => (
        <Ranking key={ranking.title} {...ranking} />
      ))}
    </div>
  );
}

function Ranking({ title, items }: Facts['rankings'][number]) {
  return (
    <div className="min-w-0">
      <h3 className="font-medium">{title}</h3>
      <ul>
        {items.map(({ name, tokens, share }, index) => (
          <li key={`${index}/${name}`} className="mt-1.5" title={name}>
            <p className="flex justify-between gap-3">
              <span className="truncate">{name}</span>
              <span className="text-muted tabular-nums">{tokens}</span>
            </p>
            <span aria-hidden className="mt-0.5 block h-1 rounded-full bg-sunken">
              <span
                data-mark
                className="grow-x block h-full min-w-1 rounded-full"
                style={{ ...nth(index), width: `${share * 100}%`, background: 'var(--activity)' }}
              />
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}
