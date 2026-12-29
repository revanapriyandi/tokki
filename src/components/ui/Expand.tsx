import clsx from 'clsx';
import { ChevronDown } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { useText } from '@/i18n';
import { Button } from './Button';

type Props = { open: boolean; label: string; onToggle: () => void };

/** Tombol panah yang membuka rincian satu baris. */
export function Expand({ open, label, onToggle }: Props) {
  const { t } = useText();
  return (
    <Button
      variant="icon"
      aria-expanded={open}
      aria-label={t('details.for', { name: label })}
      title={t(open ? 'details.hide' : 'details.show')}
      onClick={onToggle}
    >
      <ChevronDown
        aria-hidden
        className={clsx('size-4 transition-transform', open && 'rotate-180')}
      />
    </Button>
  );
}

/** Daftar panjang dipotong dulu. Mengembalikan bagian yang terlihat dan tombol untuk melihat semuanya. */
export function useShortList<T>(items: T[], visible: number): [T[], ReactNode] {
  const { t } = useText();
  const [all, setAll] = useState(false);
  const button = items.length > visible && (
    <Button variant="quiet" className="mt-2" aria-expanded={all} onClick={() => setAll(!all)}>
      {all ? t('breakdown.less') : t('breakdown.all', { count: items.length })}
    </Button>
  );
  return [all ? items : items.slice(0, visible), button];
}

/** Pasangan nama dan nilai yang memenuhi lebar yang ada. */
export function Facts({ items }: { items: [string, ReactNode][] }) {
  return (
    <dl className="grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-x-6 gap-y-3">
      {items.map(([label, value]) => (
        <div key={label} className="min-w-0">
          <dt className="text-xs text-muted">{label}</dt>
          <dd className="break-words">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
