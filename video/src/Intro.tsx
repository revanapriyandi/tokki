import type { ReactNode } from 'react';
import { AbsoluteFill, Img, interpolate, Sequence, staticFile, useCurrentFrame } from 'remotion';
import { Actor } from './Actor';
import { Rabbit, Rising } from './Logo';
import { GROUND, INK, MUTED, ORANGE, glide, mix, pop } from './style';

const CUTS = { logo: 0, overview: 88, limits: 232, year: 338, cast: 440, end: 602 };
export const INTRO_FRAMES = 700;

export function Intro() {
  return (
    <AbsoluteFill style={{ background: '#0b0b0b', color: INK, fontFamily: 'Hanken Grotesk' }}>
      <Scene from={CUTS.logo} to={CUTS.overview}>
        <Opening />
      </Scene>
      <Scene from={CUTS.overview} to={CUTS.limits}>
        <Overview />
      </Scene>
      <Scene from={CUTS.limits} to={CUTS.year}>
        <Limits />
      </Scene>
      <Scene from={CUTS.year} to={CUTS.cast}>
        <Year />
      </Scene>
      <Scene from={CUTS.cast} to={CUTS.end}>
        <Cast />
      </Scene>
      <Scene from={CUTS.end} to={INTRO_FRAMES} stays>
        <Ending />
      </Scene>
    </AbsoluteFill>
  );
}

type SceneProps = { from: number; to: number; stays?: boolean; children: ReactNode };

/** Tiap adegan mundur sedikit dan meredup sebelum adegan berikutnya masuk. */
function Scene({ from, to, stays, children }: SceneProps) {
  const frame = useCurrentFrame();
  const leaving = stays ? 0 : glide(frame, to - 10, to);
  return (
    <Sequence from={from} durationInFrames={to - from}>
      <AbsoluteFill style={{ opacity: 1 - leaving, transform: `scale(${1 - leaving * 0.05})` }}>
        {children}
      </AbsoluteFill>
    </Sequence>
  );
}

function Opening() {
  const frame = useCurrentFrame();
  const aside = glide(frame, 26, 52);
  return (
    <AbsoluteFill style={{ alignItems: 'center', justifyContent: 'center' }}>
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          transform: `translateX(${mix(330, 0, aside)}px)`,
        }}
      >
        <Rabbit size={300} at={2} />
        <div
          style={{
            width: 660,
            paddingLeft: 40,
            fontSize: 250,
            fontWeight: 650,
            letterSpacing: '-0.04em',
            lineHeight: 1,
          }}
        >
          <Rising text="Tokki" at={30} step={3} />
        </div>
      </div>
      <p style={{ margin: '46px 0 0', fontSize: 46, color: MUTED, opacity: glide(frame, 48, 66) }}>
        Know how much of your AI plan is left
      </p>
    </AbsoluteFill>
  );
}

function Caption({ title, text, at }: { title: string; text: string; at: number }) {
  const frame = useCurrentFrame();
  return (
    <div>
      <h2
        style={{
          margin: 0,
          fontSize: 88,
          fontWeight: 650,
          letterSpacing: '-0.03em',
          lineHeight: 1.05,
        }}
      >
        {title.split('\n').map((line, index) => (
          <div key={line}>
            <Rising text={line} at={at + index * 8} step={1} />
          </div>
        ))}
      </h2>
      <p
        style={{
          margin: '28px 0 0',
          fontSize: 36,
          lineHeight: 1.4,
          color: MUTED,
          opacity: glide(frame, at + 22, at + 40),
        }}
      >
        {text}
      </p>
    </div>
  );
}

/** Tangkapan layar yang melayang miring, lalu mendekat ke satu bagiannya. */
function Screen({
  src,
  ratio,
  tilt,
  near,
  style,
}: {
  src: string;
  ratio: number;
  tilt: [number, number];
  near: { at: [number, number]; scale: number; from: number; to: number };
  style: { left: number; top: number; width: number };
}) {
  const frame = useCurrentFrame();
  const shown = pop(frame, 0, 18);
  const closer = glide(frame, near.from, near.to);
  const angle = mix(tilt[0], tilt[1], glide(frame, 0, near.to));
  return (
    <div style={{ position: 'absolute', perspective: 2400, ...style, height: style.width / ratio }}>
      <div
        style={{
          width: '100%',
          height: '100%',
          overflow: 'hidden',
          borderRadius: 22,
          border: '1px solid #2a2a2a',
          boxShadow: '0 60px 140px rgba(0,0,0,0.7)',
          opacity: Math.min(1, shown * 1.4),
          transform: `translateY(${(1 - shown) * 260}px) rotateY(${angle}deg) rotateX(${angle * -0.35}deg)`,
        }}
      >
        <Img
          src={staticFile(src)}
          style={{
            width: '100%',
            transformOrigin: `${near.at[0]}% ${near.at[1]}%`,
            transform: `scale(${mix(1, near.scale, closer)})`,
          }}
        />
      </div>
    </div>
  );
}

function Overview() {
  return (
    <AbsoluteFill>
      <div style={{ position: 'absolute', left: 110, top: 330, width: 640 }}>
        <Caption
          title={'Every token.\nEvery tool.'}
          text="Tokens, cost, and models for Claude Code, Codex, and more. Read from the logs already on your computer."
          at={8}
        />
      </div>
      <Screen
        src="app.png"
        ratio={2480 / 1720}
        tilt={[-26, -9]}
        near={{ at: [8, 36], scale: 1.55, from: 66, to: 112 }}
        style={{ left: 800, top: 110, width: 1240 }}
      />
    </AbsoluteFill>
  );
}

function Limits() {
  return (
    <AbsoluteFill>
      <Screen
        src="limits.png"
        ratio={2480 / 1720}
        tilt={[24, 8]}
        near={{ at: [-17, 38], scale: 1.6, from: 34, to: 76 }}
        style={{ left: -110, top: 110, width: 1180 }}
      />
      <div style={{ position: 'absolute', left: 1150, top: 330, width: 680 }}>
        <Caption
          title={'See the limit\nbefore it hits.'}
          text="Tokki warns you when your pace will not last until the reset."
          at={6}
        />
      </div>
    </AbsoluteFill>
  );
}

const WEEKS = 53;

/** Acak yang selalu sama, supaya setiap gambar videonya sepakat. */
const chance = (seed: number) => {
  const value = Math.sin(seed * 127.1 + 311.7) * 43758.5453;
  return value - Math.floor(value);
};

function Year() {
  const frame = useCurrentFrame();
  const days = Math.round(238 * glide(frame, 10, 72));
  return (
    <AbsoluteFill style={{ alignItems: 'center', justifyContent: 'center', gap: 70 }}>
      <div
        style={{ width: 1696, display: 'flex', justifyContent: 'space-between', alignItems: 'end' }}
      >
        <Caption
          title="Your year at a glance."
          text="Busy weeks, quiet weekends, and your longest streak."
          at={2}
        />
        <p style={{ margin: 0, textAlign: 'right', fontSize: 34, color: MUTED }}>
          <strong
            style={{
              display: 'block',
              fontSize: 150,
              lineHeight: 1,
              letterSpacing: '-0.04em',
              color: INK,
              fontVariantNumeric: 'tabular-nums',
            }}
          >
            {days}
          </strong>
          active days
        </p>
      </div>
      <div
        style={{
          display: 'grid',
          gridAutoFlow: 'column',
          gridTemplateRows: 'repeat(7, 26px)',
          gridAutoColumns: 26,
          gap: 6,
        }}
      >
        {Array.from({ length: WEEKS * 7 }, (_, index) => {
          const [week, day] = [Math.floor(index / 7), index % 7];
          const quiet = chance(index) < (day > 4 ? 0.62 : 0.14) || week < 3;
          const strength = quiet ? 0 : 0.25 + 0.75 * chance(index + 900) * (0.45 + week / 96);
          // Gelombangnya menyapu dari kiri atas ke kanan bawah.
          const shown = pop(frame, 6 + week * 0.9 + day * 1.4, 12);
          return (
            <span
              key={index}
              style={{
                borderRadius: 6,
                background: quiet
                  ? '#1b1b1b'
                  : `color-mix(in oklab, #6aa5ff ${strength * 100}%, #161616)`,
                transform: `scale(${shown})`,
              }}
            />
          );
        })}
      </div>
    </AbsoluteFill>
  );
}

const CAST = [
  { file: 'boss', name: 'Don', says: 'Everything is under control. Naturally.' },
  { file: 'cool', name: 'Kage', says: 'Busy?' },
  { file: 'cute', name: 'Mochi', says: 'You are doing great today!' },
  { file: 'meme', name: 'Oyen', says: 'What are you even doing?' },
  { file: 'rabbit', name: 'Kiko', says: 'Um... are you busy?' },
];
const EACH = 14;

function Cast() {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill style={{ background: '#f4f1ec', color: '#171717' }}>
      <div style={{ position: 'absolute', left: 0, right: 0, top: 96, textAlign: 'center' }}>
        <h2 style={{ margin: 0, fontSize: 88, fontWeight: 650, letterSpacing: '-0.03em' }}>
          <Rising text="And company while you work." at={2} step={1} />
        </h2>
      </div>
      {CAST.map(({ file, name, says }, index) => {
        const at = 14 + index * EACH;
        const speaks = pop(frame, at + 40, 14);
        const drop = Math.min(1, Math.max(0, (frame - at) / 13.5)) ** 2;
        return (
          <div
            key={file}
            style={{ position: 'absolute', left: 60 + index * 360, top: 0, width: 360 }}
          >
            {frame >= at && (
              <Actor
                name={file}
                at={at}
                style={{ position: 'absolute', left: -10, top: 440 - (1 - drop) * 900, width: 380 }}
              />
            )}
            <div
              style={{
                position: 'absolute',
                left: 20,
                right: 20,
                bottom: -430,
                display: 'flex',
                justifyContent: 'center',
              }}
            >
              <p
                style={{
                  margin: 0,
                  padding: '18px 24px',
                  borderRadius: 24,
                  background: '#ffffff',
                  boxShadow: '0 10px 34px rgba(40,30,20,0.16)',
                  fontSize: 26,
                  lineHeight: 1.3,
                  textAlign: 'center',
                  transformOrigin: '50% 100%',
                  transform: `scale(${speaks})`,
                }}
              >
                {says}
              </p>
            </div>
            <p
              style={{
                position: 'absolute',
                top: 936,
                width: '100%',
                margin: 0,
                textAlign: 'center',
                fontSize: 40,
                fontWeight: 600,
                opacity: glide(frame, at + 18, at + 32),
              }}
            >
              {name}
            </p>
          </div>
        );
      })}
    </AbsoluteFill>
  );
}

function Ending() {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill style={{ background: GROUND, alignItems: 'center', justifyContent: 'center' }}>
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 44,
          fontSize: 210,
          fontWeight: 650,
          letterSpacing: '-0.04em',
          lineHeight: 1,
        }}
      >
        <Rabbit size={240} />
        <Rising text="Tokki" at={8} step={2} />
      </div>
      <div
        style={{
          width: 620 * glide(frame, 20, 46),
          height: 6,
          margin: '52px 0 40px',
          borderRadius: 3,
          background: ORANGE,
        }}
      />
      <p style={{ margin: 0, fontSize: 46, opacity: glide(frame, 26, 44) }}>
        Free and open source for Windows, macOS, and Linux
      </p>
      <p
        style={{
          margin: '18px 0 0',
          fontSize: 36,
          color: MUTED,
          opacity: interpolate(frame, [36, 54], [0, 1], {
            extrapolateLeft: 'clamp',
            extrapolateRight: 'clamp',
          }),
        }}
      >
        github.com/revanapriyandi/tokki
      </p>
    </AbsoluteFill>
  );
}
