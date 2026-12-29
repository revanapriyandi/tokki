import clsx from 'clsx';
import { LoaderCircle } from 'lucide-react';
import type { ComponentProps } from 'react';

type Props = ComponentProps<'button'> & {
  variant?: 'outline' | 'solid' | 'quiet' | 'icon';
  /** Pekerjaannya sedang berjalan: tombol dikunci dan menampilkan lingkaran berputar. */
  busy?: boolean;
};

export function Button({
  variant = 'outline',
  className,
  busy,
  disabled,
  children,
  ...props
}: Props) {
  return (
    <button
      type="button"
      className={clsx(
        'inline-flex h-8 shrink-0 items-center justify-center gap-2 rounded-md font-medium whitespace-nowrap transition-colors',
        'active:scale-[0.98] disabled:opacity-50',
        variant === 'solid' ? 'bg-ink px-3 text-bg hover:opacity-85' : 'enabled:hover:bg-sunken',
        variant === 'outline' && 'border border-edge px-3',
        variant === 'quiet' && 'px-2 text-muted hover:text-ink',
        variant === 'icon' && 'w-8 text-muted hover:text-ink',
        className,
      )}
      disabled={disabled || busy}
      aria-busy={busy || undefined}
      {...props}
    >
      {busy && <LoaderCircle aria-hidden className="size-4 motion-safe:animate-spin" />}
      {children}
    </button>
  );
}
