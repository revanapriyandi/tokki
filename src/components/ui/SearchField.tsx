import { Search } from 'lucide-react';

type Props = { label: string; value: string; onChange: (value: string) => void };

export function SearchField({ label, value, onChange }: Props) {
  return (
    <span className="relative inline-flex items-center">
      <Search aria-hidden className="pointer-events-none absolute left-2.5 size-3.5 text-muted" />
      <input
        type="search"
        aria-label={label}
        placeholder={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="h-8 w-52 rounded-md border border-edge bg-transparent pr-2 pl-8 placeholder:text-muted"
      />
    </span>
  );
}

/** Mencocokkan setiap kata, tanpa peduli huruf besar dan urutannya. */
export const matches = (query: string, ...texts: (string | null | undefined)[]) => {
  const text = texts.filter(Boolean).join(' ').toLowerCase();
  return query
    .toLowerCase()
    .split(/\s+/)
    .every((word) => text.includes(word));
};
