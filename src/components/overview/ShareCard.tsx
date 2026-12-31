import clsx from 'clsx';
import { animate, useReducedMotion } from 'motion/react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useText } from '@/i18n';
import { nth } from '@/lib/motion';
import { slices as slicesOf } from '@/lib/overview';
import { toolColor, toolName } from '@/lib/tools';
import type { Group, Summary } from '@/lib/types';
import { Card, CardTitle } from './Card';
import { Globe } from './Globe';

const HEIGHT = 314;
/** Model yang disebut di bawah angka besarnya. */
const MODELS = 3;

type Props = {
  summary: Summary;
  /** Rentang yang sedang tampil, misalnya `30 hari`. */
  period: string;
  onOpen: (tool: string | null) => void;
  onProject: (project: Pick<Group, 'name' | 'tool'>) => void;
};

/** Total token, porsi setiap alat, dan bola yang berputar ke alat yang disorot. */
export function ShareCard({ summary, period, onOpen, onProject }: Props) {
  const { t, f } = useText();
  const [hovered, setHovered] = useState<number | null>(null);
  const others = t('overview.others');
  const slices = useMemo(
    () =>
      slicesOf(summary).map((slice) => ({
        ...slice,
        name: slice.tool ? toolName(slice.tool) : others,
        color: slice.tool ? toolColor(slice.tool) : 'var(--edge)',
      })),
    [summary, others],
  );
  const picked = hovered !== null && hovered < slices.length ? hovered : null;
  const total = summary.totals.tokens;
  const named = picked !== null ? slices[picked] : slices.length === 1 ? slices[0] : undefined;
  // Model terbanyak dari bagian yang disorot.
  const belongs = (tool: string) =>
    picked === null ||
    (slices[picked]!.tool === null
      ? !slices.some((slice) => slice.tool === tool)
      : slices[picked]!.tool === tool);
  const models = summary.models
    .filter((model) => belongs(model.tool))
    .slice(0, MODELS)
    .map(({ name, tokens }) => {
      const share = tokens / (picked === null ? total : slices[picked]!.tokens);
      return `${name} ${f.percent(share)}`;
    })
    .join(' · ');
  const dimmed = (index: number) => picked !== null && picked !== index;

  return (
    // Sorotan bertahan selama kursor masih di kartu, supaya bolanya sempat dilihat.
    <Card
      onPointerLeave={() => setHovered(null)}
      className="grid grid-cols-[44fr_2fr_54fr] overflow-hidden"
    >
      <div className="flex min-w-0 flex-col pt-4 pb-4 pl-5">
        <CardTitle title={t('overview.byTool')} hint={t('overview.byToolHint')} />
        <p className="mt-3 text-[56px] leading-16 font-semibold tracking-tight tabular-nums">
          <Counted value={picked === null ? total : slices[picked]!.tokens} format={f.compact} />
        </p>
        <p className="truncate text-muted">
          {named
            ? t('overview.one', { tool: named.name, period })
            : t('overview.all', { count: summary.tools.length, period })}
        </p>
        <p className="mt-0.5 truncate text-xs text-muted">{models}</p>
        <div aria-hidden className="mt-auto flex h-3.5 items-center gap-0.5">
          {slices.map((slice, index) => (
            <span
              key={slice.name}
              onPointerEnter={() => setHovered(index)}
              className="flex h-full min-w-1.5 items-center"
              style={{ flexGrow: slice.tokens, flexBasis: 0 }}
            >
              <span
                data-mark
                className={clsx(
                  'grow-x w-full rounded-[3px] transition-all duration-200',
                  picked === index ? 'h-3.5' : 'h-2',
                )}
                style={{
                  ...nth(index),
                  background: slice.color,
                  opacity: dimmed(index) ? 0.28 : 1,
                }}
              />
            </span>
          ))}
        </div>
        <ul className="-ml-2 mt-2 flex">
          {slices.map((slice, index) => (
            <li key={slice.name} className="min-w-0 flex-1">
              <button
                type="button"
                onPointerEnter={() => setHovered(index)}
                onFocus={(event) => event.target.matches(':focus-visible') && setHovered(index)}
                onBlur={() => setHovered(null)}
                onClick={() => onOpen(slice.tool)}
                className={clsx(
                  'w-full rounded-lg px-2 py-1.5 text-left text-xs transition',
                  picked === index && 'bg-sunken',
                  dimmed(index) && 'opacity-50',
                )}
              >
                <span className="block text-xl leading-6.5 font-semibold tabular-nums">
                  {f.percent(slice.tokens / total)}
                </span>
                <span className="mt-0.5 flex items-center gap-1.5">
                  <span
                    data-mark
                    className="size-1.5 shrink-0 rounded-full"
                    style={{ background: slice.color }}
                  />
                  <span className="truncate">{slice.name}</span>
                </span>
                <span className="block text-muted tabular-nums">{f.compact(slice.tokens)}</span>
              </button>
            </li>
          ))}
        </ul>
      </div>
      <div className="col-start-3">
        <Globe slices={slices} picked={picked} height={HEIGHT} onOpen={onProject} />
      </div>
    </Card>
  );
}

/** Angka yang bergerak ke nilai barunya. */
function Counted({ value, format }: { value: number; format: (value: number) => string }) {
  const node = useRef<HTMLSpanElement>(null);
  const shown = useRef(value);
  const still = useReducedMotion();
  useEffect(() => {
    const controls = animate(shown.current, value, {
      duration: still ? 0 : 0.4,
      ease: 'easeOut',
      onUpdate: (now) => {
        shown.current = now;
        if (node.current) node.current.textContent = format(Math.round(now));
      },
    });
    return () => controls.stop();
  }, [value, format, still]);
  return (
    <>
      <span className="sr-only">{format(value)}</span>
      <span ref={node} aria-hidden />
    </>
  );
}
