import { useState } from 'react';
import { useText } from '@/i18n';
import { sceneOf } from '@/lib/motion';
import type { Measure, Summary } from '@/lib/types';

/** Senin, 1 Januari 2024: titik awal untuk menulis nama hari menurut bahasa. */
const MONDAY = new Date(2024, 0, 1);
const HOUR_LABELS = [0, 6, 12, 18, 23];

type Cell = { day: number; hour: number };

/** Pola jam kerja: kapan token paling banyak terpakai dalam seminggu. */
export function ActivityGrid({ summary, measure }: { summary: Summary; measure: Measure }) {
  const { t, f } = useText();
  const [hovered, setHovered] = useState<Cell | null>(null);
  const cells = summary.activity.flatMap((hours, day) =>
    hours.map((value, hour) => ({ day, hour, value: value[measure] })),
  );
  const busiest = cells.reduce((top, cell) => (cell.value > top.value ? cell : top));
  const shown = hovered
    ? cells.find((cell) => cell.day === hovered.day && cell.hour === hovered.hour)!
    : busiest;
  const dayTime = ({ day, hour }: Cell) => new Date(2024, 0, 1 + day, hour).getTime();
  const amount = measure === 'cost' ? f.money : f.compact;
  const sentence = t(hovered ? 'activity.at' : 'activity.busiest', {
    time: f.hourOfWeek(dayTime(shown)),
    value: amount(shown.value),
  });

  return (
    <section>
      <div className="mb-3 flex flex-wrap items-baseline justify-between gap-x-6">
        <h2 className="text-[15px] font-semibold">{t('activity.title')}</h2>
        <p className="text-muted">{sentence}</p>
      </div>
      <div
        role="img"
        aria-label={`${t('activity.title')}. ${sentence}`}
        key={sceneOf(summary, measure)}
        className="wipe grid grid-cols-[2.5rem_repeat(24,minmax(0,1fr))] gap-0.5 text-xs text-muted"
        onPointerLeave={() => setHovered(null)}
      >
        {summary.activity.map((hours, day) => [
          <span key={day} className="self-center">
            {f.weekdayShort(MONDAY.getTime() + day * 86_400_000)}
          </span>,
          ...hours.map((value, hour) => (
            <span
              key={`${day}-${hour}`}
              data-mark
              onPointerEnter={() => setHovered({ day, hour })}
              className="h-5 rounded-[3px] hover:outline-2 hover:outline-ink"
              style={{ background: shade(value[measure], busiest.value) }}
            />
          )),
        ])}
        <span />
        {Array.from({ length: 24 }, (_, hour) => (
          <span key={hour} className="overflow-visible whitespace-nowrap">
            {HOUR_LABELS.includes(hour) && String(hour).padStart(2, '0')}
          </span>
        ))}
      </div>
    </section>
  );
}

/** Akar kuadrat membuat jam yang sepi tetap terbedakan dari jam kosong. */
function shade(value: number, largest: number) {
  if (value <= 0) return 'var(--sunken)';
  const strength = 18 + 82 * Math.sqrt(value / largest);
  return `color-mix(in oklab, var(--activity) ${strength}%, var(--bg))`;
}
