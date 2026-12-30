/** Bentuk data dari Rust. Ubah bersama struct yang sepadan di `src-tauri/src`. */

export type Totals = {
  tokens: number;
  input: number;
  cacheRead: number;
  cacheWrite: number;
  output: number;
  thinking: number;
  requests: number;
  cost: number;
  savings: number;
  unpricedTokens: number;
};

export type ToolGroup = Totals & { tool: string; sessions: number };
export type Group = Totals & { name: string; tool: string };
export type Bucket = { start: number; tools: Record<string, Totals> };

export type Session = Totals & { id: string; tool: string; project: string; startedAt: number };

export type Summary = {
  hourly: boolean;
  sessions: number;
  totals: Totals;
  previous: Totals;
  tools: ToolGroup[];
  buckets: Bucket[];
  models: Group[];
  projects: Group[];
  topSessions: Session[];
  /** Tujuh hari mulai Senin, masing-masing 24 jam. */
  activity: { tokens: number; cost: number }[][];
  projectOptions: string[];
};

export type Filter = {
  days: number;
  day: string | null;
  tool: string | null;
  project: string | null;
};

export type Limit = {
  window: string;
  minutes: number;
  used: number;
  resetsAt: number | null;
  observedAt: number;
  origin: 'api' | 'log' | 'cache';
};

/** Waktu dan persentase terpakai. */
export type Point = [number, number];

export type AccountStatus =
  | 'connected'
  | 'rateLimited'
  | 'rejected'
  | 'unreachable'
  | 'unreadable'
  | 'expired'
  | 'signedOut'
  | 'disabled'
  | 'unchecked'
  | 'pending'
  | 'declined';

export type Origin = 'detected' | 'login' | 'file' | 'key' | 'github';

export type Account = {
  id: string;
  tool: string;
  email: string;
  plan: string | null;
  source: string;
  origin: Origin;
  /** `null` berarti belum pernah dikonfirmasi pengguna. */
  allowed: boolean | null;
  active: boolean;
  autoCheck: boolean;
  checkable: boolean;
  /** Bisa dijadikan akun yang dipakai alatnya. */
  switchable: boolean;
  status: AccountStatus;
  checkedAt: number | null;
  nextAt: number | null;
  expiresAt: number | null;
  limits: Limit[];
  history: Record<string, Point[]>;
};

export type Tool = {
  name: string;
  installed: boolean;
  location: string;
  lastUsed: number | null;
  tracked: boolean;
  /** Namanya di `disabledSources`. */
  key: string;
};

export type Server = { name: string; port: number; online: boolean };
export type Connections = { tools: Tool[]; servers: Server[]; metered: boolean };

export type Progress = {
  scanning: boolean;
  doneBytes: number;
  totalBytes: number;
  finishedAt: number | null;
};

export type Price = {
  input: number;
  output: number;
  cacheRead: number;
  cacheWrite5m: number;
  cacheWrite1h: number;
  /** Tarif untuk prompt yang lebih panjang dari `above`. */
  long?: { above: number; input: number; output: number };
};

export type ModelPrice = {
  model: string;
  /** Alat yang memakainya. Kosong bila belum pernah dipakai. */
  tools: string[];
  official: Price | null;
  totals: Totals;
};

export type Settings = {
  language: 'id' | 'en';
  theme: 'system' | 'light' | 'dark';
  hideEmails: boolean;
  autoCheck: boolean;
  intervalMinutes: number;
  gapSeconds: number;
  pauseOnMetered: boolean;
  notify: boolean;
  notifyResets: boolean;
  notifyBudget: boolean;
  warnPercent: number;
  criticalPercent: number;
  monthlyBudget: number | null;
  closeToTray: boolean;
  checkUpdates: boolean;
  notifyUpdates: boolean;
  /** Hanya berlaku di Windows. */
  autoUpdate: boolean;
  scanSeconds: number;
  disabledSources: string[];
  updatePrices: boolean;
  taskbar: boolean;
  taskbarShows: 'tokens' | 'cost';
  /** Besar tampilan, 1 berarti ukuran biasa. */
  zoom: number;
  reduceMotion: boolean;
  mascot: 'always' | 'off' | 'minimized' | 'hidden';
  mascotKind: 'boss' | 'cool' | 'cute' | 'meme' | 'rabbit' | 'image';
  mascotCoat: 'black' | 'white' | 'gray' | 'orange';
  mascotSize: 'small' | 'medium' | 'large';
  mascotWalk: boolean;
  /** Kosong berarti semua akun yang sedang dipakai. */
  mascotAccount: string;
  prices: Record<string, Price>;
};

export type Measure = 'tokens' | 'cost';

export type LiveTool = { tool: string; lastUsed: number; model: string; project: string };

export type Destination = {
  view: 'tokens' | 'cost' | 'limits' | 'connections' | 'settings';
  tool: string | null;
  day: string | null;
};

export type SyncStatus = {
  sources: {
    tool: string;
    location: string;
    present: boolean;
    enabled: boolean;
    requests: number;
    lastUsed: number | null;
  }[];
  databaseBytes: number;
  pricesUpdatedAt: number | null;
  accountsCheckedAt: number | null;
};

export type Forecast = { low: number; expected: number; high: number };

export type Forecasts = {
  /** `null` selama riwayatnya belum cukup untuk belajar. */
  tokensToday: Forecast | null;
  costToday: Forecast | null;
  costMonth: number | null;
};
