import { Facts } from '@/components/ui/Expand';
import { useText } from '@/i18n';
import type { Row } from './BreakdownTable';

/** Isi satu baris rincian: jenis token, porsi cache, dan rata-rata per permintaan. */
export function RowDetails({ row }: { row: Row }) {
  const { t, f } = useText();
  const input = row.input + row.cacheRead + row.cacheWrite;
  const priced = row.tokens - row.unpricedTokens;
  return (
    <div className="grid gap-3 transition duration-200 starting:-translate-y-1 starting:opacity-0">
      {row.detail && <p className="text-xs break-all text-muted select-text">{row.detail}</p>}
      <Facts
        items={[
          [t('types.input'), f.compact(row.input)],
          [t('types.cacheRead'), f.compact(row.cacheRead)],
          [t('types.cacheWrite'), f.compact(row.cacheWrite)],
          [t('types.thinking'), f.compact(row.thinking)],
          [t('types.output'), f.compact(row.output - row.thinking)],
          [t('details.cacheShare'), f.percent(input > 0 ? row.cacheRead / input : 0)],
          [t('details.perRequest'), f.compact(Math.round(row.tokens / Math.max(1, row.requests)))],
          [t('totals.perMillion'), priced > 0 ? f.money((row.cost / priced) * 1e6) : '–'],
          [t('totals.savings'), f.money(row.savings)],
        ]}
      />
    </div>
  );
}
