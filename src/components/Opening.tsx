import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import { useEffect, useState } from 'react';
import { useText } from '@/i18n';
import { api } from '@/lib/api';

const LASTS_MS = 2600;
const SPRING = { type: 'spring', stiffness: 170, damping: 14 } as const;

/** Pembukaan sekali untuk setiap versi. Di Windows, versi layar penuhnya ada di `src-tauri/src/native/stage`. */
export function Opening() {
  const [shown, setShown] = useState(false);
  const still = useReducedMotion() ?? false;

  useEffect(() => {
    if (still) return;
    let timer = 0;
    void api.takeOpening().then((isNew) => {
      if (!isNew) return;
      setShown(true);
      timer = window.setTimeout(() => setShown(false), LASTS_MS);
    });
    return () => clearTimeout(timer);
  }, [still]);

  useEffect(() => {
    if (!shown) return;
    const skip = () => setShown(false);
    addEventListener('keydown', skip);
    addEventListener('pointerdown', skip);
    return () => {
      removeEventListener('keydown', skip);
      removeEventListener('pointerdown', skip);
    };
  }, [shown]);

  return <AnimatePresence>{shown && <Curtain />}</AnimatePresence>;
}

function Curtain() {
  const { t } = useText();
  return (
    <motion.div
      aria-hidden
      className="fixed inset-0 z-50 grid place-content-center justify-items-center bg-[#0b0b0c] text-[#f2f2f2]"
      initial={{ clipPath: 'circle(0% at 50% 45%)' }}
      animate={{ clipPath: 'circle(80% at 50% 45%)' }}
      exit={{ clipPath: 'circle(0% at 50% 45%)' }}
      transition={{ duration: 0.65, ease: [0.22, 1, 0.36, 1] }}
    >
      <Rabbit />
      <p className="flex overflow-hidden text-[104px] leading-[1.2] font-[650] tracking-tight">
        {[...'Tokki'].map((letter, index) => (
          <motion.span
            key={index}
            initial={{ y: '110%', rotate: 9 }}
            animate={{ y: 0, rotate: 0 }}
            transition={{ ...SPRING, delay: 0.6 + index * 0.07 }}
          >
            {letter}
          </motion.span>
        ))}
      </p>
      <motion.p
        className="text-lg text-[#b4b4b8]"
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ delay: 1.05 }}
      >
        {t('stage.tagline')}
      </motion.p>
    </motion.div>
  );
}

/** Kelinci dari ikon Tokki. Telinganya naik seperti dua batang pengukur. */
function Rabbit() {
  const rise = (delay: number) => ({
    style: { originY: 1 },
    initial: { scaleY: 0 },
    animate: { scaleY: 1 },
    transition: { ...SPRING, delay },
  });
  return (
    <svg viewBox="230 130 564 760" className="h-48">
      <clipPath id="telinga-kanan">
        <rect x="562" y="150" width="140" height="430" rx="70" />
      </clipPath>
      <motion.rect x="322" y="150" width="140" height="430" rx="70" fill="#f2f2f2" {...rise(0.3)} />
      <motion.rect x="562" y="150" width="140" height="430" rx="70" fill="#4a4a4a" {...rise(0.4)} />
      <g clipPath="url(#telinga-kanan)">
        <motion.rect x="562" y="360" width="140" height="220" fill="#e76624" {...rise(0.85)} />
      </g>
      <motion.g
        style={{ originX: '50%', originY: '50%' }}
        initial={{ scale: 0 }}
        animate={{ scale: 1 }}
        transition={{ ...SPRING, delay: 0.12 }}
      >
        <rect x="252" y="470" width="520" height="400" rx="200" fill="#f2f2f2" />
        <circle cx="412" cy="660" r="38" fill="#111" />
        <circle cx="612" cy="660" r="38" fill="#111" />
        <path
          d="M480 742h64l-32 36z"
          fill="#e76624"
          stroke="#e76624"
          strokeWidth="16"
          strokeLinejoin="round"
        />
      </motion.g>
    </svg>
  );
}
