import { useText } from '@/i18n';
import type { Totals } from '@/lib/types';

/** Satu warna bertingkat: ini bagian dari satu keseluruhan, bukan alat yang berbeda. */
const SHADES = [100, 28, 62, 44, 80];

export function TypeBar({ totals }: { totals: Totals }) {
  const { t, f } = useText();
  const parts = [
    { label: t('types.input'), value: totals.input },
    { label: t('types.cacheRead'), value: totals.cacheRead },
    { label: t('types.cacheWrite'), value: totals.cacheWrite },
    { label: t('types.thinking'), value: totals.thinking },
    { label: t('types.output'), value: totals.output - totals.thinking },
  ].map((part, index) => ({
    ...part,
    color: `color-mix(in oklab, var(--ink) ${SHADES[index]}%, var(--bg))`,
  }));

  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">{t('types.title')}</h2>
      <div aria-hidden className="grow-x flex h-2.5 gap-0.5 overflow-hidden rounded-full">
        {parts
          .filter((part) => part.value > 0)
          .map((part) => (
            <span
              key={part.label}
              data-mark
              className="min-w-1 basis-0"
              style={{ flexGrow: part.value, background: part.color }}
            />
          ))}
      </div>
      <dl className="mt-3 flex flex-wrap gap-x-6 gap-y-1.5">
        {parts.map((part) => (
          <div key={part.label} className="flex items-baseline gap-2">
            <span
              data-mark
              aria-hidden
              className="size-2.5 rounded-[3px]"
              style={{ background: part.color }}
            />
            <dt className="text-muted">{part.label}</dt>
            <dd className="font-medium tabular-nums">{f.compact(part.value)}</dd>
            <dd className="text-muted tabular-nums">{f.percent(part.value / totals.tokens)}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
