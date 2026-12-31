import { useEffect, useSyncExternalStore } from 'react';
import type { Settings } from '@/lib/types';

export function useTheme(
  theme: Settings['theme'] = 'system',
  language: Settings['language'] = 'id',
) {
  useEffect(() => {
    const system = matchMedia('(prefers-color-scheme: dark)');
    const apply = () => {
      const dark = theme === 'dark' || (theme === 'system' && system.matches);
      document.documentElement.dataset.theme = dark ? 'dark' : 'light';
    };
    apply();
    system.addEventListener('change', apply);
    return () => system.removeEventListener('change', apply);
  }, [theme]);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);
}

const system = () => matchMedia('(prefers-color-scheme: dark)');
const watchSystem = (notify: () => void) => {
  const query = system();
  query.addEventListener('change', notify);
  return () => query.removeEventListener('change', notify);
};

/** Tema yang sedang tampil, juga saat mengikuti sistem. */
export function useIsDark(theme: Settings['theme']) {
  const systemIsDark = useSyncExternalStore(watchSystem, () => system().matches);
  return theme === 'dark' || (theme === 'system' && systemIsDark);
}
