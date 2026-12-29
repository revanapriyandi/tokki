import { useNow } from '@/hooks/useNow';
import { useProgress } from '@/hooks/useProgress';
import { useText } from '@/i18n';

/** Pembacaan pertama bisa beberapa gigabita, jadi kemajuannya selalu terlihat. */
export function ScanStatus() {
  const { t, f } = useText();
  const progress = useProgress();
  const now = useNow();
  if (!progress) return null;

  if (!progress.scanning) {
    return (
      <p className="text-xs text-muted">
        {progress.finishedAt && t('scan.updated', { time: f.relative(progress.finishedAt, now) })}
      </p>
    );
  }
  const text = t('scan.reading', {
    done: f.bytes(progress.doneBytes),
    total: f.bytes(progress.totalBytes),
  });
  return (
    <div className="flex items-center gap-2 text-xs text-muted">
      <progress
        aria-label={text}
        value={progress.doneBytes}
        max={Math.max(1, progress.totalBytes)}
        className="h-1.5 w-40 accent-(--ink)"
      />
      <span aria-hidden>{text}</span>
    </div>
  );
}
