import { ArrowRightLeft } from 'lucide-react';
import { AlertDialog } from 'radix-ui';
import { useState } from 'react';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { toolName } from '@/lib/tools';
import type { Account } from '@/lib/types';
import { useConnect } from './useConnect';

/** Memilih akun yang dipakai Codex atau Claude Code. Selalu atas konfirmasi pengguna. */
export function SwitchDialog({ account, name }: { account: Account; name: string }) {
  const { t } = useText();
  const [open, setOpen] = useState(false);
  const change = useConnect();
  const tool = toolName(account.tool);
  const confirm = async () => {
    if (await change.run(account.tool, () => api.switchAccount(account.id))) setOpen(false);
  };
  return (
    <AlertDialog.Root open={open} onOpenChange={(next) => !change.busy && setOpen(next)}>
      <AlertDialog.Trigger asChild>
        <Button
          variant="icon"
          aria-label={t('switch.for', { account: name, tool })}
          title={t('switch.use', { tool })}
        >
          <ArrowRightLeft aria-hidden className="size-4" />
        </Button>
      </AlertDialog.Trigger>
      <AlertDialog.Portal>
        <AlertDialog.Overlay className="fixed inset-0 z-40 bg-black/50 transition-opacity duration-200 starting:opacity-0" />
        <AlertDialog.Content className="fixed top-1/2 left-1/2 z-50 grid w-[min(460px,92vw)] -translate-x-1/2 -translate-y-1/2 gap-3 rounded-xl border bg-raised p-6 shadow-2xl transition duration-200 outline-none starting:scale-[0.98] starting:opacity-0">
          <AlertDialog.Title className="text-base font-semibold break-words">
            {t('switch.title', { account: name, tool })}
          </AlertDialog.Title>
          <AlertDialog.Description className="text-pretty text-muted">
            {t('switch.effect', { tool })}
          </AlertDialog.Description>
          <p className="rounded-lg bg-sunken px-4 py-2.5 text-pretty">
            {t('switch.closeFirst', { tool })}
          </p>
          {change.failed && <p role="alert">{change.message}</p>}
          <div className="mt-2 flex justify-end gap-2">
            <AlertDialog.Cancel asChild>
              <Button disabled={change.busy}>{t('connections.cancel')}</Button>
            </AlertDialog.Cancel>
            <Button variant="solid" busy={change.busy} onClick={() => void confirm()}>
              {t('switch.confirm')}
            </Button>
          </div>
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  );
}
