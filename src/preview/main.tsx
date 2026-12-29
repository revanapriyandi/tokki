import { StrictMode, useMemo } from 'react';
import { createRoot } from 'react-dom/client';
import { useSettingsStore, SettingsContext } from '@/hooks/useSettings';
import { useTheme } from '@/hooks/useTheme';
import { createText, TextContext } from '@/i18n';
import '@/styles.css';
import { Preview } from './Preview';

function Root() {
  const store = useSettingsStore();
  const { settings } = store;
  useTheme(settings?.theme, settings?.language);
  const text = useMemo(() => createText(settings?.language ?? 'id'), [settings?.language]);
  if (!settings) return null;
  return (
    <SettingsContext value={{ ...store, settings }}>
      <TextContext value={text}>
        <Preview />
      </TextContext>
    </SettingsContext>
  );
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Root />
  </StrictMode>,
);
