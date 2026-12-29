import { expect, it } from 'vitest';
import type { Account, Point } from '@/lib/types';
import { feeling, followed } from './emotion';

const HOUR = 3_600_000;
const account = (used: number, extra: Partial<Account> = {}, points: Point[] = []): Account => ({
  id: 'a',
  tool: 'claude',
  email: 'a@contoh.id',
  plan: null,
  source: 'Claude Code',
  origin: 'detected',
  allowed: true,
  active: true,
  autoCheck: true,
  checkable: true,
  switchable: false,
  status: 'connected',
  checkedAt: 0,
  nextAt: null,
  expiresAt: null,
  limits: [
    { window: 'five_hour', minutes: 300, used, resetsAt: HOUR, observedAt: 0, origin: 'api' },
  ],
  history: { five_hour: points },
  ...extra,
});
const levels = { warnPercent: 75, criticalPercent: 90 };
const emotion = (one: Account, idle = false) => feeling([one], levels, idle, 0).emotion;

it('mengikuti keadaan akun', () => {
  expect(emotion(account(10))).toBe('calm');
  expect(emotion(account(10), true)).toBe('sleep');
  expect(emotion(account(76), true)).toBe('worried');
  expect(emotion(account(95))).toBe('panic');
  expect(emotion(account(100))).toBe('sad');
  expect(
    emotion(
      account(2, {}, [
        [-HOUR, 90],
        [-60_000, 2],
      ]),
    ),
  ).toBe('happy');
  expect(emotion(account(10, { status: 'expired' }))).toBe('angry');
  expect(emotion(account(10, { status: 'unreachable' }))).toBe('dizzy');
});

it('mengikuti akun pilihan, dan kembali ke akun aktif bila pilihannya hilang', () => {
  const other = account(1, { id: 'b', active: false });
  const hidden = account(1, { id: 'c', allowed: false });
  const all = [account(1), other, hidden];
  const ids = (chosen: string) => followed(all, chosen).map((one) => one.id);
  expect([ids('b'), ids(''), ids('c')]).toEqual([['b'], ['a'], ['a']]);
});
