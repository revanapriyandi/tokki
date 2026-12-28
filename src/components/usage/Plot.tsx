import { area, curveMonotoneX, line } from 'd3-shape';
import { motion } from 'motion/react';
import { useMemo, useState, type KeyboardEvent, type PointerEvent } from 'react';
import { useWidth } from '@/hooks/useWidth';
import { useText } from '@/i18n';
import { ticks } from '@/lib/scale';
import { toolColor, toolName, USAGE_TOOLS } from '@/lib/tools';
import type { Measure, Summary } from '@/lib/types';
import { PlotTooltip } from './PlotTooltip';

const HEIGHT = 330;
const EDGE = { top: 12, right: 8, bottom: 28, left: 64 };
const BASE = HEIGHT - EDGE.bottom;

type Props = {
  summary: Summary;
  measure: Measure;
  title: string;
  onOpen?: (start: number) => void;
};

export function Plot({ summary, measure, title, onOpen }: Props) {
  const { t, f } = useText();
  const [ref, width] = useWidth<HTMLDivElement>();
  const [hovered, setHovered] = useState<number | null>(null);
  const { buckets, hourly } = summary;
  const index = hovered === null ? null : Math.min(hovered, buckets.length - 1);

  const series = useMemo(
    () =>
      USAGE_TOOLS.filter((tool) => buckets.some((bucket) => bucket.tools[tool])).map((tool) => ({
        tool,
        values: buckets.map((bucket) => bucket.tools[tool]?.[measure] ?? 0),
      })),
    [buckets, measure],
  );
  const scale = ticks(Math.max(...series.flatMap((item) => item.values), 0));
  const top = scale.at(-1)!;
  const step = Math.max(0, width - EDGE.left - EDGE.right) / Math.max(1, buckets.length - 1);
  const x = (position: number) => EDGE.left + position * step;
  const y = (value: number) => BASE - (value / top) * (BASE - EDGE.top);

  const label = (position: number) => {
    const start = buckets[position]!.start;
    return hourly ? f.time(start) : f.day(start);
  };
  const amount = measure === 'cost' ? f.money : f.compact;
  const axisAmount = measure === 'cost' ? f.moneyAxis : f.compact;
  const spacing = Math.max(1, Math.ceil(64 / Math.max(step, 1)));
  const last = buckets.length - 1;

  const onPointerMove = (event: PointerEvent) => {
    const offset = event.clientX - event.currentTarget.getBoundingClientRect().left - EDGE.left;
    setHovered(Math.min(last, Math.max(0, Math.round(offset / step))));
  };

  const onKeyDown = (event: KeyboardEvent) => {
    const from = index ?? last;
    const target: Record<string, number> = {
      ArrowLeft: from - 1,
      ArrowDown: from - 1,
      ArrowRight: from + 1,
      ArrowUp: from + 1,
      Home: 0,
      End: last,
    };
    if (event.key in target) {
      event.preventDefault();
      setHovered(Math.min(last, Math.max(0, target[event.key]!)));
    } else if (event.key === 'Enter' && onOpen) {
      onOpen(buckets[from]!.start);
    }
  };

  const spoken = (position: number) =>
    [
      hourly ? f.dateTime(buckets[position]!.start) : f.weekday(buckets[position]!.start),
      ...series.map((item) => `${toolName(item.tool)} ${amount(item.values[position]!)}`),
    ].join(', ');

  return (
    <div
      ref={ref}
      role="slider"
      tabIndex={0}
      aria-label={`${title}. ${t(onOpen ? 'chart.hintDaily' : 'chart.hint')}`}
      aria-valuemin={0}
      aria-valuemax={last}
      aria-valuenow={index ?? last}
      aria-valuetext={spoken(index ?? last)}
      onKeyDown={onKeyDown}
      onFocus={(event) => event.target.matches(':focus-visible') && setHovered(last)}
      onBlur={() => setHovered(null)}
      onPointerMove={onPointerMove}
      onPointerLeave={() => setHovered(null)}
      onClick={() => index !== null && onOpen?.(buckets[index]!.start)}
      className="relative rounded-md"
      style={{ height: HEIGHT, cursor: onOpen ? 'pointer' : 'default' }}
    >
      {width > 0 && (
        <svg width={width} height={HEIGHT} aria-hidden className="block text-xs">
          {scale.map((tick) => (
            <g key={tick}>
              <line
                x1={EDGE.left}
                x2={width - EDGE.right}
                y1={y(tick)}
                y2={y(tick)}
                stroke="var(--line)"
              />
              <text x={EDGE.left - 10} y={y(tick)} dy="0.32em" textAnchor="end" fill="var(--muted)">
                {axisAmount(tick)}
              </text>
            </g>
          ))}
          {buckets.map(
            (bucket, position) =>
              (last - position) % spacing === 0 && (
                <text
                  key={bucket.start}
                  x={x(position)}
                  y={HEIGHT - 6}
                  textAnchor={position === last ? 'end' : position === 0 ? 'start' : 'middle'}
                  fill="var(--muted)"
                >
                  {label(position)}
                </text>
              ),
          )}
          <Reveal id={`${measure}-${buckets[0]?.start}-${buckets.length}`} width={width}>
            {series.map((item) => (
              <Curve key={item.tool} tool={item.tool} values={item.values} x={x} y={y} />
            ))}
          </Reveal>
          {index !== null && (
            <g>
              <line x1={x(index)} x2={x(index)} y1={EDGE.top} y2={BASE} stroke="var(--edge)" />
              {series.map((item) => (
                <circle
                  key={item.tool}
                  data-mark
                  cx={x(index)}
                  cy={y(item.values[index]!)}
                  r={4.5}
                  fill={toolColor(item.tool)}
                  stroke="var(--bg)"
                  strokeWidth={2}
                />
              ))}
            </g>
          )}
        </svg>
      )}
      {index !== null && (
        <PlotTooltip
          title={hourly ? f.dateTime(buckets[index]!.start) : f.weekday(buckets[index]!.start)}
          rows={series.map((item) => ({ tool: item.tool, value: amount(item.values[index]!) }))}
          hint={onOpen && t('chart.clickHint')}
          x={x(index)}
          flip={x(index) > width / 2}
        />
      )}
    </div>
  );
}

/** Grafik terbuka dari kiri ke kanan saat rentang berganti, mengikuti arah waktu. */
function Reveal({ id, width, children }: { id: string; width: number; children: React.ReactNode }) {
  return (
    <motion.g
      key={id}
      initial={{ clipPath: `inset(0 ${width}px 0 0)` }}
      animate={{ clipPath: 'inset(0 0px 0 0)' }}
      transition={{ duration: 0.45, ease: [0.22, 1, 0.36, 1] }}
    >
      {children}
    </motion.g>
  );
}

type CurveProps = {
  tool: string;
  values: number[];
  x: (position: number) => number;
  y: (value: number) => number;
};

function Curve({ tool, values, x, y }: CurveProps) {
  const color = toolColor(tool);
  const outline = line<number>((_, position) => x(position), y).curve(curveMonotoneX);
  const fill = area<number>((_, position) => x(position), BASE, y).curve(curveMonotoneX);
  return (
    <g data-mark>
      <path d={fill(values) ?? ''} fill={color} opacity={0.1} />
      <path
        d={outline(values) ?? ''}
        fill="none"
        stroke={color}
        strokeWidth={2}
        strokeLinejoin="round"
      />
    </g>
  );
}
