import clsx from 'clsx';

const FILES = import.meta.glob<string>('@/assets/logos/*.svg', {
  eager: true,
  query: '?url',
  import: 'default',
});
const BY_NAME = new Map(
  Object.entries(FILES).map(([path, url]) => [path.split('/').at(-1)!.slice(0, -4), url]),
);
const SAME: Record<string, string> = {
  anthropic: 'claude',
  claudecode: 'claude',
  claudecoderouter: 'claude',
  github: 'copilot',
  githubcopilotcli: 'copilot',
  antigravitytools: 'antigravity',
  codexswitcher: 'codex',
  'kimi-code': 'moonshot',
};

/** Logo sebuah alat, penyedia, atau nama aplikasi. Sepadan dengan `logos.rs`. */
export function Logo({ name, className }: { name: string; className?: string }) {
  const plain = name.replace(/-api$/, '').toLowerCase().replaceAll(' ', '');
  const url = BY_NAME.get(SAME[plain] ?? plain);
  if (!url) return null;
  return (
    <span
      aria-hidden
      className={clsx('inline-block size-5.5 shrink-0 bg-current', className)}
      style={{ mask: `url("${url}") center / contain no-repeat` }}
    />
  );
}
