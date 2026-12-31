import { Button } from '@/components/ui/Button';
import { EmptyState } from '@/components/ui/EmptyState';
import { useText } from '@/i18n';
import { Card, CardTitle } from './Card';
import { useWaiting, type WaitingProps } from './useWaiting';

/** Sisanya muncul setelah yang di atas selesai. */
const VISIBLE = 4;

/** Hal yang bisa diselesaikan pengguna sekarang, paling mendesak dulu. */
export function Waiting(props: WaitingProps) {
  const { t } = useText();
  const items = useWaiting(props);
  if (items.length === 0) {
    return (
      <Card className="px-5 pt-4">
        <CardTitle title={t('overview.waiting')} />
        <EmptyState small cat="calm" title={t('overview.clear')} hint={t('overview.clearHint')} />
      </Card>
    );
  }
  return (
    <Card className="px-5 pt-4">
      <CardTitle
        title={t('overview.waiting')}
        hint={t('overview.waitingCount', { count: items.length })}
      />
      <ul className="mt-2 divide-y">
        {items.slice(0, VISIBLE).map((item) => (
          <li key={item.id} className="h-17 pt-1.5">
            <p className="truncate font-medium">{item.title}</p>
            <div className="mt-0.5 flex items-center gap-2">
              <p className="min-w-0 flex-1 truncate text-xs text-muted">{item.note}</p>
              {item.actions.map((action, index) => (
                <Button
                  key={action.label}
                  variant={index > 0 ? 'solid' : 'outline'}
                  aria-label={`${action.label}: ${item.title}`}
                  onClick={action.run}
                >
                  {action.label}
                </Button>
              ))}
            </div>
          </li>
        ))}
      </ul>
    </Card>
  );
}
