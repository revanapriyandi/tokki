import { useCallback, type FormEvent } from 'react';
import { Button } from '@/components/ui/Button';
import { useLive } from '@/hooks/useLive';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Price } from '@/lib/types';
import { Section } from './fields';

const FIELDS = ['input', 'output', 'cacheRead', 'cacheWrite'] as const;

/** Hanya menampilkan model tanpa harga resmi, ditambah yang sudah diisi pengguna. */
export function PriceSection() {
  const { t } = useText();
  const { settings, update } = useSettings();
  const load = useCallback(
    () => api.summary({ days: 90, day: null, tool: null, project: null }),
    [],
  );
  const { data } = useLive(load, 'usage-changed');
  const unpriced = (data?.models ?? [])
    .filter((group) => group.unpricedTokens > 0)
    .map(({ name }) => name);
  const models = [...new Set([...Object.keys(settings.prices), ...unpriced])];

  const save = (model: string, price: Price) =>
    update({ prices: { ...settings.prices, [model]: price } });
  const remove = (model: string) => {
    const prices = { ...settings.prices };
    delete prices[model];
    update({ prices });
  };

  return (
    <Section title={t('settings.prices')} hint={t('settings.pricesHint')}>
      {data && models.length === 0 && <p>{t('settings.pricesNone')}</p>}
      {models.map((model) => (
        <PriceForm
          key={model}
          model={model}
          price={settings.prices[model]}
          onSave={(price) => save(model, price)}
          onRemove={() => remove(model)}
        />
      ))}
    </Section>
  );
}

type FormProps = {
  model: string;
  price?: Price;
  onSave: (price: Price) => void;
  onRemove: () => void;
};

function PriceForm({ model, price, onSave, onRemove }: FormProps) {
  const { t } = useText();
  const current = price && { ...price, cacheWrite: price.cacheWrite5m };

  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const [input, output, cacheRead, cacheWrite] = FIELDS.map((field) => Number(form.get(field)));
    onSave({
      input: input!,
      output: output!,
      cacheRead: cacheRead!,
      cacheWrite5m: cacheWrite!,
      cacheWrite1h: cacheWrite!,
    });
  };

  return (
    <form onSubmit={submit} aria-label={t('settings.priceFor', { model })}>
      <p className="mb-1.5 font-medium break-all">{model}</p>
      <div className="flex flex-wrap items-end gap-2">
        {FIELDS.map((field) => (
          <label key={field} className="text-xs text-muted">
            {t(`price.${field}`)}
            <input
              name={field}
              type="number"
              min={0}
              step="any"
              required
              defaultValue={current?.[field]}
              className="mt-1 block h-8 w-20 rounded-md border border-edge bg-transparent px-2 text-sm text-ink tabular-nums"
            />
          </label>
        ))}
        <Button type="submit">{t('price.save')}</Button>
        {price && (
          <Button variant="quiet" onClick={onRemove}>
            {t('price.remove')}
          </Button>
        )}
      </div>
    </form>
  );
}
