import {
  Ban,
  CircleCheck,
  CircleDashed,
  CircleOff,
  CloudOff,
  Hourglass,
  KeyRound,
  Unplug,
  UserPlus,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { AccountStatus } from '@/lib/types';

export type StatusGroup = 'ready' | 'attention' | 'idle';

type Look = { icon: LucideIcon; color: string; group: StatusGroup };

/** Setiap status punya ikon dan teks sendiri, jadi tidak bergantung pada warna. Urutannya dipakai di daftar akun. */
export const STATUS: Record<AccountStatus, Look> = {
  connected: { icon: CircleCheck, color: 'text-good', group: 'ready' },
  rateLimited: { icon: Hourglass, color: 'text-warn', group: 'attention' },
  rejected: { icon: Ban, color: 'text-bad', group: 'attention' },
  unreachable: { icon: CloudOff, color: 'text-warn', group: 'attention' },
  unreadable: { icon: CloudOff, color: 'text-warn', group: 'attention' },
  expired: { icon: KeyRound, color: 'text-warn', group: 'attention' },
  unchecked: { icon: CircleDashed, color: 'text-muted', group: 'idle' },
  pending: { icon: UserPlus, color: 'text-warn', group: 'attention' },
  declined: { icon: Unplug, color: 'text-muted', group: 'idle' },
  signedOut: { icon: CircleOff, color: 'text-muted', group: 'idle' },
  disabled: { icon: CircleOff, color: 'text-muted', group: 'idle' },
};
