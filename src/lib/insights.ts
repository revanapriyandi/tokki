import type { Summary } from './types';

export type Insight =
  | { kind: 'spike'; start: number; tokens: number; usual: number }
  | { kind: 'cache'; project: string; ratio: number; overall: number }
  | { kind: 'session'; project: string; share: number; tokens: number };

const SPIKE = 1.8;
const CACHE_GAP = 0.1;
const SESSION_SHARE = 0.15;
/** Proyek yang lebih kecil dari ini tidak cukup berpengaruh untuk disebut. */
const PROJECT_SHARE = 0.03;

const cacheRatio = ({
  input,
  cacheRead,
  cacheWrite,
}: {
  input: number;
  cacheRead: number;
  cacheWrite: number;
}) => cacheRead / Math.max(1, input + cacheRead + cacheWrite);

/** Hal yang menonjol di rentang ini. Daftarnya kosong bila tidak ada yang layak disebut. */
export function insights(summary: Summary): Insight[] {
  const found: Insight[] = [];
  const { totals } = summary;
  if (totals.tokens === 0) return found;

  if (!summary.hourly) {
    const days = summary.buckets
      .map(({ start, tools }) => ({
        start,
        tokens: Object.values(tools).reduce((sum, tool) => sum + tool.tokens, 0),
      }))
      .filter((day) => day.tokens > 0)
      .toSorted((a, b) => a.tokens - b.tokens);
    const top = days.at(-1);
    const usual = days[Math.floor((days.length - 1) / 2)]?.tokens ?? 0;
    if (top && days.length >= 4 && top.tokens >= usual * SPIKE) {
      found.push({ kind: 'spike', start: top.start, tokens: top.tokens, usual });
    }
  }

  const overall = cacheRatio(totals);
  const lowest = summary.projects
    .filter((project) => project.name && project.tokens >= totals.tokens * PROJECT_SHARE)
    .map((project) => ({ project: project.name, ratio: cacheRatio(project) }))
    .toSorted((a, b) => a.ratio - b.ratio)[0];
  if (lowest && overall - lowest.ratio >= CACHE_GAP)
    found.push({ kind: 'cache', ...lowest, overall });

  const session = summary.topSessions[0];
  if (session && summary.sessions >= 5 && session.tokens >= totals.tokens * SESSION_SHARE) {
    const share = session.tokens / totals.tokens;
    found.push({ kind: 'session', project: session.project, share, tokens: session.tokens });
  }
  return found;
}
