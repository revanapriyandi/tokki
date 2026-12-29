import { useText } from '@/i18n';
import { LiveTools } from './LiveTools';
import { ScanStatus } from './ScanStatus';
import { UpdateButton } from './UpdateButton';

/** Bilah tipis di tepi bawah jendela: alat yang sedang dipakai, keadaan log, dan versi baru. */
export function StatusBar({ onTool }: { onTool: (tool: string) => void }) {
  const { t } = useText();
  return (
    <footer
      aria-label={t('app.status')}
      className="flex h-9 shrink-0 items-center justify-between gap-4 border-t px-6"
    >
      <LiveTools onOpen={onTool} />
      <div className="flex shrink-0 items-center gap-4">
        <UpdateButton />
        <ScanStatus />
      </div>
    </footer>
  );
}
