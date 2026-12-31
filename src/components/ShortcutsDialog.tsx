import { Modal } from '@/components/ui/Modal';
import { useText } from '@/i18n';

export function ShortcutsDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useText();
  const rows = [
    [['1', '2', '3', '4', '5', '6'], t('shortcuts.views')],
    [['[', ']'], t('shortcuts.range')],
    [['Ctrl', 'K'], t('palette.title')],
    [['/'], t('shortcuts.search')],
    [['R'], t('shortcuts.refresh')],
    [['C'], t('limits.checkAll')],
    [['N'], t('connections.add')],
    [['E'], t('breakdown.export')],
    [['M'], t('mascot.toggle')],
    [['T'], t('taskbar.toggle')],
    [[','], t('shortcuts.settings')],
    [['Tab'], t('shortcuts.focus')],
    [['Esc'], t('shortcuts.back')],
    [['?'], t('shortcuts.help')],
  ] as const;
  return (
    <Modal open={open} onClose={onClose} title={t('shortcuts.title')}>
      <dl className="grid gap-3">
        {rows.map(([keys, label]) => (
          <div key={label} className="flex items-center justify-between gap-6">
            <dt>{label}</dt>
            <dd className="flex gap-1">
              {keys.map((key) => (
                <kbd
                  key={key}
                  className="grid h-6 min-w-6 place-items-center rounded border border-edge px-1.5 font-sans text-xs"
                >
                  {key}
                </kbd>
              ))}
            </dd>
          </div>
        ))}
      </dl>
    </Modal>
  );
}
