import { useCallback } from 'react';
import { Button } from '@/components/ui/Button';
import { ListSkeleton } from '@/components/ui/Loading';
import { Modal } from '@/components/ui/Modal';
import { Notice } from '@/components/ui/Notice';
import { useLive } from '@/hooks/useLive';
import { useText, type Translate } from '@/i18n';
import { api } from '@/lib/api';
import { folderName } from '@/lib/format';
import { nth } from '@/lib/motion';
import { toolColor, toolName } from '@/lib/tools';
import type { SessionDetail } from '@/lib/types';
import { ContextPlot } from './ContextPlot';

export type SessionKey = { id: string; tool: string };

type Props = {
  session: SessionKey | null;
  onClose: () => void;
  onProject: (project: string, tool: string) => void;
};

/** Perjalanan satu sesi: angka utamanya, isi konteks dari waktu ke waktu, dan modelnya. */
export function SessionDialog({ session, onClose, onProject }: Props) {
  return session && <Opened key={session.id} {...{ session, onClose, onProject }} />;
}

function Opened({ session: { id, tool }, onClose, onProject }: Props & { session: SessionKey }) {
  const { t } = useText();
  const load = useCallback(() => api.sessionDetail(id, tool), [id, tool]);
  const { data, error, reload } = useLive(load, 'usage-changed');
  const name = data ? folderName(data.project) || t('breakdown.noProject') : t('app.loading');
  return (
    <Modal wide open onClose={onClose} title={name}>
      {error && (
        <Notice action={<Button onClick={reload}>{t('app.retry')}</Button>}>
          <span role="alert">{t('app.failed', { error })}</span>
        </Notice>
      )}
      {!data && !error && <ListSkeleton rows={5} title={false} />}
      {data && <Content detail={data} onProject={() => onProject(data.project, data.tool)} />}
    </Modal>
  );
}

function duration(t: Translate, milliseconds: number) {
  const minutes = Math.floor(milliseconds / 60_000);
  const parts = [
    minutes >= 60 && t('unit.hours', { count: Math.floor(minutes / 60) }),
    (minutes < 60 || minutes % 60 > 0) && t('unit.minutes', { count: minutes % 60 }),
  ];
  return parts.filter(Boolean).join(' ');
}

function Content({ detail, onProject }: { detail: SessionDetail; onProject: () => void }) {
  const { t, f } = useText();
  const { totals } = detail;
  const figures = [
    [t('breakdown.tokens'), f.compact(totals.tokens)],
    [t('overview.cost'), f.money(totals.cost)],
    [t('totals.requests'), f.number(totals.requests)],
    [t('session.active'), duration(t, detail.activeMs)],
    [t('session.compacted'), f.number(detail.compactions)],
  ];
  return (
    <div className="grid gap-8">
      <div>
        <div className="flex items-center justify-between gap-4">
          <p className="truncate text-muted">
            {toolName(detail.tool)} · {f.dateTime(detail.startedAt)} – {f.dateTime(detail.endedAt)}
          </p>
          <Button onClick={onProject}>{t('session.openProject')}</Button>
        </div>
        <dl className="mt-5 grid grid-cols-5 gap-6">
          {figures.map(([name, value], index) => (
            <div key={name} className="rise" style={nth(index)}>
              <dt className="truncate text-muted">{name}</dt>
              <dd className="text-xl font-medium whitespace-nowrap tabular-nums">{value}</dd>
            </div>
          ))}
        </dl>
      </div>
      <section>
        <h3 className="text-[15px] font-semibold">{t('session.context')}</h3>
        <p className="mt-0.5 mb-3 text-xs text-pretty text-muted">{t('session.contextHint')}</p>
        {detail.points.length > 0 && <ContextPlot detail={detail} />}
      </section>
      <section>
        <h3 className="mb-2 text-[15px] font-semibold">{t('overview.models')}</h3>
        <ul className="divide-y border-t">
          {detail.models.map((model, index) => (
            <li
              key={model.name}
              className="grid h-10 grid-cols-[42fr_20fr_18fr_20fr] items-center tabular-nums"
            >
              <span className="truncate pr-4 font-medium">{model.name}</span>
              <span aria-hidden className="h-1.5 rounded-full bg-sunken">
                <span
                  data-mark
                  className="grow-x block h-full min-w-1 rounded-full"
                  style={{
                    ...nth(index),
                    width: `${(model.tokens / Math.max(1, totals.tokens)) * 100}%`,
                    background: toolColor(detail.tool),
                  }}
                />
              </span>
              <span className="text-right">{f.compact(model.tokens)}</span>
              <span
                className={
                  model.unpricedTokens < model.tokens ? 'text-right' : 'text-right text-muted'
                }
              >
                {model.unpricedTokens < model.tokens ? f.money(model.cost) : t('breakdown.noPrice')}
              </span>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}
