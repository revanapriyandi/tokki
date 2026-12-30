import { ArrowLeft } from 'lucide-react';
import { useId, useState, type FormEvent } from 'react';
import { Logo } from '@/components/Logo';
import { Section } from '@/components/settings/fields';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
import { matches, SearchField } from '@/components/ui/SearchField';
import { useText } from '@/i18n';
import { api } from '@/lib/api';
import { BRANDS, toolName, type Brand } from '@/lib/tools';
import type { Account } from '@/lib/types';
import { GithubSection } from './GithubSection';
import { LoginWaiting } from './LoginWaiting';
import { useConnect } from './useConnect';

const FIELD =
  'mt-1 block h-8 w-full rounded-md border border-edge bg-transparent px-3 text-sm text-ink';

const logoOf = ({ name, url, local, login, key }: Brand) =>
  url ? name : (local ?? login ?? key ?? '');

/** Aplikasi, penyedia di internet, lalu server di komputer sendiri. */
const groupOf = ({ isApp, url }: Brand) =>
  isApp ? 'connect.apps' : url ? 'connect.local' : 'connect.providers';

type Connect = ReturnType<typeof useConnect>;
type Props = { open: boolean; accounts: Account[]; onClose: () => void };

/** Pilih AI-nya dulu, lalu yang tampil hanya cara masuk untuk AI itu. */
export function ConnectDialog({ open, accounts, onClose }: Props) {
  const { t } = useText();
  const attempt = useConnect();
  const [brand, setBrand] = useState<Brand | null>(null);
  // Menutup dialog berarti batal, jadi login di browser tidak ditunggu lagi.
  const close = () => {
    void api.loginCancel();
    setBrand(null);
    attempt.clear();
    onClose();
  };
  const connect: Connect = {
    ...attempt,
    // Setelah berhasil tidak ada lagi yang perlu dikerjakan di sini, jadi akunnya langsung terlihat.
    run: async (...job) => {
      const connected = await attempt.run(...job);
      if (connected) close();
      return connected;
    },
  };
  const pick = (next: Brand | null) => {
    connect.clear();
    setBrand(next);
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
      {brand ? (
        <Ways brand={brand} accounts={accounts} connect={connect} onBack={() => pick(null)} />
      ) : (
        <BrandList onPick={pick} />
      )}
    </Modal>
  );
}

/** Setiap petak menyebut cara yang tersedia, jadi tidak ada langkah yang ternyata buntu. */
function BrandList({ onPick }: { onPick: (brand: Brand) => void }) {
  const { t } = useText();
  const [query, setQuery] = useState('');
  const offer = (brand: Brand) =>
    [
      brand.login && t('connect.byLogin'),
      brand.key && t('connect.byKey'),
      brand.local && t('connect.byLocal'),
    ]
      .filter(Boolean)
      .join(', ');
  const found = BRANDS.filter((brand) => matches(query, brand.name, offer(brand)));
  return (
    <div className="grid gap-4">
      <p className="text-muted">{t('connect.pick')}</p>
      <SearchField label={t('connect.search')} value={query} onChange={setQuery} fill />
      {(['connect.apps', 'connect.providers', 'connect.local'] as const).map((title) => {
        const listed = found.filter((brand) => groupOf(brand) === title);
        if (listed.length === 0) return null;
        return (
          <section key={title}>
            <h3 className="mb-2 font-semibold">{t(title)}</h3>
            <ul className="grid grid-cols-3 gap-2">
              {listed.map((brand) => (
                <li key={brand.name}>
                  <button
                    type="button"
                    className="flex h-full w-full items-center gap-3 rounded-lg border px-3 py-2 text-left transition-colors hover:bg-sunken"
                    onClick={() => onPick(brand)}
                  >
                    <Logo name={logoOf(brand)} />
                    <span className="min-w-0">
                      <span className="block truncate font-medium">{brand.name}</span>
                      <span className="block truncate text-xs text-muted">{offer(brand)}</span>
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          </section>
        );
      })}
      {found.length === 0 && <p className="text-muted">{t('palette.empty')}</p>}
    </div>
  );
}

type WaysProps = { brand: Brand; accounts: Account[]; connect: Connect; onBack: () => void };

function Ways({ brand, accounts, connect, onBack }: WaysProps) {
  const { t } = useText();
  return (
    <>
      <Button variant="quiet" className="-ml-2" disabled={connect.busy} onClick={onBack}>
        <ArrowLeft aria-hidden className="size-4" />
        {t('connect.allBrands')}
      </Button>
      <h3 className="mt-3 mb-4 flex items-center gap-2.5 text-base font-semibold">
        <Logo name={logoOf(brand)} />
        {brand.name}
      </h3>
      {brand.login === 'github' && <GithubSection connect={connect} />}
      {brand.login && brand.login !== 'github' && (
        <LoginSection tool={brand.login} connect={connect} />
      )}
      {brand.key && (
        <KeySection
          provider={brand.key}
          gateway={brand.url ? brand : undefined}
          primary={!brand.login}
          accounts={accounts}
          connect={connect}
        />
      )}
      {brand.local && (
        <Section
          title={t('connect.byLocal')}
          hint={
            brand.local === 'antigravity'
              ? t('connect.localLimits')
              : t('connect.localUsage', { tool: toolName(brand.local) })
          }
        >
          {null}
        </Section>
      )}
    </>
  );
}

function LoginSection({ tool, connect }: { tool: string; connect: Connect }) {
  const { t } = useText();
  const [waiting, setWaiting] = useState(false);
  const signIn = async () => {
    setWaiting(true);
    await connect.run(tool, () => api.connectLogin(tool, null));
    setWaiting(false);
  };
  return (
    <Section title={t('connect.browser')} hint={t('connect.browserHint', { tool: toolName(tool) })}>
      {waiting ? (
        <LoginWaiting tool={tool} />
      ) : (
        <div className="flex flex-wrap gap-2">
          <Button variant="solid" disabled={connect.busy} onClick={() => void signIn()}>
            {t('connect.signIn')}
          </Button>
          <Button
            disabled={connect.busy}
            onClick={() => void connect.run(tool, () => api.connectFile(tool))}
          >
            {t('connect.pickFile')}
          </Button>
        </div>
      )}
    </Section>
  );
}

type KeyProps = {
  provider: string;
  /** Server di komputer sendiri, yang kuncinya boleh kosong. */
  gateway?: Brand;
  primary: boolean;
  accounts: Account[];
  connect: Connect;
};

function KeySection({ provider, gateway, primary, accounts, connect }: KeyProps) {
  const { t } = useText();
  const id = useId();
  const isCustom = provider === 'custom-api';
  // Namanya boleh kosong. Nomor berikutnya mencegah kunci lama tertimpa.
  let number = 1;
  const suggested = () =>
    gateway
      ? [gateway.name, number > 1 && number].filter(Boolean).join(' ')
      : t('connect.keyName', { number: String(number) });
  while (accounts.some((account) => account.id === `${provider}:${suggested()}`)) number++;

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    const name = String(data.get('name')).trim() || suggested();
    const saved = await connect.run(provider, () =>
      api.connectKey(
        provider,
        name,
        String(data.get('key')).trim() || 'lokal',
        isCustom ? String(data.get('url')) : null,
      ),
    );
    // Kunci tidak dibiarkan tersisa di layar setelah tersimpan.
    if (saved) form.reset();
  };

  return (
    <Section
      title={t('connect.key')}
      hint={t(gateway ? 'connect.localHint' : isCustom ? 'connect.customHint' : 'connect.keyHint')}
    >
      <form onSubmit={(event) => void submit(event)} className="grid grid-cols-2 gap-3">
        {isCustom && (
          <label htmlFor={`${id}-url`} className="col-span-2 text-xs text-muted">
            {t('connect.address')}
            <input
              id={`${id}-url`}
              name="url"
              required
              maxLength={300}
              defaultValue={gateway?.url}
              autoComplete="off"
              spellCheck={false}
              placeholder="https://api.contoh.id/v1"
              className={FIELD}
            />
          </label>
        )}
        <label htmlFor={`${id}-key`} className="text-xs text-muted">
          {t(gateway ? 'connect.secretOptional' : 'connect.secret')}
          <input
            id={`${id}-key`}
            name="key"
            type="password"
            required={!gateway}
            autoComplete="off"
            spellCheck={false}
            className={FIELD}
          />
        </label>
        <label htmlFor={`${id}-name`} className="text-xs text-muted">
          {t('connect.name')}
          <input
            id={`${id}-name`}
            name="name"
            maxLength={60}
            autoComplete="off"
            placeholder={suggested()}
            className={FIELD}
          />
        </label>
        <Button
          type="submit"
          variant={primary ? 'solid' : undefined}
          busy={connect.busy}
          className="justify-self-start"
        >
          {t('connect.save')}
        </Button>
      </form>
    </Section>
  );
}
