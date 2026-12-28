import { Command } from 'cmdk';
import { useText } from '@/i18n';
import { folderName } from '@/lib/format';

export type PaletteAction = {
  id: string;
  label: string;
  hint?: string;
  keys?: string;
  run: () => void;
};
export type PaletteGroup = { title: string; actions: PaletteAction[] };

type Props = { open: boolean; onOpenChange: (open: boolean) => void; groups: PaletteGroup[] };

const HEADING =
  '**:[[cmdk-group-heading]]:px-3 **:[[cmdk-group-heading]]:py-1.5 **:[[cmdk-group-heading]]:text-xs **:[[cmdk-group-heading]]:text-muted';

export function CommandPalette({ open, onOpenChange, groups }: Props) {
  const { t } = useText();
  return (
    <Command.Dialog
      open={open}
      onOpenChange={onOpenChange}
      label={t('palette.title')}
      overlayClassName="fixed inset-0 z-40 bg-black/50"
      contentClassName="fixed top-[12vh] left-1/2 z-50 w-[min(560px,94vw)] -translate-x-1/2 overflow-hidden rounded-xl border bg-raised shadow-2xl transition duration-150 outline-none starting:scale-[0.98] starting:opacity-0"
    >
      <Command.Input
        placeholder={t('palette.placeholder')}
        className="h-12 w-full border-b bg-transparent px-4 text-base outline-none placeholder:text-muted"
      />
      <Command.List className="max-h-[52vh] overflow-y-auto p-1.5">
        <Command.Empty className="px-3 py-6 text-muted">{t('palette.empty')}</Command.Empty>
        {groups.map((group) => (
          <Command.Group key={group.title} heading={group.title} className={HEADING}>
            {group.actions.map((action) => (
              <Command.Item
                key={action.id}
                value={`${action.label} ${action.hint ?? ''}`}
                onSelect={() => {
                  onOpenChange(false);
                  action.run();
                }}
                className="flex h-9 cursor-pointer items-center gap-3 rounded-md px-3 data-[selected=true]:bg-selected"
              >
                <span className="shrink-0">{action.label}</span>
                <span className="min-w-0 flex-1 truncate text-xs text-muted">{action.hint}</span>
                {action.keys && <kbd className="font-sans text-xs text-muted">{action.keys}</kbd>}
              </Command.Item>
            ))}
          </Command.Group>
        ))}
      </Command.List>
    </Command.Dialog>
  );
}

export const projectAction = (path: string, run: () => void): PaletteAction => ({
  id: `project:${path}`,
  label: folderName(path),
  hint: path,
  run,
});
