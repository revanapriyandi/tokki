import { X } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Button } from '@/components/ui/Button';
import { MiniMeter } from '@/components/limits/MiniMeter';
import { Tap } from '@/components/Tap';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import { highest } from '@/lib/limits';
import { toolName } from '@/lib/tools';
import type { Account, Settings, Summary } from '@/lib/types';

/** Hanya alat berlangganan ini yang limitnya bisa dibaca dari akunnya. */
const HAS_LIMITS = ['claude', 'codex', 'copilot'];
const ROWS = 4;

type Props = {
  kind: Settings['mascotKind'];
  state: 'calm' | 'working' | 'warn' | 'critical' | 'sleep';
  accounts: Account[];
  /** Alat yang bekerja tetapi akunnya belum disambungkan. */
  unknown: string[];
  today: Summary | null;
  now: number;
  /** AI-nya dinyalakan pengguna. */
  chats: boolean;
  onClose: () => void;
};

/** Mengobrol dengan maskot. Jawabannya tampil di atas isiannya. */
function Chat({ kind }: { kind: Props['kind'] }) {
  const { t } = useText();
  const [text, setText] = useState('');
  const [answer, setAnswer] = useState<string | null>(null);
  const [waiting, setWaiting] = useState(false);
  const name = kind === 'image' ? t('orders.mascot') : t(`mascotName.${kind}`);
  const label = t('orders.talk', { name });

  const send = async (event: FormEvent) => {
    event.preventDefault();
    if (!text.trim() || waiting) return;
    setWaiting(true);
    const reply = await api.mascotAsk(text).catch((error: unknown) => t(`orders.${error}` as Key));
    setAnswer(reply);
    setText('');
    setWaiting(false);
  };

  return (
    <form onSubmit={(event) => void send(event)} className="grid gap-2">
      <p role="status" className="text-pretty empty:hidden">
        {waiting ? '…' : answer}
      </p>
      <input
        value={text}
        onChange={(event) => setText(event.target.value)}
        aria-label={label}
        placeholder={label}
        maxLength={500}
        className="h-8 rounded-md border bg-transparent px-2.5"
      />
    </form>
  );
}

export function Bubble({ kind, state, chats, accounts, unknown, today, now, onClose }: Props) {
  const { t, f } = useText();
  return (
    <section
      aria-label={t('mascot.title')}
      className="relative mx-1.5 mb-2 grid gap-3 rounded-2xl border bg-raised p-4 shadow-lg transition duration-200 starting:translate-y-2 starting:opacity-0"
    >
      <header className="flex items-start justify-between">
        <p>
          {kind !== 'image' && (
            <span className="mb-2 block text-xs">
              <strong className="block font-medium">{t(`mascotName.${kind}`)}</strong>
              <span className="text-muted">{t(`mascotSays.${kind}.${state}`)}</span>
            </span>
          )}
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
      {chats && <Chat kind={kind} />}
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
