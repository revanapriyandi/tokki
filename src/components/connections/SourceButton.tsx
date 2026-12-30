import { Plus, Unplug } from 'lucide-react';
import { Button } from '@/components/ui/Button';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';

/** Memutuskan yang tersambung, atau menambahkan yang sudah diputuskan. Bisa dibalik, jadi tanpa konfirmasi. */
export function SourceButton({ source, name }: { source: string; name: string }) {
  const { t } = useText();
  const { settings, update } = useSettings();
  const others = settings.disabledSources.filter((one) => one !== source);
  const isOff = others.length < settings.disabledSources.length;
  const Icon = isOff ? Plus : Unplug;
  return (
    <Button
      variant="icon"
      className="shrink-0"
      aria-label={t(isOff ? 'connections.addTool' : 'connections.disconnectFor', { account: name })}
      title={t(isOff ? 'connections.addAgain' : 'connections.disconnect')}
      onClick={() => update({ disabledSources: isOff ? others : [...others, source] })}
    >
      <Icon aria-hidden className="size-4" />
    </Button>
  );
}
