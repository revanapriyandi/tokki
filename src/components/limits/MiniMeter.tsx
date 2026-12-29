import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { toolName } from '@/lib/tools';
import type { Limit } from '@/lib/types';
import { windowName } from './windowName';

type Props = { tool: string; limit: Limit; showReset?: boolean };

/** Satu limit dalam dua baris, untuk pratinjau dan gelembung maskot. */
export function MiniMeter({ tool, limit, showReset }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  return (
    <div className="text-xs">
      <p className="flex justify-between gap-2">
        <span className="truncate font-medium">
          {toolName(tool)}, {windowName(t, limit).toLowerCase()}
        </span>
        <span className="tabular-nums">{f.wholePercent(limit.used / 100)}</span>
      </p>
      <Bar used={limit.used} color={levelColor(limit.used, settings)} />
      {showReset && limit.resetsAt !== null && (
        <p className="mt-1 text-muted">
          {t('limits.resets', { time: f.dateTime(limit.resetsAt) })}
        </p>
      )}
    </div>
  );
}

type Levels = { warnPercent: number; criticalPercent: number };

export const levelColor = (used: number, levels: Levels) =>
  used >= levels.criticalPercent ? 'bad' : used >= levels.warnPercent ? 'warn' : 'good';

export function Bar({ used, color }: { used: number; color: string }) {
  return (
    <span
      aria-hidden
      className="mt-1 block h-1.5 overflow-hidden rounded-full"
      style={{ background: `color-mix(in oklab, var(--${color}-fill) 24%, var(--bg))` }}
    >
      <span
        data-mark
        className="grow-x block h-full rounded-full"
        style={{ width: `${Math.min(100, used)}%`, background: `var(--${color}-fill)` }}
      />
    </span>
  );
}
