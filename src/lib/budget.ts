/** Hari yang tersisa bulan ini, termasuk hari ini. */
export function daysLeft(time: number) {
  const now = new Date(time);
  const last = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();
  return last - now.getDate() + 1;
}

export const budgetColor = (spent: number, forecast: number, budget: number) =>
  spent >= budget ? 'bad' : forecast > budget ? 'warn' : 'good';

export type ProjectBudget = { path: string; budget: number; spent: number; forecast: number };

/** Yang paling dekat ke batasnya di urutan pertama. */
export function projectBudgets(
  budgets: Record<string, number>,
  costs: [string, number][],
  time: number,
): ProjectBudget[] {
  const spentOn = new Map(costs);
  return Object.entries(budgets)
    .map(([path, budget]) => {
      const spent = spentOn.get(path) ?? 0;
      return { path, budget, spent, forecast: monthForecast(spent, null, time) };
    })
    .toSorted((a, b) => b.spent / b.budget - a.spent / a.budget);
}

/** Perkiraan biaya sampai akhir bulan, dari pemakaian bulan ini. */
export function monthForecast(spent: number, learned: number | null, time: number) {
  const now = new Date(time);
  const start = new Date(now.getFullYear(), now.getMonth(), 1).getTime();
  const end = new Date(now.getFullYear(), now.getMonth() + 1, 1).getTime();
  // Garis lurus hanya dipakai selama riwayatnya belum cukup untuk dipelajari.
  const straight = spent / Math.max((time - start) / (end - start), 1 / 31);
  return Math.max(spent, learned ?? straight);
}
