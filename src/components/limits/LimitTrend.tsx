import { useWidth } from '@/hooks/useWidth';
import { useText } from '@/i18n';
import type { Limit, Point } from '@/lib/types';

const HEIGHT = 48;
const MINUTE = 60_000;

type Props = { limit: Limit; points: Point[]; now: number; color: string; runsOut: number | null };

/**
 * Pemakaian sepanjang satu periode. Garis putus-putus adalah laju yang pas habis saat reset,
 * dan garis tipis adalah perkiraan bila laju terakhir berlanjut.
 */
export function LimitTrend({ limit, points, now, color, runsOut }: Props) {
  const { t, f } = useText();
  const [ref, width] = useWidth<HTMLDivElement>();
  const end = limit.resetsAt!;
  const start = end - limit.minutes * MINUTE;
  const x = (time: number) => ((time - start) / (end - start)) * width;
  const y = (used: number) => HEIGHT - 2 - (Math.min(100, used) / 100) * (HEIGHT - 4);
  const current = points.filter(([time]) => time >= start && time <= now);
  const first = current[0];
  if (!first) return null;

  // Limit hanya dicatat saat berubah, jadi nilainya tetap sampai titik berikutnya.
  const path = current.reduce(
    (line, [time, used]) => `${line} H${x(time)} V${y(used)}`,
    `M${x(first[0])},${y(first[1])}`,
  );

  return (
    <div ref={ref}>
      {width > 0 && (
        <svg
          role="img"
          aria-label={t('limits.trend', { count: f.number(current.length) })}
          width={width}
          height={HEIGHT}
          className="mb-2 block"
        >
          <line x1={0} x2={width} y1={HEIGHT - 1} y2={HEIGHT - 1} stroke="var(--line)" />
          <line
            x1={0}
            x2={width}
            y1={y(0)}
            y2={y(100)}
            stroke="var(--edge)"
            strokeDasharray="4 4"
          />
          <path d={`${path} H${x(now)}`} fill="none" stroke={color} strokeWidth={2} data-mark />
          {runsOut !== null && (
            <line
              x1={x(now)}
              x2={x(runsOut)}
              y1={y(limit.used)}
              y2={y(100)}
              stroke={color}
              strokeWidth={1}
            />
          )}
          <circle
            cx={Math.min(width - 4, x(now))}
            cy={y(limit.used)}
            r={4}
            fill={color}
            stroke="var(--bg)"
            strokeWidth={2}
            data-mark
          />
        </svg>
      )}
    </div>
  );
}
