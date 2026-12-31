import { useShortList } from '@/components/ui/Expand';
import { useText } from '@/i18n';
import { nth } from '@/lib/motion';
import { cacheRatio } from '@/lib/overview';
import { toolColor, toolName } from '@/lib/tools';
import type { Group, Summary } from '@/lib/types';
import { Card, CardTitle } from './Card';

const VISIBLE = 6;
const COLUMNS =
  'grid grid-cols-[27fr_23fr_10fr_14fr_12fr_14fr] items-center text-right tabular-nums';

type Props = { summary: Summary; onOpen: (model: Group) => void };

/** Setiap model yang dipakai dalam rentang ini, dengan token, biaya, dan porsi cache-nya. */
export function Models({ summary, onOpen }: Props) {
  const { t, f } = useText();
  const [visible, showAll] = useShortList(summary.models, VISIBLE);
  return (
    <Card className="px-5 pt-4 pb-3">
      <CardTitle
        title={t('overview.models')}
        hint={t('overview.modelsHint', { count: f.number(summary.models.length) })}
      />
      <div aria-hidden className={`${COLUMNS} mt-2 h-7 text-xs text-muted`}>
        <span />
        <span className="text-left">{t('breakdown.share')}</span>
        <span>{t('breakdown.tokens')}</span>
        <span>{t('breakdown.cost')}</span>
        <span>{t('breakdown.requests')}</span>
        <span>{t('details.cacheShare')}</span>
      </div>
      <ul className="divide-y border-t">
        {visible.map((model, index) => (
          <li key={`${model.tool}/${model.name}`}>
            <Row
              model={model}
              share={model.tokens / Math.max(1, summary.totals.tokens)}
              index={index}
              onOpen={() => onOpen(model)}
            />
          </li>
        ))}
      </ul>
      {showAll}
    </Card>
  );
}

type RowProps = { model: Group; share: number; index: number; onOpen: () => void };

function Row({ model, share, index, onOpen }: RowProps) {
  const { t, f } = useText();
  const isPriced = model.unpricedTokens < model.tokens;
  return (
    <button
      type="button"
      onClick={onOpen}
      className={`${COLUMNS} -mx-3 h-12 w-[calc(100%+24px)] rounded-md px-3 transition-colors hover:bg-sunken`}
    >
      <span className="flex min-w-0 items-center gap-2 pr-4 text-left">
        <span
          data-mark
          className="size-2 shrink-0 rounded-full"
          style={{ background: toolColor(model.tool) }}
        />
        <span className="min-w-0 leading-5" title={model.name}>
          <span className="block truncate font-medium">{model.name}</span>
          <span className="block truncate text-xs text-muted">{toolName(model.tool)}</span>
        </span>
      </span>
      <span className="flex items-center gap-2.5">
        <span className="h-1.5 flex-1 rounded-full bg-sunken">
          <span
            data-mark
            className="grow-x block h-full min-w-1 rounded-full"
            style={{
              ...nth(index),
              width: `${share * 100}%`,
              background: toolColor(model.tool),
            }}
          />
        </span>
        <span className="w-14 text-left">{f.percent(share)}</span>
      </span>
      <span className="font-medium">{f.compact(model.tokens)}</span>
      <span className={isPriced ? undefined : 'text-muted'}>
        {isPriced ? f.money(model.cost) : t('breakdown.noPrice')}
      </span>
      <span>{f.number(model.requests)}</span>
      <span>{f.percent(cacheRatio(model))}</span>
    </button>
  );
}
