import { useCurrentFrame } from 'remotion';
import { GROUND, INK, ORANGE, glide, pop } from './style';

/** Kelinci dari ikon Tokki. Telinganya naik seperti dua batang pengukur, lalu wajahnya memantul masuk. */
export function Rabbit({ size, at = 0 }: { size: number; at?: number }) {
  const frame = useCurrentFrame();
  const face = pop(frame, at);
  const left = pop(frame, at + 7, 11);
  const right = pop(frame, at + 11, 11);
  const level = glide(frame, at + 16, at + 40);
  // Berkedip sekali setelah lengkap.
  const blink = Math.abs(frame - at - 48) < 3 ? 0.12 : 1;
  const ear = (x: number, high: number, color: string) => (
    <rect x={x} y={580 - high} width={140} height={high} rx={70} fill={color} />
  );
  return (
    <svg width={size} height={size} viewBox="230 130 564 760">
      {ear(322, 430 * left, INK)}
      {ear(562, 430 * right, '#4a4a4a')}
      <clipPath id={`telinga${at}`}>{ear(562, 430 * right, '#fff')}</clipPath>
      <rect
        x={562}
        y={580 - 220 * level}
        width={140}
        height={220 * level}
        fill={ORANGE}
        clipPath={`url(#telinga${at})`}
      />
      <g transform={`translate(512 670) scale(${face}) translate(-512 -670)`}>
        <rect x={252} y={470} width={520} height={400} rx={200} fill={INK} />
        {[412, 612].map((x) => (
          <ellipse key={x} cx={x} cy={660} rx={38} ry={38 * blink} fill={GROUND} />
        ))}
        <path
          d="M480 742h64l-32 36z"
          fill={ORANGE}
          stroke={ORANGE}
          strokeWidth={16}
          strokeLinejoin="round"
        />
      </g>
    </svg>
  );
}

/** Huruf demi huruf naik dari balik garisnya. */
export function Rising({ text, at, step = 2 }: { text: string; at: number; step?: number }) {
  const frame = useCurrentFrame();
  return (
    <span aria-label={text} style={{ display: 'inline-flex', whiteSpace: 'pre' }}>
      {[...text].map((letter, index) => {
        const shown = pop(frame, at + index * step, 15);
        return (
          <span
            key={index}
            style={{ overflow: 'hidden', padding: '0.12em 0', margin: '-0.12em 0' }}
          >
            <span
              style={{
                display: 'inline-block',
                transform: `translateY(${(1 - shown) * 115}%) rotate(${(1 - shown) * 9}deg)`,
              }}
            >
              {letter}
            </span>
          </span>
        );
      })}
    </span>
  );
}
