import { useMemo, useState, type KeyboardEvent } from 'react';
import { useWidth } from '@/hooks/useWidth';
import { useText } from '@/i18n';
import { nth } from '@/lib/motion';
import { bars as barsOf } from '@/lib/overview';
import { ticks } from '@/lib/scale';
import { toolColor, toolName } from '@/lib/tools';
import type { Summary } from '@/lib/types';
import { PlotTooltip } from '../usage/PlotTooltip';
import { Card, CardTitle } from './Card';

const HEIGHT = 256;
const LEFT = 44;
const BOTTOM = 24;
const TOP = 8;
const BASE = HEIGHT - BOTTOM;

type Props = { summary: Summary; onOpenDay: (start: number) => void };

/** Token sepanjang rentang sebagai batang bertumpuk menurut alat. */
export function Bars({ summary, onOpenDay }: Props) {
  const { t, f } = useText();
  const [ref, width] = useWidth<HTMLDivElement>();
  const [hovered, setHovered] = useState<number | null>(null);
  const { bars, weekly } = useMemo(() => barsOf(summary), [summary]);
  const { hourly, tools } = summary;
  const last = bars.length - 1;
  const index = hovered === null ? null : Math.min(hovered, last);
  const opens = !hourly && !weekly;

  const scale = ticks(Math.max(...bars.map((bar) => bar.tokens.reduce((a, b) => a + b, 0))));
  const top = scale.at(-1)!;
  const step = Math.max(0, width - LEFT) / bars.length;
  const wide = Math.min(36, step * 0.74);
  const high = (tokens: number) => (tokens / top) * (BASE - TOP);
  const spacing = Math.max(1, Math.ceil(56 / Math.max(step, 1)));

  const title = t(hourly ? 'chart.tokensHourly' : weekly ? 'overview.weekly' : 'chart.tokensDaily');
  const hint = t(hourly ? 'overview.eachHour' : weekly ? 'overview.eachWeek' : 'overview.eachDay');
  const name = (start: number) =>
    hourly
      ? f.dateTime(start)
      : weekly
        ? t('overview.weekOf', { day: f.day(start) })
        : f.weekday(start);
  const rows = (position: number) =>
    tools
      .map(({ tool }, order) => ({ tool, tokens: bars[position]!.tokens[order]! }))
      .filter((row) => row.tokens > 0)
      .map((row) => ({ tool: row.tool, value: f.compact(row.tokens) }));
  const spoken = (position: number) =>
    [
      name(bars[position]!.start),
      ...rows(position).map((row) => `${toolName(row.tool)} ${row.value}`),
    ].join(', ');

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
    } else if (event.key === 'Enter' && opens) {
      onOpenDay(bars[from]!.start);
    }
  };

  return (
    <Card className="px-5 pt-4 pb-4">
      <CardTitle title={title} hint={hint} />
      <div
        ref={ref}
        role="slider"
        tabIndex={0}
        aria-label={`${title}. ${t(opens ? 'chart.hintDaily' : 'chart.hint')}`}
        aria-valuemin={0}
        aria-valuemax={last}
        aria-valuenow={index ?? last}
        aria-valuetext={spoken(index ?? last)}
        onKeyDown={onKeyDown}
        onFocus={(event) => event.target.matches(':focus-visible') && setHovered(last)}
        onBlur={() => setHovered(null)}
        onPointerMove={(event) => {
          const offset = event.clientX - event.currentTarget.getBoundingClientRect().left - LEFT;
          setHovered(offset < 0 ? null : Math.min(last, Math.floor(offset / Math.max(step, 1e-3))));
        }}
        onPointerLeave={() => setHovered(null)}
        onClick={() => index !== null && opens && onOpenDay(bars[index]!.start)}
        className="relative mt-3 rounded-md"
        style={{ height: HEIGHT, cursor: opens ? 'pointer' : 'default' }}
      >
        {width > 0 && (
          <svg width={width} height={HEIGHT} aria-hidden className="block text-xs">
            {scale.map((tick) => (
              <g key={tick}>
                <line
                  x1={LEFT}
                  x2={width}
                  y1={BASE - high(tick)}
                  y2={BASE - high(tick)}
                  stroke="var(--line)"
                />
                <text
                  x={LEFT - 10}
                  y={BASE - high(tick)}
                  dy="0.32em"
                  textAnchor="end"
                  fill="var(--muted)"
                >
                  {f.compact(tick)}
                </text>
              </g>
            ))}
            {bars.map((bar, position) => {
              const middle = LEFT + (position + 0.5) * step;
              let y = BASE;
              return (
                <g key={bar.start}>
                  <g
                    className="transition-opacity duration-150"
                    opacity={index === null || index === position ? 1 : 0.32}
                  >
                    <g
                      data-mark
                      className="grow-y"
                      style={{
                        ...nth(2 + Math.floor((position * 5) / bars.length)),
                        transformOrigin: `0 ${BASE}px`,
                      }}
                    >
                      {bar.tokens.map((tokens, order) => {
                        if (tokens <= 0) return null;
                        y -= high(tokens);
                        const size = Math.max(0.75, high(tokens) - 1);
                        return (
                          <rect
                            key={tools[order]!.tool}
                            x={middle - wide / 2}
                            y={y}
                            width={wide}
                            height={size}
                            rx={Math.min(2.5, size / 2)}
                            fill={toolColor(tools[order]!.tool)}
                          />
                        );
                      })}
                    </g>
                  </g>
                  {(last - position) % spacing === 0 && (
                    <text
                      x={Math.min(width - 20, Math.max(LEFT + 20, middle))}
                      y={HEIGHT - 4}
                      textAnchor="middle"
                      fill="var(--muted)"
                    >
                      {hourly ? f.time(bar.start) : f.day(bar.start)}
                    </text>
                  )}
                </g>
              );
            })}
          </svg>
        )}
        {index !== null && (
          <PlotTooltip
            title={name(bars[index]!.start)}
            rows={rows(index)}
            hint={opens ? t('chart.clickHint') : undefined}
            x={LEFT + (index + 0.5) * step}
            flip={index > last / 2}
          />
        )}
      </div>
    </Card>
  );
}
