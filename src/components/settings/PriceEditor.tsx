import { Check } from 'lucide-react';
import { useId, useRef, useState, type ClipboardEvent, type FormEvent } from 'react';
import { Button } from '@/components/ui/Button';
import { Picker } from '@/components/ui/Picker';
import { useText } from '@/i18n';
import {
  PRICE_FIELDS,
  readPrice,
  splitNumbers,
  worth,
  writePrice,
  type PriceDraft,
} from '@/lib/prices';
import type { ModelPrice, Price } from '@/lib/types';

const FIELD =
  'mt-1 block h-8 w-full rounded-md border border-edge bg-transparent px-3 text-sm text-ink tabular-nums';
const NONE = '*';

type Props = {
  /** Kosong berarti model baru yang namanya diketik sendiri. */
  entry?: ModelPrice;
  known: ModelPrice[];
  custom?: Price;
  hasNext: boolean;
  onSave: (model: string, price: Price) => void;
  onRemove: (model: string) => void;
  onCancel: () => void;
};

/** Empat kotak harga. Enter menyimpan, dan beberapa angka bisa ditempel sekaligus. */
export function PriceEditor({ entry, known, custom, hasNext, onSave, onRemove, onCancel }: Props) {
  const { t, f } = useText();
  const id = useId();
  const form = useRef<HTMLFormElement>(null);
  const start = custom ?? entry?.official;
  const [name, setName] = useState('');
  const [draft, setDraft] = useState<PriceDraft>(start ? writePrice(start) : ['', '', '', '']);
  const price = readPrice(draft);
  const model = entry?.model ?? name.trim();
  const long = entry?.official?.long;
  const copyable = known.filter((one) => one.official && one.model !== model);

  const change = (index: number, value: string) =>
    setDraft(draft.map((old, at) => (at === index ? value : old)) as PriceDraft);
  const onPaste = (event: ClipboardEvent, index: number) => {
    const numbers = splitNumbers(event.clipboardData.getData('text'));
    if (numbers.length < 2) return;
    event.preventDefault();
    setDraft(draft.map((old, at) => numbers[at - index] ?? old) as PriceDraft);
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (price && model) return onSave(model, price);
    // Belum lengkap: Enter membawa ke kotak wajib yang masih kosong.
    [...form.current!.querySelectorAll('input')].find((input) => !input.value)?.focus();
  };

  return (
    <form
      ref={form}
      onSubmit={submit}
      aria-label={entry ? t('prices.edit', { model }) : t('prices.add')}
      className="mb-3 grid gap-3 rounded-xl bg-sunken p-4 transition duration-200 starting:-translate-y-1 starting:opacity-0"
    >
      {!entry && (
        <label htmlFor={`${id}-name`} className="text-xs text-muted">
          {t('prices.name')}
          <input
            id={`${id}-name`}
            // eslint-disable-next-line jsx-a11y/no-autofocus -- isian ini baru dibuka oleh pengguna
            autoFocus
            maxLength={120}
            value={name}
            placeholder={t('prices.nameHint')}
            onChange={(event) => setName(event.target.value)}
            className={FIELD}
          />
        </label>
      )}
      <div className="grid grid-cols-[repeat(4,minmax(0,1fr))_12rem] items-end gap-3">
        {PRICE_FIELDS.map((field, index) => (
          <label key={field} htmlFor={`${id}-${field}`} className="text-xs text-muted">
            {t(`price.${field}`)}
            <input
              id={`${id}-${field}`}
              // eslint-disable-next-line jsx-a11y/no-autofocus -- isian ini baru dibuka oleh pengguna
              autoFocus={Boolean(entry) && index === 0}
              inputMode="decimal"
              autoComplete="off"
              value={draft[index]}
              placeholder={index > 1 ? draft[0] : '0'}
              onChange={(event) => change(index, event.target.value)}
              onPaste={(event) => onPaste(event, index)}
              className={`${FIELD} text-right`}
            />
          </label>
        ))}
        <div className="grid gap-1 text-xs text-muted">
          <span>{t('prices.copyFrom')}</span>
          <div className="text-sm text-ink *:w-full">
            <Picker
              label={t('prices.copyFrom')}
              value={NONE}
              onChange={(value) => {
                const source = copyable.find((one) => one.model === value)?.official;
                if (source) setDraft(writePrice(source));
              }}
              options={[
                { value: NONE, label: t('prices.choose') },
                ...copyable.map((one) => ({
                  value: one.model,
                  label: one.model,
                  hint: `${f.rate(one.official!.input)} / ${f.rate(one.official!.output)}`,
                })),
              ]}
            />
          </div>
        </div>
      </div>
      <p className="text-xs text-pretty text-muted">{t('prices.paste')}</p>
      {price && entry && entry.totals.tokens > 0 && (
        <p className="text-xs font-medium">
          {t('prices.worth', { value: f.money(worth(entry.totals, price)) })}
        </p>
      )}
      {long && (
        <p className="text-xs text-muted">
          {t('prices.long', {
            above: f.compact(long.above),
            input: f.rate(long.input),
            output: f.rate(long.output),
          })}
        </p>
      )}
      <div className="flex gap-2">
        <Button type="submit" variant="solid" disabled={!price || !model}>
          <Check aria-hidden className="size-4" />
          {t(hasNext ? 'prices.saveNext' : 'prices.save')}
        </Button>
        <Button onClick={onCancel}>{t('connections.cancel')}</Button>
        {custom && (
          <Button variant="quiet" onClick={() => onRemove(model)}>
            {t(entry?.official ? 'prices.restore' : 'prices.remove')}
          </Button>
        )}
      </div>
    </form>
  );
}
