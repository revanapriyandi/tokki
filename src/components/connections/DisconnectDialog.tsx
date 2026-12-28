import { AlertDialog } from 'radix-ui';
import { Unplug } from 'lucide-react';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Account } from '@/lib/types';

/** Memutuskan akun meminta konfirmasi karena login atau kuncinya bisa ikut terhapus. */
export function DisconnectDialog({ account, name }: { account: Account; name: string }) {
  const { t } = useText();
  const effect = {
    detected: t('connections.disconnectDetected', { source: account.source }),
    file: t('connections.disconnectFile'),
    login: t('connections.disconnectOwn'),
    key: t('connections.disconnectOwn'),
    github: t('connections.disconnectOwn'),
  }[account.origin];
  return (
    <AlertDialog.Root>
      <AlertDialog.Trigger asChild>
        <Button
          variant="icon"
          aria-label={t('connections.disconnectFor', { account: name })}
          title={t('connections.disconnect')}
        >
          <Unplug aria-hidden className="size-4" />
        </Button>
      </AlertDialog.Trigger>
      <AlertDialog.Portal>
        <AlertDialog.Overlay className="fixed inset-0 z-40 bg-black/50" />
        <AlertDialog.Content className="fixed top-1/2 left-1/2 z-50 grid w-[min(440px,92vw)] -translate-x-1/2 -translate-y-1/2 gap-3 rounded-xl border bg-raised p-6 shadow-2xl outline-none">
          <AlertDialog.Title className="text-base font-semibold break-words">
            {t('connections.disconnectTitle', { account: name })}
          </AlertDialog.Title>
          <AlertDialog.Description className="text-pretty text-muted">
            {effect}
          </AlertDialog.Description>
          <div className="mt-2 flex justify-end gap-2">
            <AlertDialog.Cancel asChild>
              <Button>{t('connections.cancel')}</Button>
            </AlertDialog.Cancel>
            <AlertDialog.Action asChild>
              <Button variant="solid" onClick={() => void api.disconnect(account.id)}>
                {t('connections.disconnect')}
              </Button>
            </AlertDialog.Action>
          </div>
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  );
}
