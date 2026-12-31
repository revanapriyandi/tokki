import { LoaderCircle } from 'lucide-react';
import { useId, useRef, useState, type ChangeEvent, type PointerEvent } from 'react';
import { useEmail } from '@/components/AccountName';
import { Button } from '@/components/ui/Button';
import { useLive } from '@/hooks/useLive';
import { useSettings } from '@/hooks/useSettings';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import { hasReward, REWARDS } from '@/lib/level';
import { toolName } from '@/lib/tools';
import type { Level, Settings } from '@/lib/types';
import { cutout } from '@/mascot/cutout';
import { useStage } from '@/mascot/useStage';
import { PickerField, Section, ToggleField } from './fields';

const ALL = '*';
const KNOWN_ERRORS = ['imageEmpty', 'imageTooLarge'];

export function MascotSection() {
  const { t } = useText();
  const { settings, update } = useSettings();
  const [version, setVersion] = useState(0);
  const options = <T extends string>(prefix: string, values: readonly T[]) =>
    values.map((value) => ({ value, label: t(`${prefix}.${value}` as Key) }));

  const { data: level } = useLive(api.mascotLevel, 'usage-changed');
  const wears = REWARDS.filter(([name]) => name !== 'spin' && hasReward(level, name));
  const email = useEmail();
  const { data: accounts } = useLive(api.accounts, 'accounts-changed');
  // Nilai pilihan tidak boleh kosong, jadi semua akun ditulis sebagai bintang.
  const accountOptions = [
    { value: ALL, label: t('mascot.allActive') },
    ...(accounts ?? [])
      .filter((account) => account.allowed)
      .map((account) => ({
        value: account.id,
        label: `${toolName(account.tool)}, ${email(account.email)}`,
      })),
  ];

  return (
    <Section title={t('mascot.section')} hint={t('mascot.sectionHint')}>
      <div className="grid gap-5 grid-cols-[190px_1fr]">
        <div className="grid content-start gap-2.5">
          <Preview settings={settings} version={version} level={level} />
          <Button variant="solid" onClick={() => void api.mascotShow()}>
            {t('mascot.showNow')}
          </Button>
          {settings.mascotKind !== 'image' && (
            <div className="mt-1">
              <h3 className="text-[15px] font-semibold">
                {t(`mascotName.${settings.mascotKind}`)}
              </h3>
              <p className="text-xs text-pretty text-muted">
                {t(`mascotTrait.${settings.mascotKind}`)}
              </p>
              {level && <LevelCard level={level} />}
            </div>
          )}
        </div>
        <div className="grid content-start gap-4">
          <PickerField
            label={t('mascot.when')}
            value={settings.mascot}
            options={options('mascotWhen', ['always', 'minimized', 'hidden', 'off'] as const)}
            onChange={(mascot) => update({ mascot })}
          />
          <PickerField
            label={t('mascot.kind')}
            value={settings.mascotKind}
            options={options('mascotKind', [
              'boss',
              'cool',
              'cute',
              'meme',
              'rabbit',
              'image',
            ] as const)}
            onChange={(mascotKind) => update({ mascotKind })}
          />
          {!['image', 'meme'].includes(settings.mascotKind) && (
            <PickerField
              label={t('mascot.coat')}
              value={settings.mascotCoat}
              options={options('mascotCoat', ['black', 'white', 'gray', 'orange'] as const)}
              onChange={(mascotCoat) => update({ mascotCoat })}
            />
          )}
          {settings.mascotKind !== 'image' && level && (
            <PickerField
              label={t('mascot.wear')}
              value={hasReward(level, settings.mascotWear) ? settings.mascotWear : 'none'}
              options={options('mascotWear', ['none', ...wears.map(([name]) => name)])}
              onChange={(wear) => update({ mascotWear: wear === 'none' ? '' : wear })}
            />
          )}
          <PickerField
            label={t('mascot.size')}
            value={settings.mascotSize}
            options={options('mascotSize', ['small', 'medium', 'large'] as const)}
            onChange={(mascotSize) => update({ mascotSize })}
          />
          <PickerField
            label={t('mascot.follows')}
            value={
              accountOptions.some(({ value }) => value === settings.mascotAccount)
                ? settings.mascotAccount
                : ALL
            }
            options={accountOptions}
            onChange={(value) => update({ mascotAccount: value === ALL ? '' : value })}
          />
        </div>
      </div>
      <ToggleField
        label={t('mascot.walk')}
        hint={t('mascot.walkHint')}
        checked={settings.mascotWalk}
        onChange={(mascotWalk) => update({ mascotWalk })}
      />
      <ToggleField
        label={t('mascot.desk')}
        hint={t('mascot.deskHint')}
        checked={settings.mascotDesk}
        onChange={(mascotDesk) => update({ mascotDesk })}
      />
      <ToggleField
        label={t('mascot.hours')}
        hint={t('mascot.hoursHint')}
        checked={settings.mascotHours}
        onChange={(mascotHours) => update({ mascotHours })}
      />
      <ToggleField
        label={t('mascot.weather')}
        hint={t('mascot.weatherHint')}
        checked={settings.mascotWeather}
        onChange={(mascotWeather) => update({ mascotWeather })}
      />
      <ToggleField
        label={t('mascot.talks')}
        hint={t('mascot.talksHint')}
        checked={settings.mascotTalks}
        onChange={(mascotTalks) => update({ mascotTalks })}
      />
      <PickerField
        label={t('mascot.ai')}
        value={settings.mascotAi}
        options={options('mascotAi', ['auto', 'claude', 'codex', 'off'] as const)}
        onChange={(mascotAi) => update({ mascotAi })}
      />
      <p className="text-xs text-pretty text-muted">{t('mascot.aiHint')}</p>
      <ToggleField
        label={t('mascot.fresh')}
        hint={t('mascot.freshHint')}
        checked={settings.mascotFresh}
        onChange={(mascotFresh) => update({ mascotFresh })}
      />
      <ImageMaker
        onDone={() => {
          setVersion((before) => before + 1);
          update({ mascotKind: 'image' });
        }}
      />
    </Section>
  );
}

/** Level, kemajuannya, dan hadiah berikutnya. */
function LevelCard({ level }: { level: Level }) {
  const { t, f } = useText();
  const [now, all] = [level.points - level.from, level.to - level.from];
  const next = REWARDS.find(([, at]) => at > level.level);
  const title = t('mascot.level', { level: level.level });
  return (
    <div className="mt-4 text-xs text-pretty text-muted">
      <h3 className="text-[15px] font-semibold text-ink">{title}</h3>
      <div
        role="meter"
        aria-label={title}
        aria-valuenow={now}
        aria-valuemin={0}
        aria-valuemax={all}
        className="my-2 h-1.5 rounded-full bg-sunken"
      >
        <div className="h-full rounded-full bg-ink" style={{ width: `${(now / all) * 100}%` }} />
      </div>
      <p>{t('mascot.points', { now: f.number(now), all: f.number(all) })}</p>
      {next && (
        <p>{t('mascot.nextReward', { reward: t(`mascotWear.${next[0]}`), level: next[1] })}</p>
      )}
    </div>
  );
}

/** Pratinjau yang bisa diputar dengan menggeser. */
function Preview({
  settings,
  version,
  level,
}: {
  settings: Settings;
  version: number;
  level: Level | null;
}) {
  const { t } = useText();
  const { canvas, stage } = useStage({
    ...settings,
    imageVersion: version,
    worn: hasReward(level, settings.mascotWear) ? settings.mascotWear : '',
    twirls: hasReward(level, 'spin'),
  });
  const from = useRef<number | null>(null);

  const onPointerMove = (event: PointerEvent) => {
    if (from.current === null) return;
    stage?.rotate((event.clientX - from.current) / 60);
    from.current = event.clientX;
  };

  return (
    <button
      type="button"
      aria-label={t('mascot.preview')}
      title={t('mascot.preview')}
      className="relative h-[218px] cursor-grab touch-none rounded-xl bg-sunken active:cursor-grabbing"
      onPointerDown={(event) => {
        event.currentTarget.setPointerCapture(event.pointerId);
        from.current = event.clientX;
      }}
      onPointerMove={onPointerMove}
      onPointerUp={() => (from.current = null)}
      onKeyDown={(event) => {
        if (event.key === 'ArrowLeft') stage?.rotate(-0.3);
        if (event.key === 'ArrowRight') stage?.rotate(0.3);
      }}
      onDoubleClick={() => stage?.poke()}
    >
      {!stage && (
        <LoaderCircle
          aria-hidden
          className="absolute inset-0 m-auto size-5 text-muted motion-safe:animate-spin"
        />
      )}
      <canvas ref={canvas} aria-hidden className="pointer-events-none size-full" />
    </button>
  );
}

function ImageMaker({ onDone }: { onDone: () => void }) {
  const { t } = useText();
  const id = useId();
  const picker = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<File | null>(null);
  const [clean, setClean] = useState(true);
  const [error, setError] = useState('');

  const make = async (image: File, removeBackground: boolean) => {
    try {
      await api.saveMascotImage(await cutout(image, removeBackground));
      setError('');
      onDone();
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      setError(
        t(
          KNOWN_ERRORS.includes(code) ? (`mascotError.${code}` as Key) : 'mascotError.imageInvalid',
        ),
      );
    }
  };
  const onPick = (event: ChangeEvent<HTMLInputElement>) => {
    const picked = event.target.files?.[0];
    event.target.value = '';
    if (!picked) return;
    setFile(picked);
    void make(picked, clean);
  };

  return (
    <div className="grid gap-3 rounded-xl bg-sunken p-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="min-w-0">
          <p className="font-medium">{t('mascot.make')}</p>
          <p className="text-xs text-pretty text-muted">{t('mascot.makeHint')}</p>
        </div>
        <input
          ref={picker}
          id={id}
          type="file"
          accept="image/png,image/jpeg,image/webp,image/gif"
          aria-label={t('mascot.pick')}
          tabIndex={-1}
          className="sr-only"
          onChange={onPick}
        />
        <Button onClick={() => picker.current?.click()}>{t('mascot.pick')}</Button>
      </div>
      <ToggleField
        label={t('mascot.clean')}
        hint={t('mascot.cleanHint')}
        checked={clean}
        onChange={(next) => {
          setClean(next);
          if (file) void make(file, next);
        }}
      />
      {error && (
        <p role="alert" className="text-bad">
          {error}
        </p>
      )}
    </div>
  );
}
