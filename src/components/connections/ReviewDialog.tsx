import { Checkbox } from 'radix-ui';
import { Check } from 'lucide-react';
import { useId, useState } from 'react';
import { AccountName, useEmail } from '@/components/AccountName';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { Account } from '@/lib/types';

type Props = { open: boolean; accounts: Account[]; onClose: () => void };

/** Persetujuan pertama. Tidak ada akun yang dicek sebelum dipilih di sini. */
export function ReviewDialog({ open, accounts, onClose }: Props) {
  const { t } = useText();
  return (
    <Modal open={open} onClose={onClose} title={t('review.title')}>
      <ReviewForm accounts={accounts} onClose={onClose} />
    </Modal>
  );
}

function ReviewForm({ accounts, onClose }: Omit<Props, 'open'>) {
  const { t, f } = useText();
  const email = useEmail();
  const id = useId();
  const [skipped, setSkipped] = useState<ReadonlySet<string>>(new Set());
  const [error, setError] = useState('');
  const chosen = accounts.filter((account) => !skipped.has(account.id));
  const everything = chosen.length === accounts.length;

  const toggle = (account: string) => {
    const next = new Set(skipped);
    if (!next.delete(account)) next.add(account);
    setSkipped(next);
  };
  const decide = (allowed: Account[]) => {
    const ids = allowed.map((account) => account.id);
    const others = accounts.map((account) => account.id).filter((one) => !ids.includes(one));
    api.decide(ids, others).then(onClose, (reason: unknown) => setError(String(reason)));
  };

  return (
    <div className="grid gap-4">
      <div className="grid gap-1.5 text-pretty">
        <p>{t('review.intro')}</p>
        <p className="text-muted">{t('review.promise')}</p>
      </div>
      <label className="flex items-center gap-3 font-medium" htmlFor={`${id}-all`}>
        <Box
          id={`${id}-all`}
          checked={everything ? true : chosen.length > 0 ? 'indeterminate' : false}
          onChange={() => setSkipped(new Set(everything ? accounts.map((one) => one.id) : []))}
        />
        {t('review.all')}
      </label>
      <ul className="max-h-[42vh] overflow-y-auto rounded-lg border">
        {accounts.map((account, index) => (
          <li key={account.id} className="border-b px-3 last:border-0">
            <label htmlFor={`${id}-${index}`} className="flex items-center gap-3 py-2.5">
              <Box
                id={`${id}-${index}`}
                label={email(account.email)}
                checked={!skipped.has(account.id)}
                onChange={() => toggle(account.id)}
              />
              <AccountName account={account} />
              <span className="ml-auto shrink-0 text-xs text-muted">{account.source}</span>
            </label>
          </li>
        ))}
      </ul>
      {error && <p role="alert">{t('connectError.other', { error })}</p>}
      <div className="flex flex-wrap items-center gap-2">
        <Button variant="quiet" onClick={() => decide([])}>
          {t('review.none')}
        </Button>
        <Button className="ml-auto" onClick={onClose}>
          {t('review.later')}
        </Button>
        <Button variant="solid" disabled={chosen.length === 0} onClick={() => decide(chosen)}>
          {t('review.connect', { count: f.number(chosen.length) })}
        </Button>
      </div>
    </div>
  );
}

type BoxProps = {
  id: string;
  label?: string;
  checked: boolean | 'indeterminate';
  onChange: () => void;
};

function Box({ id, label, checked, onChange }: BoxProps) {
  return (
    <Checkbox.Root
      id={id}
      aria-label={label}
      checked={checked}
      onCheckedChange={onChange}
      className="grid size-6 shrink-0 place-items-center rounded-md border border-edge data-[state=checked]:border-ink data-[state=checked]:bg-ink data-[state=checked]:text-bg"
    >
      <Checkbox.Indicator>
        {checked === 'indeterminate' ? (
          <span className="block h-0.5 w-3 bg-ink" />
        ) : (
          <Check aria-hidden className="size-4" />
        )}
      </Checkbox.Indicator>
    </Checkbox.Root>
  );
}
