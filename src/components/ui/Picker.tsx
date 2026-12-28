import clsx from 'clsx';
import { Check, ChevronDown } from 'lucide-react';
import { Select } from 'radix-ui';

type Props = {
  label: string;
  value: string;
  options: { value: string; label: string; hint?: string }[];
  onChange: (value: string) => void;
  variant?: 'quiet' | 'field';
};

export function Picker({ label, value, options, onChange, variant = 'field' }: Props) {
  return (
    <Select.Root value={value} onValueChange={onChange}>
      <Select.Trigger
        aria-label={label}
        className={clsx(
          'inline-flex h-8 max-w-56 min-w-0 items-center gap-1.5 rounded-md transition-colors hover:bg-sunken',
          variant === 'field' ? 'justify-between border border-edge px-3' : 'px-2 font-medium',
        )}
      >
        <span className="truncate">
          <Select.Value />
        </span>
        <ChevronDown aria-hidden className="size-3.5 shrink-0 text-muted" />
      </Select.Trigger>
      <Select.Portal>
        <Select.Content
          position="popper"
          sideOffset={6}
          className="z-50 max-h-80 min-w-(--radix-select-trigger-width) overflow-hidden rounded-lg border bg-raised p-1 shadow-xl"
        >
          <Select.Viewport>
            {options.map((option) => (
              <Select.Item
                key={option.value}
                value={option.value}
                className="flex items-center gap-2 rounded-md py-1.5 pr-3 pl-7 outline-none select-none data-highlighted:bg-sunken"
              >
                <Select.ItemIndicator className="absolute left-2">
                  <Check aria-hidden className="size-3.5" />
                </Select.ItemIndicator>
                <Select.ItemText>{option.label}</Select.ItemText>
                {option.hint && (
                  <span className="max-w-72 truncate text-xs text-muted">{option.hint}</span>
                )}
              </Select.Item>
            ))}
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  );
}
