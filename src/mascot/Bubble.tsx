import { X } from 'lucide-react';
import { Button } from '@/components/ui/Button';
import { MiniMeter } from '@/components/limits/MiniMeter';
import { Tap } from '@/components/Tap';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { highest } from '@/lib/limits';
import { toolName } from '@/lib/tools';
import type { Account, Summary } from '@/lib/types';

/** Hanya alat berlangganan ini yang limitnya bisa dibaca dari akunnya. */
const HAS_LIMITS = ['claude', 'codex', 'copilot'];
const ROWS = 4;

type Props = {
  accounts: Account[];
  /** Alat yang bekerja tetapi akunnya belum disambungkan. */
  unknown: string[];
  today: Summary | null;
  now: number;
  onClose: () => void;
};

export function Bubble({ accounts, unknown, today, now, onClose }: Props) {
  const { t, f } = useText();
  return (
    <section
      aria-label={t('mascot.title')}
      className="relative mx-1.5 mb-2 grid gap-3 rounded-2xl border bg-raised p-4 shadow-lg transition duration-200 starting:translate-y-2 starting:opacity-0"
    >
      <header className="flex items-start justify-between">
        <p>
          <strong className="text-xl font-semibold">{f.compact(today?.totals.tokens ?? 0)}</strong>{' '}
          <span className="text-muted">{t('mascot.today')}</span>
          <span className="block text-xs text-muted">{f.money(today?.totals.cost ?? 0)}</span>
        </p>
        <Button
          variant="icon"
          className="-mt-1 -mr-1"
          aria-label={t('app.close')}
          onClick={onClose}
        >
          <X aria-hidden className="size-4" />
        </Button>
      </header>
      {accounts.length + unknown.length === 0 && (
        <p className="text-muted">{t('mascot.noAccounts')}</p>
      )}
      {accounts.slice(0, ROWS).map((account) => {
        const limit = highest(account, now);
        if (!limit) return null;
        return (
          <Tap key={account.id} label={t('view.limits')} view="limits">
            <MiniMeter tool={account.tool} limit={limit} />
          </Tap>
        );
      })}
      {unknown.slice(0, ROWS).map((tool) => (
        <Tap key={tool} label={t('view.connections')} view="connections">
          <p className="text-xs font-medium">{toolName(tool)}</p>
          <p className="text-xs text-muted">
            {t(HAS_LIMITS.includes(tool) ? 'mascot.unlinked' : 'mascot.unlimited')}
          </p>
        </Tap>
      ))}
      <footer className="flex gap-2">
        <Button className="flex-1" onClick={() => void api.showMain()}>
          {t('mascot.open')}
        </Button>
        <Button variant="quiet" onClick={() => void api.mascotDismiss()}>
          {t('mascot.hide')}
        </Button>
      </footer>
    </section>
  );
}
