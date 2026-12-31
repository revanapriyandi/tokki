import clsx from 'clsx';
import type { ComponentProps } from 'react';

export function Card({ className, ...props }: ComponentProps<'section'>) {
  return <section className={clsx('rounded-xl border bg-raised', className)} {...props} />;
}

/** Judul kartu dengan satu baris keterangan di bawahnya. */
export function CardTitle({ title, hint }: { title: string; hint?: string }) {
  return (
    <div>
      <h2 className="text-[15px] leading-5.5 font-semibold">{title}</h2>
      {hint && <p className="mt-0.5 text-xs text-muted">{hint}</p>}
    </div>
  );
}
