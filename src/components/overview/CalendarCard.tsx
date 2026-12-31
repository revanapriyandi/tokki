import { Sparkles } from 'lucide-react';
import { useState, type KeyboardEvent, type PointerEvent } from 'react';
import { Button } from '@/components/ui/Button';
import { useLive } from '@/hooks/useLive';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Calendar } from '@/lib/types';
import { Card, CardTitle } from './Card';
import { RecapStory } from './RecapStory';

const WEEKS = 53;
const COLUMNS = { gridTemplateColumns: `repeat(${WEEKS}, minmax(0, 1fr))` };
const LEVELS = [0, 1 / 16, 1 / 4, 9 / 16, 1];

/** Kalender satu tahun: satu kotak untuk setiap hari, makin pekat makin banyak tokennya. */
export function CalendarCard({ onOpenDay }: { onOpenDay: (start: number) => void }) {
  const { t, f } = useText();
  const { data } = useLive(api.usageCalendar, 'usage-changed');
  const { data: recap } = useLive(api.yearRecap, 'usage-changed');
  const [telling, setTelling] = useState(false);
  const [picked, setPicked] = useState<number | null>(null);
  const spoken = ({ start, tokens, cost }: Calendar['days'][number]) =>
    tokens === 0
      ? t('overview.calendarNone', { day: f.weekday(start) })
      : t('overview.calendarDay', {
          day: f.weekday(start),
          tokens: f.compact(tokens),
          cost: f.money(cost),
        });
  const busiest = data && data.busiest !== null ? data.days[data.busiest]! : null;
  const chosen = data && picked !== null ? data.days[picked] : undefined;

  return (
    <Card className="px-5 pt-4 pb-4">
      <div className="flex items-start justify-between gap-6">
        <CardTitle title={t('overview.calendar')} hint={t('overview.calendarHint')} />
        <p className="mt-1.5 ml-auto text-muted">
          {chosen
            ? spoken(chosen)
            : busiest &&
              t('overview.calendarBusiest', {
                day: f.weekday(busiest.start),
                tokens: f.compact(busiest.tokens),
              })}
        </p>
        {recap && (
          <Button onClick={() => setTelling(true)}>
            <Sparkles aria-hidden className="size-4" />
            {t('recap.title', { year: String(recap.year) })}
          </Button>
        )}
      </div>
      {recap && telling && <RecapStory recap={recap} onClose={() => setTelling(false)} />}
      {data ? (
        <>
          <Grid
            calendar={data}
            picked={picked}
            spoken={spoken(data.days[picked ?? data.days.length - 1]!)}
            onPick={setPicked}
            onOpen={(index) => {
              const day = data.days[index]!;
              if (day.tokens > 0) onOpenDay(day.start);
            }}
          />
          <div className="mt-3 flex items-center justify-between text-xs">
            <p>
              {[
                t('overview.active', { count: f.number(data.active) }),
                t('overview.streak', { count: f.number(data.streak) }),
                t('overview.longest', { count: f.number(data.longest) }),
              ].join(' · ')}
            </p>
            <p aria-hidden className="flex items-center gap-1 text-muted">
              <span className="mr-1">{t('overview.less')}</span>
              {LEVELS.map((level) => (
                <span
                  key={level}
                  data-mark
                  className="size-3 rounded-[3px]"
                  style={{ background: shade(level) }}
                />
              ))}
              <span className="ml-1">{t('overview.more')}</span>
            </p>
          </div>
        </>
      ) : (
        <div className="mt-4 h-40 animate-pulse rounded-md bg-sunken" />
      )}
    </Card>
  );
}

type GridProps = {
  calendar: Calendar;
  picked: number | null;
  spoken: string;
  onPick: (index: number | null) => void;
  onOpen: (index: number) => void;
};

function Grid({ calendar: { days, busiest }, picked, spoken, onPick, onOpen }: GridProps) {
  const { t, f } = useText();
  const last = days.length - 1;
  const most = busiest === null ? 1 : days[busiest]!.tokens;
  const monthOf = (index: number) => new Date(days[index]!.start).getMonth();
  const monthName = (index: number) =>
    f.day(days[index]!.start).replace(/\d+/g, '').replace(/[.,]/g, '').trim();

  const onKeyDown = (event: KeyboardEvent) => {
    const from = picked ?? last;
    const target: Record<string, number> = {
      ArrowLeft: from - 7,
      ArrowRight: from + 7,
      ArrowUp: from - 1,
      ArrowDown: from + 1,
      Home: 0,
      End: last,
    };
    if (event.key in target) {
      event.preventDefault();
      onPick(Math.min(last, Math.max(0, target[event.key]!)));
    } else if (event.key === 'Enter') {
      onOpen(from);
    }
  };
  const under = (event: PointerEvent | React.MouseEvent) => {
    const index = (event.target as HTMLElement).dataset.day;
    return index === undefined ? null : Number(index);
  };

  return (
    <div className="mt-3 grid grid-cols-[2.5rem_minmax(0,1fr)] text-xs text-muted">
      <span />
      <div aria-hidden className="grid h-5" style={COLUMNS}>
        {Array.from({ length: WEEKS - 1 }, (_, week) => week)
          .filter(
            (week) => week > 0 && week < WEEKS - 2 && monthOf(week * 7) !== monthOf((week - 1) * 7),
          )
          .map((week) => (
            <span
              key={week}
              className="row-start-1 whitespace-nowrap"
              style={{ gridColumnStart: week + 1 }}
            >
              {monthName(week * 7)}
            </span>
          ))}
      </div>
      <div aria-hidden className="grid grid-rows-7">
        {[0, 1, 2, 3, 4, 5, 6].map((day) => (
          <span key={day} className="flex items-center leading-none">
            {day % 2 === 0 && day < 6 && f.weekdayShort(days[day]!.start)}
          </span>
        ))}
      </div>
      <div
        role="slider"
        tabIndex={0}
        aria-label={`${t('overview.calendar')}. ${t('overview.calendarHint')}`}
        aria-valuemin={0}
        aria-valuemax={last}
        aria-valuenow={picked ?? last}
        aria-valuetext={spoken}
        onKeyDown={onKeyDown}
        onPointerMove={(event) => onPick(under(event))}
        onPointerLeave={() => onPick(null)}
        onBlur={() => onPick(null)}
        onClick={(event) => {
          const index = under(event);
          if (index !== null) onOpen(index);
        }}
        className="wipe grid grid-flow-col grid-rows-7 gap-[3px] rounded-md"
        style={COLUMNS}
      >
        {days.map((day, index) => (
          <span
            key={day.start}
            data-day={index}
            data-mark
            className={
              'aspect-square rounded-[3px]' +
              (index === picked ? ' outline-2 outline-ink' : '') +
              (day.tokens > 0 ? ' cursor-pointer' : '')
            }
            style={{ background: shade(day.tokens / most) }}
          />
        ))}
      </div>
    </div>
  );
}

/** Akar kuadrat membuat hari yang sepi tetap terbedakan dari hari kosong. */
function shade(share: number) {
  if (share <= 0) return 'var(--sunken)';
  return `color-mix(in oklab, var(--activity) ${18 + 82 * Math.sqrt(share)}%, var(--raised))`;
}
