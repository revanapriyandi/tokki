import clsx from 'clsx';
import type { ReactNode } from 'react';
import { api } from '@/lib/api';
import type { Destination } from '@/lib/types';

type Props = {
  /** Dibacakan sebagai tujuan kliknya. */
  label: string;
  view: Destination['view'];
  tool?: string;
  day?: string;
  className?: string;
  children: ReactNode;
};

/** Baris di pratinjau atau gelembung maskot yang membuka jendela utama di tempat yang sama. */
export function Tap({ label, view, tool, day, className, children }: Props) {
  return (
    <button
      type="button"
      title={label}
      onClick={() => void api.openView({ view, tool: tool ?? null, day: day ?? null })}
      className={clsx(
        '-mx-2 block w-[calc(100%+1rem)] rounded-lg px-2 py-1 text-left transition hover:bg-sunken active:scale-[0.99]',
        className,
      )}
    >
      {children}
    </button>
  );
}
