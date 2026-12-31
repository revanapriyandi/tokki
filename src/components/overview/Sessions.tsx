import { useText } from '@/i18n';
import { folderName } from '@/lib/format';
import { toolColor, toolName } from '@/lib/tools';
import type { Timeline, Track } from '@/lib/types';
import type { SessionKey } from '../session/SessionDialog';
import { Card, CardTitle } from './Card';

const MARKS = 6;
const NAME = 'w-43';

type Props = {
  timeline: Timeline;
  /** Nama hari yang sedang dibuka, atau `null` untuk 24 jam terakhir. */
  day: string | null;
  onOpen: (session: SessionKey) => void;
};

/** Garis waktu sesi dalam satu hari. Sesi yang berjalan bersamaan terlihat bertumpuk. */
export function Sessions({ timeline, day, onOpen }: Props) {
  const { t, f } = useText();
  const { start, end, tracks, sessions, peak } = timeline;
  const share = (time: number) => ((time - start) / Math.max(1, end - start)) * 100;
  const marks = Array.from({ length: MARKS + 1 }, (_, index) => index / MARKS);
  const detail = (track: Track) =>
    `${toolName(track.tool)} · ${f.compact(track.tokens)} · ${f.time(track.spans[0]![0])}–${f.time(track.spans.at(-1)![1])} · ${track.models.map(([name, tokens]) => `${name} ${f.compact(tokens)}`).join(', ')}`;
  // Semua modelnya disebut di petunjuk, sedangkan barisnya cukup model utamanya.
  const mainModel = ({ models }: Track) =>
    models.length > 1 ? `${models[0]![0]} +${models.length - 1}` : (models[0]?.[0] ?? '');

  return (
    <Card className="h-87 px-5 pt-4">
      <CardTitle
        title={day ? t('overview.sessionsOn', { day }) : t('overview.sessions')}
        hint={
          tracks.length > 0
            ? t('overview.sessionsHint', { count: sessions, peak })
            : t('overview.noSessions')
        }
      />
      {tracks.length > 0 && (
        <div className="relative mt-3">
          <div aria-hidden className="absolute inset-y-0 right-0 left-43 h-60">
            {marks.map((mark) => (
              <span
                key={mark}
                className="absolute inset-y-0 w-px bg-line"
                style={{ left: `${mark * 100}%` }}
              />
            ))}
          </div>
          <ul className="relative h-60">
            {tracks.map((track) => (
              <li key={`${track.tool}/${track.id}`}>
                <button
                  type="button"
                  title={detail(track)}
                  onClick={() => onOpen({ id: track.id, tool: track.tool })}
                  className="-mx-3 flex h-10 w-[calc(100%+24px)] items-center rounded-md px-3 text-left transition-colors hover:bg-sunken"
                >
                  <span className={`flex shrink-0 items-center gap-2 pr-3 ${NAME}`}>
                    <span
                      data-mark
                      className="size-1.5 shrink-0 rounded-full"
                      style={{ background: toolColor(track.tool) }}
                    />
                    <span className="min-w-0 leading-4.5">
                      <span className="block truncate">
                        {folderName(track.project) || t('breakdown.noProject')}
                      </span>
                      <span className="block truncate text-xs text-muted">{mainModel(track)}</span>
                    </span>
                  </span>
                  <span className="wipe relative h-3 flex-1">
                    <span className="absolute inset-x-0 top-1/2 h-px bg-line" />
                    {track.spans.map(([from, to]) => (
                      <span
                        key={from}
                        data-mark
                        className="absolute h-3 min-w-1 rounded-[3px]"
                        style={{
                          // Potongan sesaat di ujung tidak keluar dari tepi kanannya.
                          left: `min(${share(from)}%, 100% - 4px)`,
                          width: `${share(to) - share(from)}%`,
                          background: toolColor(track.tool),
                        }}
                      />
                    ))}
                  </span>
                </button>
              </li>
            ))}
          </ul>
          <div aria-hidden className="relative mt-2 ml-43 h-4 text-xs text-muted">
            {marks.map((mark, index) => (
              <span
                key={mark}
                className="absolute"
                style={{
                  left: `${mark * 100}%`,
                  transform: `translateX(${index === 0 ? 0 : index === MARKS ? -100 : -50}%)`,
                }}
              >
                {f.time(start + (end - start) * mark)}
              </span>
            ))}
          </div>
        </div>
      )}
    </Card>
  );
}
