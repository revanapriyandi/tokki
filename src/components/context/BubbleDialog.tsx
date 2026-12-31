import clsx from 'clsx';
import { Pause, Play } from 'lucide-react';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { EmptyState } from '@/components/ui/EmptyState';
import { ListSkeleton } from '@/components/ui/Loading';
import { Modal } from '@/components/ui/Modal';
import { Segmented } from '@/components/ui/Segmented';
import { useText } from '@/i18n';
import { useLive } from '@/hooks/useLive';
import { api } from '@/lib/api';
import { clusters as clustersOf, rewind, type Item } from '@/lib/bubbles';
import { folderName } from '@/lib/format';
import { toolColor, toolName } from '@/lib/tools';
import type { ContextReport, Filter, Replay, Summary } from '@/lib/types';
import { BubbleMap } from './BubbleMap';

export type BubbleKind = 'project' | 'model' | 'session' | 'memory';

type Props = {
  open: boolean;
  summary: Summary | null;
  report: ContextReport;
  filter: Filter;
  /** Rentang yang sedang tampil, misalnya `30 hari`. */
  period: string;
  onClose: () => void;
  onOpen: (kind: BubbleKind, item: Item) => void;
};

/** Peta gelembung proyek, model, sesi, dan memori, dikelompokkan menurut alatnya. */
export function BubbleDialog({ open, onClose, ...props }: Props) {
  const { t } = useText();
  return (
    <Modal wide="map" open={open} onClose={onClose} title={t('bubbles.title')}>
      <Content {...props} />
    </Modal>
  );
}

function Content({ summary, filter, report, period, onOpen }: Omit<Props, 'open' | 'onClose'>) {
  const { t, f } = useText();
  const [kind, setKind] = useState<BubbleKind>('project');
  const [pinned, setPinned] = useState<number | null>(null);
  const [hovered, setHovered] = useState<number | null>(null);
  const clusters = useMemo(() => {
    const folder = (path: string) => folderName(path) || t('breakdown.noProject');
    const item = (name: string, title: string, tool: string, tokens: number, link: string) => ({
      ...{ name, title, tool, tokens, link },
      ...{ total: tokens, busy: 0, parts: [{ tool, name }], merged: 0 },
    });
    const items = {
      project: () =>
        summary?.projects.map((one) =>
          item(one.name, folder(one.name), one.tool, one.tokens, one.name),
        ),
      model: () =>
        summary?.models.map((one) => item(one.name, one.name, one.tool, one.tokens, one.name)),
      session: () =>
        report.sessions.map((one) =>
          item(one.id, folder(one.project), one.tool, one.tokens, one.project),
        ),
      memory: () =>
        report.files.map((one) => item(one.path, one.name, one.tool, one.tokens, one.project)),
    }[kind]();
    return (
      items &&
      clustersOf(items, (count) => t('bubbles.merged', { count })).map((one) => ({
        ...one,
        name:
          one.tool === null
            ? t('overview.others')
            : one.tool
              ? toolName(one.tool)
              : t('context.shared'),
        color: one.tool ? toolColor(one.tool) : 'var(--edge)',
      }))
    );
  }, [kind, summary, report, t]);
  const timed = kind === 'project' || kind === 'model';
  const load = useCallback(() => api.usageReplay(filter), [filter]);
  const { data: replay } = useLive(load);
  const [step, setStep] = useState<number | null>(null);
  const shown = useMemo(() => {
    if (!clusters || !timed || !replay || step === null) return clusters;
    const tracks = kind === 'model' ? replay.models : replay.projects;
    const names = clusters.map(({ name, color }) => ({ name, color }));
    return rewind(clusters, tracks, step).map((one, index) => ({ ...one, ...names[index]! }));
  }, [clusters, timed, kind, replay, step]);
  const choose = useCallback((item: Item) => onOpen(kind, item), [onOpen, kind]);
  const total = shown?.reduce((sum, one) => sum + one.tokens, 0) ?? 0;
  const tokens = t('context.tokens', { tokens: f.compact(total) });
  const picked = hovered ?? pinned;

  return (
    <div className="grid gap-3">
      <div className="flex items-center justify-between gap-4">
        <Segmented
          label={t('bubbles.by')}
          value={kind}
          onChange={(next) => {
            setKind(next);
            setPinned(null);
            setStep(null);
          }}
          options={[
            { value: 'project', label: t('breakdown.project') },
            { value: 'model', label: t('breakdown.model') },
            { value: 'session', label: t('breakdown.session') },
            { value: 'memory', label: t('context.memories') },
          ]}
        />
        {clusters && (
          // Sesi dan memori tidak mengikuti rentang tanggal.
          <p role="status" className="text-muted tabular-nums">
            {!timed
              ? tokens
              : `${tokens} · ${
                  step === null || !replay
                    ? period
                    : t('bubbles.until', { day: f.day(replay.steps[step]!) })
                }`}
          </p>
        )}
      </div>
      {!clusters && <ListSkeleton rows={5} title={false} />}
      {clusters?.length === 0 && <EmptyState small cat="curious" title={t('bubbles.empty')} />}
      {clusters && clusters.length > 0 && (
        <>
          <BubbleMap
            key={kind}
            clusters={shown!}
            picked={picked}
            height={Math.min(560, Math.max(300, innerHeight * 0.88 - 222)) - (timed ? 40 : 0)}
            onOpen={choose}
          />
          {timed && replay && replay.steps.length > 1 && (
            <Player replay={replay} step={step} onStep={setStep} />
          )}
          <ul className="flex flex-wrap gap-1">
            {shown!.map((one, index) => (
              <li key={one.tool ?? 'lain'}>
                <button
                  type="button"
                  aria-pressed={pinned === index}
                  onClick={() => setPinned(pinned === index ? null : index)}
                  onPointerEnter={() => setHovered(index)}
                  onPointerLeave={() => setHovered(null)}
                  onFocus={(event) => event.target.matches(':focus-visible') && setHovered(index)}
                  onBlur={() => setHovered(null)}
                  className={clsx(
                    'flex h-7 items-center gap-1.5 rounded-md px-2.5 text-xs transition-colors hover:bg-sunken',
                    pinned === index && 'bg-sunken',
                  )}
                >
                  <span
                    data-mark
                    className="size-1.5 rounded-full"
                    style={{ background: one.color }}
                  />
                  {one.name}
                  <strong className="font-medium text-muted tabular-nums">
                    {f.percent(one.tokens / Math.max(1, total))}
                  </strong>
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

/** Lama memutar seluruh rentangnya. */
const PLAY_MS = 10_000;

type PlayerProps = { replay: Replay; step: number | null; onStep: (step: number | null) => void };

/** Memutar petanya dari hari pertama. Di akhir, petanya kembali menampilkan seluruh rentangnya. */
function Player({ replay, step, onStep }: PlayerProps) {
  const { t, f } = useText();
  const [playing, setPlaying] = useState(false);
  const last = replay.steps.length - 1;
  const now = step ?? last;
  useEffect(() => {
    if (!playing) return;
    const pause = Math.min(700, Math.max(50, PLAY_MS / replay.steps.length));
    const timer = setTimeout(() => {
      if (now < last) return onStep(now + 1);
      setPlaying(false);
      onStep(null);
    }, pause);
    return () => clearTimeout(timer);
  }, [playing, now, last, replay, onStep]);
  const at = replay.steps[now]!;
  const label = t(playing ? 'bubbles.pause' : 'bubbles.play');
  return (
    <div className="flex h-8 items-center gap-3">
      <Button
        variant="icon"
        aria-label={label}
        title={label}
        onClick={() => {
          setPlaying(!playing);
          if (!playing && now === last) onStep(0);
        }}
      >
        {playing ? (
          <Pause aria-hidden className="size-4" />
        ) : (
          <Play aria-hidden className="size-4" />
        )}
      </Button>
      <input
        type="range"
        aria-label={t('bubbles.time')}
        aria-valuetext={replay.hourly ? f.time(at) : f.day(at)}
        min={0}
        max={last}
        value={now}
        onChange={(event) => {
          setPlaying(false);
          const next = event.target.valueAsNumber;
          onStep(next === last ? null : next);
        }}
        className="h-1 flex-1 accent-ink"
      />
      <span className="w-16 text-right text-xs font-medium tabular-nums">
        {replay.hourly ? f.time(at) : f.day(at)}
      </span>
    </div>
  );
}
