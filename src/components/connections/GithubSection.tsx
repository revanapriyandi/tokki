import { useEffect, useState } from 'react';
import { Section } from '@/components/settings/fields';
import { Button } from '@/components/ui/Button';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import type { useConnect } from './useConnect';

/** Login perangkat: pengguna memasukkan kode di GitHub, Tokki menunggu persetujuannya. */
export function GithubSection({ connect }: { connect: ReturnType<typeof useConnect> }) {
  const { t } = useText();
  const [code, setCode] = useState<string | null>(null);

  // Menutup dialog berarti batal, jadi Tokki berhenti bertanya ke GitHub.
  useEffect(() => () => void api.githubCancel(), []);

  const signIn = async () => {
    await connect.run('copilot', async () => {
      setCode(await api.githubCode());
      await api.githubWait();
    });
    setCode(null);
  };
  const openGithub = async (shown: string) => {
    await navigator.clipboard.writeText(shown).catch(() => undefined);
    await api.githubOpen();
  };

  return (
    <Section title={t('connect.browser')} hint={t('github.hint')}>
      {code === null ? (
        <Button
          variant="solid"
          className="justify-self-start"
          disabled={connect.busy}
          onClick={() => void signIn()}
        >
          {t('github.signIn')}
        </Button>
      ) : (
        <div className="grid justify-items-start gap-3 rounded-xl bg-sunken p-4">
          <p>{t('github.enter')}</p>
          <output className="text-3xl font-semibold tracking-widest tabular-nums select-all">
            {code}
          </output>
          <div className="flex flex-wrap gap-2">
            <Button variant="solid" onClick={() => void openGithub(code)}>
              {t('github.copyOpen')}
            </Button>
            <Button onClick={() => void api.githubCancel()}>{t('connections.cancel')}</Button>
          </div>
          <p role="status" className="text-muted">
            {t('github.waiting')}
          </p>
        </div>
      )}
    </Section>
  );
}
