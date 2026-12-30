import { AlertDialog } from 'radix-ui';
import { Trash2, Unplug } from 'lucide-react';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Account } from '@/lib/types';

type Props = { account: Account; name: string; remove?: boolean };

/** Memutuskan atau menghapus akun meminta konfirmasi karena login atau kuncinya bisa ikut terhapus. */
export function DisconnectDialog({ account, name, remove = false }: Props) {
  const { t } = useText();
  const Icon = remove ? Trash2 : Unplug;
  const action = t(remove ? 'connections.remove' : 'connections.disconnect');
  const effect = {
    detected: t(remove ? 'connections.removeDetected' : 'connections.disconnectDetected', {
      source: account.source,
    }),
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
          aria-label={t(remove ? 'connections.removeFor' : 'connections.disconnectFor', {
            account: name,
          })}
          title={action}
        >
          <Icon aria-hidden className="size-4" />
        </Button>
      </AlertDialog.Trigger>
      <AlertDialog.Portal>
        <AlertDialog.Overlay className="fixed inset-0 z-40 bg-black/50" />
        <AlertDialog.Content className="fixed top-1/2 left-1/2 z-50 grid w-[min(440px,92vw)] -translate-x-1/2 -translate-y-1/2 gap-3 rounded-xl border bg-raised p-6 shadow-2xl outline-none">
          <AlertDialog.Title className="text-base font-semibold break-words">
            {t(remove ? 'connections.removeTitle' : 'connections.disconnectTitle', {
              account: name,
            })}
          </AlertDialog.Title>
          <AlertDialog.Description className="text-pretty text-muted">
            {effect}
          </AlertDialog.Description>
          <div className="mt-2 flex justify-end gap-2">
            <AlertDialog.Cancel asChild>
              <Button>{t('connections.cancel')}</Button>
            </AlertDialog.Cancel>
            <AlertDialog.Action asChild>
              <Button
                variant="solid"
                onClick={() => void (remove ? api.removeAccount : api.disconnect)(account.id)}
              >
                {action}
              </Button>
            </AlertDialog.Action>
          </div>
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  );
}
