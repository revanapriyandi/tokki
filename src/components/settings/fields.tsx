import { useId, type ReactNode } from 'react';
import { Picker } from '@/components/ui/Picker';
import { Toggle } from '@/components/ui/Toggle';

export function Section({
  title,
  hint,
  children,
}: {
  title: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <section className="border-b py-5 first:pt-0 last:border-0 last:pb-0">
      <h3 className="mb-3 text-[15px] font-semibold">{title}</h3>
      {hint && <p className="-mt-2 mb-3 text-pretty text-muted">{hint}</p>}
      <div data-rows className="grid gap-4">
        {children}
      </div>
    </section>
  );
}

type RowProps = { label: string; hint?: string };

export function ToggleField({
  label,
  hint,
  checked,
  onChange,
}: RowProps & { checked: boolean; onChange: (checked: boolean) => void }) {
  const id = useId();
  return (
    <div className="flex items-start justify-between gap-6">
      <div>
        <label htmlFor={id} className="font-medium">
          {label}
        </label>
        {hint && (
          <p id={`${id}-hint`} className="text-xs text-pretty text-muted">
            {hint}
          </p>
        )}
      </div>
      <Toggle id={id} checked={checked} onChange={onChange} describedBy={hint && `${id}-hint`} />
    </div>
  );
}

export function PickerField<T extends string | number>({
  label,
  value,
  options,
  onChange,
}: RowProps & { value: T; options: { value: T; label: string }[]; onChange: (value: T) => void }) {
  return (
    <div className="flex items-center justify-between gap-6">
      <span className="font-medium">{label}</span>
      <Picker
        label={label}
        value={String(value)}
        options={options.map((option) => ({ ...option, value: String(option.value) }))}
        onChange={(next) =>
          onChange(options.find((option) => String(option.value) === next)!.value)
        }
      />
    </div>
  );
}

export function NumberField({
  label,
  hint,
  value,
  onChange,
}: RowProps & { value: number | null; onChange: (value: number | null) => void }) {
  const id = useId();
  return (
    <div className="flex items-start justify-between gap-6">
      <div>
        <label htmlFor={id} className="font-medium">
          {label}
        </label>
        {hint && (
          <p id={`${id}-hint`} className="text-xs text-pretty text-muted">
            {hint}
          </p>
        )}
      </div>
      <input
        id={id}
        aria-describedby={hint && `${id}-hint`}
        type="number"
        min={0}
        step="any"
        defaultValue={value ?? ''}
        onBlur={(event) => {
          const next = event.target.valueAsNumber;
          onChange(Number.isFinite(next) && next > 0 ? next : null);
        }}
        className="h-8 w-28 shrink-0 rounded-md border border-edge bg-transparent px-3 text-right tabular-nums"
      />
    </div>
  );
}
