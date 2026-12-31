import { area, line } from 'd3-shape';
import { useState, type KeyboardEvent } from 'react';
import { useWidth } from '@/hooks/useWidth';
import { useText } from '@/i18n';
import { ticks } from '@/lib/scale';
import { toolColor } from '@/lib/tools';
import type { SessionDetail, SessionPoint } from '@/lib/types';

const HEIGHT = 190;
const LEFT = 48;
const RIGHT = 8;
const TOP = 6;
const BASE = HEIGHT - 28;

/** Isi konteks tiap permintaan. Garis tegak menandai saat konteksnya diringkas. */
export function ContextPlot({ detail }: { detail: SessionDetail }) {
  const { t, f } = useText();
  const [ref, width] = useWidth<HTMLDivElement>();
  const [hovered, setHovered] = useState<number | null>(null);
  const { points, window } = detail;
  const last = points.length - 1;
  const index = hovered === null ? null : Math.min(hovered, last);
  const scale = ticks(Math.max(...points.map((point) => point.tokens)));
  const step = Math.max(0, width - LEFT - RIGHT) / Math.max(1, last);
  const x = (position: number) => LEFT + position * step;
  const y = (tokens: number) => BASE - (tokens / scale.at(-1)!) * (BASE - TOP);
  const color = toolColor(detail.tool);

  const text = ({ at, tokens, compacted }: SessionPoint) =>
    [
      `${f.dateTime(at)}: ${f.compact(tokens)}`,
      window !== null && ` (${f.wholePercent(tokens / window)})`,
      compacted && `, ${t('session.justCompacted')}`,
    ]
      .filter(Boolean)
      .join('');

  const move = (position: number) => setHovered(Math.min(last, Math.max(0, position)));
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
    if (!(event.key in target)) return;
    event.preventDefault();
    move(target[event.key]!);
  };

  return (
    <div
      ref={ref}
      role="slider"
      tabIndex={0}
      aria-label={`${t('session.context')}. ${t('chart.hint')}`}
      aria-valuemin={0}
      aria-valuemax={last}
      aria-valuenow={index ?? last}
      aria-valuetext={text(points[index ?? last]!)}
      onKeyDown={onKeyDown}
      onBlur={() => setHovered(null)}
      onPointerMove={(event) => {
        const offset = event.clientX - event.currentTarget.getBoundingClientRect().left - LEFT;
        move(Math.round(offset / Math.max(step, 1e-3)));
      }}
      onPointerLeave={() => setHovered(null)}
      className="relative rounded-md"
      style={{ height: HEIGHT }}
    >
      {width > 0 && (
        <svg width={width} height={HEIGHT} aria-hidden className="block text-xs">
          {scale.map((tick) => (
            <g key={tick}>
              <line x1={LEFT} x2={width - RIGHT} y1={y(tick)} y2={y(tick)} stroke="var(--line)" />
              <text x={LEFT - 10} y={y(tick)} dy="0.32em" textAnchor="end" fill="var(--muted)">
                {f.compact(tick)}
              </text>
            </g>
          ))}
          <g data-mark className="wipe">
            <path
              d={
                area<SessionPoint>(
                  (_, position) => x(position),
                  BASE,
                  (one) => y(one.tokens),
                )(points) ?? ''
              }
              fill={color}
              opacity={0.12}
            />
            {points.map(
              (point, position) =>
                point.compacted && (
                  <line
                    key={point.at}
                    x1={x(position)}
                    x2={x(position)}
                    y1={TOP}
                    y2={BASE}
                    stroke="var(--warn-fill)"
                  />
                ),
            )}
            <path
              d={
                line<SessionPoint>(
                  (_, position) => x(position),
                  (one) => y(one.tokens),
                )(points) ?? ''
              }
              fill="none"
              stroke={color}
              strokeWidth={2}
              strokeLinejoin="round"
            />
          </g>
          <text x={LEFT} y={HEIGHT - 6} fill="var(--muted)">
            {f.dateTime(points[0]!.at)}
          </text>
          <text x={width - RIGHT} y={HEIGHT - 6} textAnchor="end" fill="var(--muted)">
            {f.dateTime(points[last]!.at)}
          </text>
          {index !== null && (
            <circle
              data-mark
              cx={x(index)}
              cy={y(points[index]!.tokens)}
              r={4.5}
              fill={color}
              stroke="var(--raised)"
              strokeWidth={2}
            />
          )}
        </svg>
      )}
      {index !== null && (
        <span
          aria-hidden
          className="pointer-events-none absolute rounded-md border bg-raised px-2.5 py-1 text-xs whitespace-nowrap shadow-lg"
          style={{
            // Tetap di dalam grafiknya di kedua ujung.
            left: x(index),
            top: Math.max(0, y(points[index]!.tokens) - 38),
            transform: `translateX(${(-index / Math.max(1, last)) * 100}%)`,
          }}
        >
          {text(points[index]!)}
        </span>
      )}
    </div>
  );
}
