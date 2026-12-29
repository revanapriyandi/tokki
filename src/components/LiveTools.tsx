import { useLiveTools } from '@/hooks/useLiveTools';
import { useText } from '@/i18n';
import { folderName } from '@/lib/format';
import { toolName } from '@/lib/tools';

/** Titik berdenyut untuk alat yang sedang bekerja. */
export function LiveDot() {
  return (
    <span aria-hidden className="relative inline-flex size-2 shrink-0">
      <span className="absolute inset-0 rounded-full bg-good-fill opacity-60 motion-safe:animate-ping" />
      <span className="relative size-2 rounded-full bg-good-fill" />
    </span>
  );
}

/** Semua alat yang sedang dipakai saat ini. Klik untuk melihat pemakaiannya. */
export function LiveTools({ onOpen }: { onOpen: (tool: string) => void }) {
  const { t } = useText();
  const live = useLiveTools();
  if (live.length === 0) return <p className="text-xs text-muted">{t('live.none')}</p>;
  return (
    <ul aria-label={t('live.title')} className="flex min-w-0 items-center gap-1 text-xs">
      {live.map((one) => (
        <li key={one.tool}>
          <button
            type="button"
            title={[one.model, folderName(one.project)].filter(Boolean).join(', ')}
            aria-label={t('live.open', { tool: toolName(one.tool) })}
            onClick={() => onOpen(one.tool)}
            className="flex h-7 items-center gap-2 rounded-md px-2 transition hover:bg-sunken active:scale-[0.98] starting:opacity-0"
          >
            <LiveDot />
            <span className="font-medium whitespace-nowrap">{toolName(one.tool)}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}
