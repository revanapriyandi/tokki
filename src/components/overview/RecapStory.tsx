import clsx from 'clsx';
import { animate, AnimatePresence, motion, useReducedMotion } from 'motion/react';
import { Dialog } from 'radix-ui';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { useSettings } from '@/hooks/useSettings';
import { useText, type Key } from '@/i18n';
import { api } from '@/lib/api';
import { folderName } from '@/lib/format';
import { persona } from '@/lib/recap';
import { toolColor } from '@/lib/tools';
import type { Rank, Recap } from '@/lib/types';
import { useStage } from '@/mascot/useStage';

const PAGES = 7;
/** Yang membawakan tiap halaman, sama dengan urutan di `stage/mod.rs`. */
const TELLERS = ['meme', 'boss', 'cute', 'cool', 'meme', 'cute', 'boss'] as const;
const SPRING = { type: 'spring', stiffness: 170, damping: 16 } as const;
const ORANGE = '#e76624';

type Formats = ReturnType<typeof useText>;
type Props = { recap: Recap; onClose: () => void };

/** Kilas balik setahun, halaman demi halaman. Di Windows, versi layar penuhnya ada di `native/stage/story.rs`. */
export function RecapStory({ recap, onClose }: Props) {
  const text = useText();
  const { t } = text;
  const { settings } = useSettings();
  const [page, setPage] = useState(0);
  const [saved, setSaved] = useState<boolean | null>(null);
  const last = page === PAGES - 1;
  const year = String(recap.year);
  const next = () => setPage((now) => Math.min(PAGES - 1, now + 1));
  const back = () => setPage((now) => Math.max(0, now - 1));
  const save = () =>
    void api.saveReport(picture(recap, text, settings.language)).then(
      () => setSaved(true),
      () => setSaved(false),
    );
  const saveLabel =
    saved === null ? 'recap.save' : saved ? 'recap.saved' : ('recap.saveFailed' as const);
  return (
    <Dialog.Root open onOpenChange={(open) => !open && onClose()}>
      <Dialog.Portal>
        <Dialog.Content
          aria-describedby={undefined}
          onKeyDown={(event) => {
            if (event.key === 'ArrowRight') next();
            if (event.key === 'ArrowLeft') back();
          }}
          className="fixed inset-0 z-50 flex flex-col items-center overflow-clip bg-[#0b0b0c] px-6 pt-6 pb-4 text-[#f2f2f2] outline-none"
        >
          <Glow page={page} />
          <Dialog.Title className="relative text-[#b4b4b8]">
            {t('recap.title', { year })}
          </Dialog.Title>
          <div aria-hidden className="relative mt-2.5 flex gap-1">
            {Array.from({ length: PAGES }, (_, index) => (
              <span
                key={index}
                className={clsx(
                  'h-[3px] w-9 rounded-full transition-colors duration-500',
                  index <= page ? 'bg-[#f2f2f2]' : 'bg-[#2c2c2e]',
                )}
              />
            ))}
          </div>
          <AnimatePresence mode="wait">
            <motion.div
              key={page}
              className="relative flex w-full max-w-140 flex-1 flex-col items-center justify-center"
              initial={{ opacity: 0, y: 18 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -12, transition: { duration: 0.15 } }}
              transition={{ duration: 0.35 }}
            >
              <Page recap={recap} page={page} />
            </motion.div>
          </AnimatePresence>
          <div className="relative flex flex-col items-center gap-1">
            <button
              type="button"
              onClick={last ? save : next}
              className="h-12 min-w-55 rounded-full bg-[#f2f2f2] px-8 text-[15px] font-semibold text-[#111] transition-transform hover:scale-[1.03]"
            >
              {t(last ? saveLabel : page === 0 ? 'recap.start' : 'recap.next')}
            </button>
            <div className="flex gap-2 text-[#b4b4b8]">
              {page > 0 && (
                <button type="button" onClick={back} className="h-8 px-3 hover:text-[#f2f2f2]">
                  {t('stage.back')}
                </button>
              )}
              {(page === 0 || last) && (
                <button type="button" onClick={onClose} className="h-8 px-3 hover:text-[#f2f2f2]">
                  {t('app.close')}
                </button>
              )}
            </div>
          </div>
          <Teller page={page} />
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

/** Dua cahaya lembut yang bergeser setiap halaman berganti. */
function Glow({ page }: { page: number }) {
  return (
    <>
      {[ORANGE, '#6aa5ff'].map((color, index) => (
        <motion.div
          key={color}
          aria-hidden
          className="absolute size-[70vmax] rounded-full opacity-15"
          style={{ background: `radial-gradient(circle, ${color}, transparent 62%)` }}
          animate={{
            x: `${Math.sin(page * 1.3 + index * 3) * 32}vw`,
            y: `${Math.cos(page * 1.1 + index * 3) * 26}vh`,
          }}
          transition={{ duration: 1.6, ease: [0.22, 1, 0.36, 1] }}
        />
      ))}
    </>
  );
}

/** Satu maskot yang membawakan halamannya. */
function Teller({ page }: { page: number }) {
  const { t } = useText();
  const kind = TELLERS[page]!;
  const { canvas, stage } = useStage({
    mascotKind: kind,
    mascotCoat: 'black',
    worn: page === PAGES - 1 ? 'party' : '',
  });
  useEffect(() => {
    if (!stage) return;
    Object.assign(stage.state, {
      emotion: page === PAGES - 1 ? 'happy' : 'calm',
      upright: true,
    });
    stage.poke();
  }, [stage, page]);
  return (
    <div className="relative flex h-[24vh] items-end">
      <canvas ref={canvas} aria-hidden className="h-full w-[19vh]" />
      <motion.p
        key={page}
        className="absolute bottom-[70%] left-[85%] w-max max-w-60 rounded-xl border border-[#2a2a2a] bg-[#161616] px-3 py-1.5"
        initial={{ opacity: 0, y: 10 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.7 }}
      >
        {t(`mascotName.${kind}`)}: {t(`recap.say.${page}` as Key)}
      </motion.p>
    </div>
  );
}

function Heading({ children }: { children: ReactNode }) {
  return <h2 className="mb-7 text-center text-[26px] font-semibold">{children}</h2>;
}

function Page({ recap, page }: { recap: Recap; page: number }) {
  const { t, f } = useText();
  if (page === 0) return <Start year={String(recap.year)} />;
  if (page === 1) {
    return (
      <>
        <Heading>{t('recap.tokens')}</Heading>
        <p
          className="text-[84px] leading-none font-semibold tabular-nums"
          style={{ color: ORANGE }}
        >
          <Counted value={recap.totals.tokens} format={f.compact} />
        </p>
        <Figures
          facts={[
            ['recap.cost', f.money(recap.totals.cost)],
            ['totals.requests', f.number(recap.totals.requests)],
            ['report.sessions', f.number(recap.sessions)],
          ]}
        />
        <p className="mt-8 text-[#b4b4b8]">{t('recap.since', { day: f.day(recap.firstDay) })}</p>
      </>
    );
  }
  if (page === 2) {
    return (
      <>
        <Heading>{t('recap.rhythm')}</Heading>
        <Months months={recap.months} year={recap.year} />
        <Figures
          facts={[
            ['recap.active', f.number(recap.active)],
            ['recap.longest', f.number(recap.longest)],
            ['recap.busiest', f.day(recap.busiestDay)],
          ]}
        />
        <p className="mt-4 text-xs text-[#b4b4b8]">
          {t('recap.busiestTokens', { tokens: f.compact(recap.busiestTokens) })}
        </p>
      </>
    );
  }
  if (page === 3) return <Clock hours={recap.hours} />;
  if (page === 4)
    return <Ranking title={t('recap.models')} ranks={recap.models} name={(one) => one} />;
  if (page === 5)
    return <Ranking title={t('recap.projects')} ranks={recap.projects} name={folderName} />;
  return <Summary recap={recap} />;
}

function Start({ year }: { year: string }) {
  const { t } = useText();
  return (
    <>
      <p className="flex overflow-hidden text-[128px] leading-[1.15] font-[650] tracking-tight">
        {[...year].map((letter, index) => (
          <motion.span
            key={index}
            style={{ color: index < 2 ? undefined : ORANGE }}
            initial={{ y: '110%', rotate: 9 }}
            animate={{ y: 0, rotate: 0 }}
            transition={{ ...SPRING, delay: 0.2 + index * 0.09 }}
          >
            {letter}
          </motion.span>
        ))}
      </p>
      <p className="mt-2 text-[26px] font-semibold">{t('recap.lead')}</p>
      <p className="mt-2 text-[#b4b4b8]">{t('recap.private')}</p>
    </>
  );
}

function Counted({ value, format }: { value: number; format: (value: number) => string }) {
  const node = useRef<HTMLSpanElement>(null);
  const still = useReducedMotion();
  useEffect(() => {
    const controls = animate(0, value, {
      duration: still ? 0 : 1.5,
      ease: 'easeOut',
      onUpdate: (now) => {
        if (node.current) node.current.textContent = format(Math.round(now));
      },
    });
    return () => controls.stop();
  }, [value, format, still]);
  return (
    <>
      <span className="sr-only">{format(value)}</span>
      <span ref={node} aria-hidden />
    </>
  );
}

function Figures({ facts }: { facts: [Key, string][] }) {
  const { t } = useText();
  return (
    <dl className="mt-9 grid w-full grid-cols-3 text-center">
      {facts.map(([key, value], index) => (
        <motion.div
          key={key}
          className="flex flex-col-reverse"
          initial={{ opacity: 0, y: 12 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.4 + index * 0.08 }}
        >
          <dt className="mt-1 text-xs text-[#b4b4b8]">{t(key)}</dt>
          <dd className="text-[26px] leading-tight font-semibold tabular-nums">{value}</dd>
        </motion.div>
      ))}
    </dl>
  );
}

const shadeOf = (tokens: number, most: number) =>
  tokens === most ? ORANGE : tokens > 0 ? '#8a8a90' : '#2c2c2e';

function Months({ months, year }: { months: number[]; year: number }) {
  const { language } = useSettings().settings;
  const most = Math.max(1, ...months);
  const name = new Intl.DateTimeFormat(language, { month: 'short' });
  return (
    <div aria-hidden className="flex h-44 w-full gap-3">
      {months.map((tokens, index) => (
        <div key={index} className="flex flex-1 flex-col justify-end text-center">
          <motion.div
            className="min-h-[3px] rounded-[5px]"
            style={{ background: shadeOf(tokens, most) }}
            initial={{ height: 0 }}
            animate={{ height: `${(tokens / most) * 84}%` }}
            transition={{ ...SPRING, delay: 0.2 + index * 0.05 }}
          />
          <span className="mt-1.5 text-xs text-[#b4b4b8]">
            {name.format(new Date(year, index, 1))}
          </span>
        </div>
      ))}
    </div>
  );
}

function Clock({ hours }: { hours: number[] }) {
  const { t } = useText();
  const most = Math.max(1, ...hours);
  const name = persona(hours);
  const peak = String(hours.indexOf(most)).padStart(2, '0');
  return (
    <>
      <Heading>{t(`recap.persona.${name}`)}</Heading>
      <svg aria-hidden viewBox="-165 -165 330 330" className="h-[34vh]">
        {hours.map((tokens, hour) => (
          <g key={hour} transform={`rotate(${hour * 15})`}>
            <motion.line
              x1={0}
              x2={0}
              y1={-62}
              stroke={shadeOf(tokens, most)}
              strokeWidth={9}
              strokeLinecap="round"
              initial={{ y2: -62 }}
              animate={{ y2: -67 - Math.sqrt(tokens / most) * 62 }}
              transition={{ ...SPRING, delay: 0.2 + hour * 0.025 }}
            />
            {hour % 6 === 0 && (
              <text
                y={-148}
                transform={`rotate(${-hour * 15} 0 -148)`}
                textAnchor="middle"
                dominantBaseline="middle"
                fontSize={12}
                fill="#b4b4b8"
              >
                {String(hour).padStart(2, '0')}
              </text>
            )}
          </g>
        ))}
        <text textAnchor="middle" dominantBaseline="middle" fontSize={27} fill="#f2f2f2">
          {peak}.00
        </text>
      </svg>
      <p className="mt-5 text-[#b4b4b8]">{t(`recap.personaHint.${name}`)}</p>
    </>
  );
}

type RankingProps = { title: string; ranks: Rank[]; name: (name: string) => string };

function Ranking({ title, ranks, name }: RankingProps) {
  const { t, f } = useText();
  const most = Math.max(1, ranks[0]?.tokens ?? 1);
  return (
    <>
      <Heading>{title}</Heading>
      {ranks.length === 0 && <p className="text-[#b4b4b8]">{t('recap.nothing')}</p>}
      <ol className="grid w-full gap-5">
        {ranks.map((rank, index) => (
          <li key={rank.name}>
            <p className="flex justify-between gap-4">
              <span className="truncate text-[15px] font-semibold">{name(rank.name)}</span>
              <span className="text-[#b4b4b8] tabular-nums">{f.compact(rank.tokens)}</span>
            </p>
            <div className="mt-1.5 h-2 rounded-full bg-[#2c2c2e]">
              <motion.div
                data-theme="dark"
                className="h-full min-w-2 rounded-full"
                style={{ background: toolColor(rank.tool) }}
                initial={{ width: 0 }}
                animate={{ width: `${(rank.tokens / most) * 100}%` }}
                transition={{ duration: 0.7, delay: 0.2 + index * 0.09, ease: 'easeOut' }}
              />
            </div>
          </li>
        ))}
      </ol>
    </>
  );
}

const factsOf = ({ t, f }: Formats, recap: Recap): [Key, string][] => [
  ['breakdown.tokens', f.compact(recap.totals.tokens)],
  ['recap.cost', f.money(recap.totals.cost)],
  ['recap.active', f.number(recap.active)],
  ['recap.longest', f.number(recap.longest)],
  ['recap.model', recap.models[0]?.name ?? ''],
  ['recap.style', t(`recap.persona.${persona(recap.hours)}`)],
];

function Summary({ recap }: { recap: Recap }) {
  const text = useText();
  const { t } = text;
  return (
    <>
      <Heading>{t('recap.thanks', { year: String(recap.year) })}</Heading>
      <dl className="grid w-full grid-cols-2 gap-3">
        {factsOf(text, recap).map(([key, value], index) => (
          <motion.div
            key={key}
            className="rounded-xl bg-white/6 px-4 py-3"
            initial={{ opacity: 0, scale: 0.94 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={{ ...SPRING, delay: index * 0.07 }}
          >
            <dt className="text-xs text-[#b4b4b8]">{t(key)}</dt>
            <dd className="truncate text-xl leading-8 font-semibold">{value}</dd>
          </motion.div>
        ))}
      </dl>
      <p className="mt-5 text-xs text-[#b4b4b8]">{t('recap.saveHint')}</p>
    </>
  );
}

/** Gambar 2400 kali 1260 piksel tanpa nama proyek, sebagai PNG dalam base64. */
function picture(recap: Recap, text: Formats, language: string) {
  const canvas = document.createElement('canvas');
  [canvas.width, canvas.height] = [2400, 1260];
  const context = canvas.getContext('2d')!;
  const family = getComputedStyle(document.body).fontFamily;
  const write = (
    words: string,
    x: number,
    y: number,
    size: number,
    color: string,
    weight = 600,
  ) => {
    context.font = `${weight} ${size}px ${family}`;
    context.fillStyle = color;
    context.fillText(words, x, y);
  };
  context.scale(2, 2);
  context.fillStyle = '#0f0f11';
  context.fillRect(0, 0, 1200, 630);
  write(text.t('recap.title', { year: String(recap.year) }), 56, 78, 28, '#f2f2f2');
  const tokens = text.f.compact(recap.totals.tokens);
  write(text.t('context.tokens', { tokens }), 56, 196, 84, ORANGE);
  factsOf(text, recap)
    .slice(1)
    .forEach(([key, value], index) => {
      const [x, y] = [56 + (index % 3) * 360, 256 + Math.floor(index / 3) * 78];
      write(text.t(key), x, y, 12, '#b4b4b8', 400);
      write(value, x, y + 32, 26, '#f2f2f2');
    });
  const most = Math.max(1, ...recap.months);
  const name = new Intl.DateTimeFormat(language, { month: 'short' });
  recap.months.forEach((one, index) => {
    const high = Math.max(3, (one / most) * 140);
    const x = 56 + index * 91;
    context.fillStyle = shadeOf(one, most);
    context.beginPath();
    context.roundRect(x, 558 - high, 76, high, 6);
    context.fill();
    write(name.format(new Date(recap.year, index, 1)), x, 580, 12, '#b4b4b8', 400);
  });
  write('Tokki', 1090, 78, 18, '#b4b4b8');
  return canvas.toDataURL('image/png').split(',')[1]!;
}
