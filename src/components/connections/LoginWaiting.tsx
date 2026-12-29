import { listen } from '@tauri-apps/api/event';
import { useEffect, useId, useState, type FormEvent } from 'react';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import { api } from '@/lib/api';

/** Login OAuth yang sedang ditunggu di browser, dengan jalan keluar bila browsernya tidak terbuka. */
export function LoginWaiting({ tool }: { tool: string }) {
  const { t } = useText();
  const id = useId();
  const [page, setPage] = useState('');
  const [copied, setCopied] = useState(false);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const subscription = listen<string>('login-page', (event) => setPage(event.payload));
    return () => void subscription.then((stop) => stop());
  }, []);

  const send = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = event.currentTarget;
    api.loginCode(String(new FormData(form).get('code'))).then(
      () => {
        form.reset();
        setFailed(false);
      },
      () => setFailed(true),
    );
  };

  return (
    <div className="grid justify-items-start gap-3 rounded-xl bg-sunken p-4 transition duration-200 starting:opacity-0">
      <p role="status">{t('connect.waiting')}</p>
      <div className="flex flex-wrap gap-2">
        <Button
          disabled={!page}
          onClick={() =>
            void navigator.clipboard.writeText(page).then(
              () => setCopied(true),
              () => undefined,
            )
          }
        >
          {t(copied ? 'connect.copied' : 'connect.copyPage')}
        </Button>
        <Button onClick={() => void api.loginCancel()}>{t('connections.cancel')}</Button>
      </div>
      {tool === 'claude' && (
        <form onSubmit={send} className="grid w-full gap-1 text-xs text-muted">
          <label htmlFor={id}>{t('connect.code')}</label>
          <div className="flex gap-2">
            <input
              id={id}
              name="code"
              required
              autoComplete="off"
              spellCheck={false}
              className="h-8 min-w-0 flex-1 rounded-md border border-edge bg-transparent px-3 text-sm text-ink"
            />
            <Button type="submit" className="text-sm text-ink">
              {t('connect.sendCode')}
            </Button>
          </div>
          {failed && <p role="alert">{t('connectError.codeInvalid')}</p>}
        </form>
      )}
    </div>
  );
}
