import { useEffect, useState } from 'react';

/** Jam yang bergerak tiap 30 detik, agar "5 menit lagi" tidak basi. */
export function useNow() {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 30_000);
    return () => clearInterval(timer);
  }, []);
  return now;
}
