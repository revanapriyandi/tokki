import clsx from 'clsx';
import { motion } from 'motion/react';
import { RadioGroup } from 'radix-ui';
import { useId } from 'react';

type Props<T extends string> = {
  label: string;
  value: T | null;
  options: { value: T; label: string; badge?: string }[];
  onChange: (value: T) => void;
  className?: string;
};

export function Segmented<T extends string>({
  label,
  value,
  options,
  onChange,
  className,
}: Props<T>) {
  const id = useId();
  return (
    <RadioGroup.Root
      aria-label={label}
      value={value ?? ''}
      onValueChange={(next) => onChange(next as T)}
      orientation="horizontal"
      className={clsx('inline-flex max-w-full rounded-lg bg-sunken p-0.5', className)}
    >
      {options.map((option) => (
        <RadioGroup.Item
          key={option.value}
          value={option.value}
          className="relative h-7 rounded-md px-3 whitespace-nowrap text-muted transition-colors hover:text-ink data-[state=checked]:text-ink"
        >
          {option.value === value && (
            <motion.span
              layoutId={id}
              transition={{ type: 'spring', duration: 0.3, bounce: 0.1 }}
              className="absolute inset-0 rounded-md bg-selected ring-1 ring-edge/40"
            />
          )}
          <span className="relative">
            {option.label}
            {option.badge && (
              <span className="ml-1.5 inline-grid h-5 min-w-5 place-items-center rounded-full bg-ink px-1 text-xs font-medium text-bg">
                {option.badge}
              </span>
            )}
          </span>
        </RadioGroup.Item>
      ))}
    </RadioGroup.Root>
  );
}
