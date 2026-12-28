import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import { api } from '@/lib/api';
import type { Progress } from '@/lib/types';

export function useProgress() {
  const [progress, setProgress] = useState<Progress | null>(null);
  useEffect(() => {
    void api.progress().then(setProgress);
    const subscription = listen<Progress>('scan-progress', (event) => setProgress(event.payload));
    return () => void subscription.then((stop) => stop());
  }, []);
  return progress;
}
