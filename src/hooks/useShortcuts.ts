import { useEffect } from 'react';

/** Pintasan satu tombol. Tidak aktif saat mengetik, saat dialog terbuka, atau bersama tombol pengubah. */
export function useShortcuts(actions: Record<string, () => void>) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement;
      const typing = target.closest('input, textarea, [role="listbox"], [role="dialog"]');
      if (typing || event.ctrlKey || event.altKey || event.metaKey || event.defaultPrevented)
        return;
      const action = actions[event.key];
      if (!action) return;
      event.preventDefault();
      action();
    };
    addEventListener('keydown', onKeyDown);
    return () => removeEventListener('keydown', onKeyDown);
  }, [actions]);
}
