import { Download } from 'lucide-react';
import { Button } from '@/components/ui/Button';
import { useLive } from '@/hooks/useLive';
import { useText } from '@/i18n';
import { api } from '@/lib/api';

/** Hanya muncul bila ada versi baru. */
export function UpdateButton() {
  const { t } = useText();
  const { data: version } = useLive(api.availableUpdate, 'update-found');
  if (!version) return null;
  return (
    <Button variant="quiet" className="text-xs" onClick={() => void api.openRelease()}>
      <Download aria-hidden className="size-4" />
      {t('update.available', { version })}
    </Button>
  );
}
