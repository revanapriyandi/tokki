import clsx from 'clsx';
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
  /** Kolom kiri berisi kategori. Dengan ini dialognya lebar dan tingginya tetap. */
  aside?: ReactNode;
  /** Lebih lebar, untuk isi yang memuat grafik. `map` paling lebar. */
  wide?: boolean | 'map';
};

export function Modal({ open, onClose, title, note, aside, wide, children }: Props) {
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
          className={clsx(
            'fixed top-1/2 left-1/2 z-50 flex -translate-x-1/2 -translate-y-1/2 flex-col rounded-xl border bg-raised shadow-2xl transition duration-300 ease-(--spring) outline-none starting:scale-[0.96] starting:opacity-0',
            aside && 'h-[min(860px,92vh)] w-[min(1180px,96vw)]',
            !aside && 'max-h-[88vh]',
            !aside && wide === 'map' && 'w-[min(1040px,96vw)]',
            !aside && wide === true && 'w-[min(820px,94vw)]',
            !aside && !wide && 'w-[min(620px,94vw)]',
          )}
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
          <div className="flex min-h-0 flex-1">
            {aside && <div className="w-56 shrink-0 overflow-y-auto border-r p-3">{aside}</div>}
            <div className="min-w-0 flex-1 overflow-y-auto px-6 py-5">{children}</div>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
