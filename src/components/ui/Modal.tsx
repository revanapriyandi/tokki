import { X } from 'lucide-react';
import { Dialog } from 'radix-ui';
import type { ReactNode } from 'react';
import { useText } from '@/i18n';
import { Button } from './Button';

type Props = {
  open: boolean;
  onClose: () => void;
  title: string;
  note?: ReactNode;
  children: ReactNode;
};

export function Modal({ open, onClose, title, note, children }: Props) {
  const { t } = useText();
  const close = () => {
    // Escape tidak memicu blur, padahal isian baru disimpan saat fokusnya lepas.
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    onClose();
  };
  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && close()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-black/50 transition-opacity duration-200 starting:opacity-0" />
        <Dialog.Content
          aria-describedby={undefined}
          className="fixed top-1/2 left-1/2 z-50 flex max-h-[88vh] w-[min(620px,94vw)] -translate-x-1/2 -translate-y-1/2 flex-col rounded-xl border bg-raised shadow-2xl transition duration-200 outline-none starting:scale-[0.98] starting:opacity-0"
        >
          <header className="flex items-center gap-3 border-b py-3 pr-3 pl-6">
            <Dialog.Title className="text-base font-semibold">{title}</Dialog.Title>
            <div className="ml-auto text-xs text-muted" role="status">
              {note}
            </div>
            <Dialog.Close asChild>
              <Button variant="icon" aria-label={t('app.close')}>
                <X aria-hidden className="size-4" />
              </Button>
            </Dialog.Close>
          </header>
          <div className="overflow-y-auto px-6 py-5">{children}</div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
