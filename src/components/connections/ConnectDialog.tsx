import { useId, useState, type FormEvent } from 'react';
import { Section } from '@/components/settings/fields';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
import { Picker } from '@/components/ui/Picker';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { KEY_PROVIDERS, LOGIN_TOOLS, toolName } from '@/lib/tools';
import { LoginWaiting } from './LoginWaiting';
import { GithubSection } from './GithubSection';
import { useConnect } from './useConnect';

const FIELD =
  'mt-1 block h-8 w-full rounded-md border border-edge bg-transparent px-3 text-sm text-ink';

type Connect = ReturnType<typeof useConnect>;

export function ConnectDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t } = useText();
  const connect = useConnect();
  // Menutup dialog berarti batal, jadi login di browser tidak ditunggu lagi.
  const close = () => {
    void api.loginCancel();
    onClose();
  };
  return (
    <Modal open={open} onClose={close} title={t('connect.title')}>
      <p
        role={connect.failed ? 'alert' : 'status'}
        className={
          connect.message
            ? 'sticky top-0 z-10 mb-4 rounded-lg border bg-sunken px-4 py-2.5'
            : undefined
        }
      >
        {connect.message}
      </p>
      <GithubSection connect={connect} />
      <LoginSection connect={connect} />
      <KeySection connect={connect} />
      <FileSection connect={connect} />
    </Modal>
  );
}

function LoginSection({ connect }: { connect: Connect }) {
  const { t } = useText();
  const [waiting, setWaiting] = useState<string | null>(null);
  const signIn = async (tool: string) => {
    setWaiting(tool);
    await connect.run(tool, () => api.connectLogin(tool, null));
    setWaiting(null);
  };
  return (
    <Section title={t('connect.login')} hint={t('connect.loginHint')}>
      <div className="flex flex-wrap gap-2">
        {LOGIN_TOOLS.map((tool) => (
          <Button key={tool} disabled={connect.busy} onClick={() => void signIn(tool)}>
            {t('connect.loginWith', { tool: toolName(tool) })}
          </Button>
        ))}
      </div>
      {waiting && <LoginWaiting tool={waiting} />}
    </Section>
  );
}

function FileSection({ connect }: { connect: Connect }) {
  const { t } = useText();
  return (
    <Section title={t('connect.file')} hint={t('connect.fileHint')}>
      <div className="flex flex-wrap gap-2">
        {LOGIN_TOOLS.map((tool) => (
          <Button
            key={tool}
            disabled={connect.busy}
            onClick={() => void connect.run(tool, () => api.connectFile(tool))}
          >
            {t('connect.fileFor', { tool: toolName(tool) })}
          </Button>
        ))}
      </div>
    </Section>
  );
}

function KeySection({ connect }: { connect: Connect }) {
  const { t } = useText();
  const id = useId();
  const [provider, setProvider] = useState(KEY_PROVIDERS[0]!);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    const saved = await connect.run(provider, () =>
      api.connectKey(provider, String(data.get('name')), String(data.get('key'))),
    );
    // Kunci tidak dibiarkan tersisa di layar setelah tersimpan.
    if (saved) form.reset();
  };

  return (
    <Section title={t('connect.key')} hint={t('connect.keyHint')}>
      <form onSubmit={(event) => void submit(event)} className="grid gap-3 grid-cols-2">
        <div className="grid content-start gap-1 text-xs text-muted">
          <span>{t('connect.provider')}</span>
          <div className="text-sm text-ink *:w-full">
            <Picker
              label={t('connect.provider')}
              value={provider}
              options={KEY_PROVIDERS.map((value) => ({ value, label: toolName(value) }))}
              onChange={setProvider}
            />
          </div>
        </div>
        <label htmlFor={`${id}-name`} className="text-xs text-muted">
          {t('connect.name')}
          <input
            id={`${id}-name`}
            name="name"
            required
            maxLength={60}
            autoComplete="off"
            placeholder={t('connect.namePlaceholder')}
            className={FIELD}
          />
        </label>
        <label htmlFor={`${id}-key`} className="text-xs text-muted col-span-2">
          {t('connect.secret')}
          <input
            id={`${id}-key`}
            name="key"
            type="password"
            required
            autoComplete="off"
            spellCheck={false}
            className={FIELD}
          />
        </label>
        <Button type="submit" busy={connect.busy} className="justify-self-start">
          {t('connect.save')}
        </Button>
      </form>
    </Section>
  );
}
