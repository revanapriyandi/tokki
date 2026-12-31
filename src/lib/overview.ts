import type { Group, Summary, Totals } from './types';

/** Alat setelah ini digabung, supaya tiap bagian tetap terbaca. */
const MOST = 4;
/** Rentang yang lebih panjang dari ini digabung per minggu, supaya batangnya tetap bisa disorot. */
const MOST_DAYS = 60;

export type Project = Pick<Group, 'name' | 'tool' | 'tokens'>;
/** `tool` kosong untuk gabungan alat lain. Proyeknya urut dari yang terbesar. */
export type Slice = { tool: string | null; tokens: number; projects: Project[] };
/** Token tiap alat, urut seperti `summary.tools`. */
export type Bar = { start: number; tokens: number[] };

export const cacheRatio = ({
  input,
  cacheRead,
  cacheWrite,
}: Pick<Totals, 'input' | 'cacheRead' | 'cacheWrite'>) =>
  cacheRead / Math.max(1, input + cacheRead + cacheWrite);

export function slices(summary: Summary): Slice[] {
  const tools = summary.tools.filter((group) => group.tokens > 0);
  const alone = tools.length > MOST ? MOST - 1 : tools.length;
  const slice = (tool: string | null, among: typeof tools): Slice => ({
    tool,
    tokens: among.reduce((sum, group) => sum + group.tokens, 0),
    projects: summary.projects.filter((project) =>
      among.some((group) => group.tool === project.tool),
    ),
  });
  const rest = tools.slice(alone);
  return [
    ...tools.slice(0, alone).map((group) => slice(group.tool, [group])),
    ...(rest.length > 0 ? [slice(null, rest)] : []),
  ];
}

/** Minggu terakhir selalu berakhir hari ini. Yang mungkin kurang dari tujuh hari hanya minggu pertama. */
export function bars(summary: Summary): { bars: Bar[]; weekly: boolean } {
  const { buckets, tools } = summary;
  const weekly = buckets.length > MOST_DAYS;
  const size = weekly ? 7 : 1;
  const found: Bar[] = [];
  for (let end = buckets.length; end > 0; end -= size) {
    const days = buckets.slice(Math.max(0, end - size), end);
    found.unshift({
      start: days[0]!.start,
      tokens: tools.map(({ tool }) =>
        days.reduce((sum, day) => sum + (day.tools[tool]?.tokens ?? 0), 0),
      ),
    });
  }
  return { bars: found, weekly };
}
