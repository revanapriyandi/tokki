import { useText } from '@/i18n';

/** Garis tipis di bawah bilah alat. Muncul setelah jeda singkat, jadi muatan yang cepat tidak berkedip. */
export function LoadingBar({ active }: { active: boolean }) {
  const { t } = useText();
  return (
    <div role="status" className="absolute inset-x-0 -bottom-px h-0.5 overflow-hidden">
      {active && (
        <>
          <span className="sr-only">{t('app.loading')}</span>
          <span aria-hidden className="loading-bar block h-full w-1/3 bg-focus" />
        </>
      )}
    </div>
  );
}

const Block = ({ className }: { className: string }) => (
  <span className={`block rounded-md bg-sunken motion-safe:animate-pulse ${className}`} />
);

/** Bentuk halaman pemakaian sebelum datanya datang. */
export function UsageSkeleton() {
  return (
    <Placeholder>
      <div className="grid grid-cols-[minmax(270px,1fr)_minmax(0,2.3fr)] gap-10">
        <div className="grid content-start gap-4">
          <Block className="h-14 w-48" />
          <Block className="h-4 w-60" />
          <Block className="mt-4 h-11" />
          <Block className="h-11" />
        </div>
        <Block className="h-80" />
      </div>
      <div className="grid grid-cols-5 gap-6">
        {Array.from({ length: 5 }, (_, index) => (
          <Block key={index} className="h-12" />
        ))}
      </div>
      <Block className="h-48" />
    </Placeholder>
  );
}

/** Bentuk daftar sebelum datanya datang. */
export function ListSkeleton({ rows = 6, title = true }: { rows?: number; title?: boolean }) {
  return (
    <Placeholder>
      {title && <Block className="h-8 w-72" />}
      <div className="grid gap-3">
        {Array.from({ length: rows }, (_, index) => (
          <Block key={index} className="h-12" />
        ))}
      </div>
    </Placeholder>
  );
}

function Placeholder({ children }: { children: React.ReactNode }) {
  const { t } = useText();
  return (
    <div role="status" aria-label={t('app.loading')} className="grid gap-8">
      {children}
    </div>
  );
}
