import { toolColor, toolName } from '@/lib/tools';

type Props = {
  title: string;
  rows: { tool: string; value: string }[];
  hint?: string;
  x: number;
  /** Pindah ke kiri garis agar tidak keluar dari grafik. */
  flip: boolean;
};

export function PlotTooltip({ title, rows, hint, x, flip }: Props) {
  return (
    <div
      aria-hidden
      className="pointer-events-none absolute top-3 z-10 min-w-44 rounded-lg border bg-raised px-3 py-2 shadow-lg"
      style={{ left: x, transform: flip ? 'translateX(calc(-100% - 12px))' : 'translateX(12px)' }}
    >
      <p className="mb-1.5 text-xs whitespace-nowrap text-muted">{title}</p>
      {rows.map((row) => (
        <p key={row.tool} className="flex items-center gap-2 whitespace-nowrap">
          <span className="h-0.5 w-3 rounded" style={{ background: toolColor(row.tool) }} />
          <strong className="font-semibold tabular-nums">{row.value}</strong>
          <span className="text-muted">{toolName(row.tool)}</span>
        </p>
      ))}
      {hint && <p className="mt-1.5 text-xs text-muted">{hint}</p>}
    </div>
  );
}
