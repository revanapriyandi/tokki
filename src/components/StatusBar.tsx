import { useText } from '@/i18n';
import { ScanStatus } from './ScanStatus';
import { UpdateButton } from './UpdateButton';

/** Bilah tipis di tepi bawah jendela: keadaan log dan versi baru. */
export function StatusBar() {
  const { t } = useText();
  return (
    <footer
      aria-label={t('app.status')}
      className="flex h-9 shrink-0 items-center justify-between gap-4 border-t px-8"
    >
      <ScanStatus />
      <UpdateButton />
    </footer>
  );
}
