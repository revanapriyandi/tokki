import { getCurrentWindow } from '@tauri-apps/api/window';
import { Copy, Minus, Square, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useText } from '@/i18n';

const BUTTON = 'grid h-full w-11.5 place-items-center text-muted transition-colors hover:text-ink';

/** Tombol jendela untuk Windows. Di macOS dan Linux tombolnya disediakan sistem. */
export function WindowControls() {
  const { t } = useText();
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    const window = getCurrentWindow();
    const sync = () => void window.isMaximized().then(setMaximized);
    sync();
    const subscription = window.onResized(sync);
    return () => void subscription.then((stop) => stop());
  }, []);
  const window = getCurrentWindow();
  const Size = maximized ? Copy : Square;
  return (
    <div className="flex h-full">
      <button
        type="button"
        aria-label={t('window.minimize')}
        className={`${BUTTON} hover:bg-sunken`}
        onClick={() => void window.minimize()}
      >
        <Minus aria-hidden className="size-4" />
      </button>
      <button
        type="button"
        aria-label={t(maximized ? 'window.restore' : 'window.maximize')}
        className={`${BUTTON} hover:bg-sunken`}
        onClick={() => void window.toggleMaximize()}
      >
        <Size aria-hidden className={maximized ? 'size-3.5 -scale-x-100' : 'size-3.5'} />
      </button>
      <button
        type="button"
        aria-label={t('window.close')}
        className={`${BUTTON} hover:bg-[#c42b1c] hover:text-white`}
        onClick={() => void window.close()}
      >
        <X aria-hidden className="size-4.5" />
      </button>
    </div>
  );
}
