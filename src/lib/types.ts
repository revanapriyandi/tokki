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

/** Satu sesi di garis waktu. `spans` berisi awal dan akhir setiap potongan kerjanya. */
export type Track = {
  id: string;
  tool: string;
  project: string;
  tokens: number;
  /** Model yang dipakai beserta tokennya, terbanyak dulu. */
  models: [string, number][];
  spans: [number, number][];
};

export type Timeline = {
  start: number;
  end: number;
  /** Semua sesi, termasuk yang tidak ada di `tracks`. */
  sessions: number;
  /** Sesi terbanyak yang bekerja pada saat yang sama. */
  peak: number;
  tracks: Track[];
};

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
  modelOptions: string[];
  timeline: Timeline;
};

export type Filter = {
  days: number;
  day: string | null;
  tool: string | null;
  project: string | null;
  model: string | null;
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
  notifyContext: boolean;
  notifyWeekly: boolean;
  notifyFinished: boolean;
  warnPercent: number;
  criticalPercent: number;
  monthlyBudget: number | null;
  /** Batas biaya bulanan menurut folder proyeknya. */
  projectBudgets: Record<string, number>;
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
  mascotDesk: boolean;
  mascotTalks: boolean;
  /** Yang menjawab obrolan, lewat CLI resminya. */
  mascotAi: 'off' | 'claude' | 'codex';
  /** Kosong berarti semua akun yang sedang dipakai. */
  mascotAccount: string;
  prices: Record<string, Price>;
};

export type Calendar = {
  /** Mulai hari Senin dan berakhir hari ini. */
  days: { start: number; tokens: number; cost: number }[];
  active: number;
  streak: number;
  longest: number;
  /** Letak hari tersibuk di `days`. */
  busiest: number | null;
};

export type Measure = 'tokens' | 'cost';

export type LiveTool = { tool: string; lastUsed: number; model: string; project: string };

export type Destination = {
  view: 'overview' | 'tokens' | 'cost' | 'limits' | 'connections' | 'context' | 'settings';
  tool: string | null;
  day: string | null;
};

export type SessionContext = {
  id: string;
  tool: string;
  model: string;
  project: string;
  lastUsed: number;
  tokens: number;
  /** `null` bila batas modelnya tidak dikenal. */
  window: number | null;
};

/** Biaya pemakaian yang sama dengan harga model lain, termurah dulu. */
export type Comparison = {
  actual: number;
  candidates: { model: string; used: boolean; cost: number }[];
};

export type SessionPoint = { at: number; tokens: number; compacted: boolean };

export type SessionDetail = {
  id: string;
  tool: string;
  project: string;
  startedAt: number;
  endedAt: number;
  /** Lama bekerja tanpa jeda panjang. */
  activeMs: number;
  totals: Totals;
  models: Group[];
  points: SessionPoint[];
  compactions: number;
  window: number | null;
};

export type MemoryFile = {
  path: string;
  name: string;
  /** Kosong bila dipakai beberapa alat. */
  tool: string;
  /** Kosong bila berlaku untuk semua proyek. */
  project: string;
  /** Ditulis alatnya sendiri, bukan instruksi yang dibaca di awal sesi. */
  isMemory: boolean;
  tokens: number;
  modified: number;
  /** Hal yang membuatnya perlu dirapikan. */
  issues: ('large' | 'copy' | 'stale')[];
};

/** Berkas yang isinya memuat kata yang dicari, beserta cuplikannya. */
export type MemoryHit = { path: string; text: string };

export type ContextReport = { sessions: SessionContext[]; files: MemoryFile[] };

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
