import { invoke } from '@tauri-apps/api/core';
import type {
  Account,
  Calendar,
  Connections,
  Comparison,
  ContextReport,
  Filter,
  Progress,
  Settings,
  Summary,
  Destination,
  Forecasts,
  LiveTool,
  MemoryHit,
  ModelPrice,
  SessionContext,
  SessionDetail,
  SyncStatus,
  Level,
  Recap,
  Replay,
  Talk,
} from './types';

export const api = {
  summary: (filter: Filter) => invoke<Summary>('usage_summary', { filter }),
  /** Biaya bulan ini tiap proyek, termahal dulu. */
  projectCosts: () => invoke<[string, number][]>('project_costs'),
  compareModels: (filter: Filter) => invoke<Comparison>('compare_models', { filter }),
  sessionDetail: (id: string, tool: string) =>
    invoke<SessionDetail>('session_detail', { id, tool }),
  monthCost: () => invoke<number>('month_cost'),
  /** Perkiraan hari ini dan bulan ini, dipelajari dari pemakaian sebelumnya. */
  forecasts: () => invoke<Forecasts>('forecasts'),
  /** Alat yang sedang bekerja menurut lognya. */
  liveTools: () => invoke<LiveTool[]>('live_tools'),
  contextReport: () => invoke<ContextReport>('context_report'),
  sessionContexts: () => invoke<SessionContext[]>('session_contexts'),
  searchMemory: (query: string) => invoke<MemoryHit[]>('search_memory', { query }),
  /** Minggu penuh `ago` minggu yang lalu, dibanding minggu sebelumnya. */
  weeklyReport: (ago: number) => invoke<Summary>('weekly_report', { ago }),
  /** Pemakaian per hari selama satu tahun. */
  usageCalendar: () => invoke<Calendar>('usage_calendar'),
  yearRecap: () => invoke<Recap | null>('year_recap'),
  usageReplay: (filter: Filter) => invoke<Replay>('usage_replay', { filter }),
  mascotLevel: () => invoke<Level>('mascot_level'),
  /** Aksesori yang sedang dipakai, dipisah spasi. */
  mascotGear: () => invoke<string>('mascot_gear'),
  /** Kota yang dikenal, dan lima waktu salat hari ini di kota pilihan. */
  prayerTimes: () => invoke<[string[], string[]]>('prayer_times'),
  /** Kalimat yang sudah lama tidak diucapkan. */
  mascotLine: (occasion: string) => invoke<string | null>('mascot_line', { occasion }),
  /** `null` bila sudah digantikan pencarian yang lebih baru. */
  searchTalks: (query: string) => invoke<Talk[] | null>('search_talks', { query }),
  /** PNG dalam base64 tanpa awalan `data:`. Disimpan di folder Downloads. */
  saveReport: (data: string) => invoke<void>('save_report', { data }),
  /** Hanya bagian awalnya bila berkasnya panjang. */
  readMemory: (path: string) =>
    invoke<{ text: string; truncated: boolean }>('read_memory', { path }),
  revealMemory: (path: string) => invoke<void>('reveal_memory', { path }),
  /** Membuka jendela utama di tampilan tertentu. */
  openView: (destination: Destination) => invoke<void>('open_view', { destination }),
  /** Benar sekali saja untuk setiap versi. */
  takeOpening: () => invoke<boolean>('take_opening'),
  takeDestination: () => invoke<Destination | null>('take_destination'),
  syncStatus: () => invoke<SyncStatus>('sync_status'),
  readEverythingAgain: () => invoke<void>('read_everything_again'),
  openDataFolder: () => invoke<void>('open_data_folder'),
  pricesUpdatedAt: () => invoke<number | null>('prices_updated_at'),
  /** Mengembalikan jumlah harga yang berubah. */
  refreshPrices: () => invoke<number>('refresh_prices'),
  priceList: () => invoke<ModelPrice[]>('price_list'),
  /** Letak berkasnya, atau `null` bila dibatalkan. */
  exportSettings: () => invoke<string | null>('export_settings'),
  importSettings: () => invoke<boolean>('import_settings'),
  availableUpdate: () => invoke<string | null>('available_update'),
  openRelease: () => invoke<void>('open_release'),
  showMain: () => invoke<void>('show_main'),
  /** Menyesuaikan tinggi jendela pratinjau, lalu menampilkannya. `true` bila terbuka ke atas. */
  previewFit: (height: number) => invoke<boolean>('preview_fit', { height }),
  previewClose: () => invoke<void>('preview_close'),
  mascotReady: () => invoke<void>('mascot_ready'),
  mascotOpen: (open: boolean) => invoke<void>('mascot_open', { open }),
  mascotDrag: () => invoke<void>('mascot_drag'),
  mascotMoved: () => invoke<void>('mascot_moved'),
  /** `false` bila tepi layar terlalu dekat. */
  mascotWalk: (distance: number, speed: number) =>
    invoke<boolean>('mascot_walk', { distance, speed }),
  /** Jatuh ke tepi bawah layar. Selesai saat mendarat. */
  mascotFall: () => invoke<void>('mascot_fall'),
  /** Jawaban AI, atau kode kesalahan seperti `aiRefused`. */
  mascotAsk: (message: string) => invoke<string>('mascot_ask', { message }),
  mascotStop: () => invoke<void>('mascot_stop'),
  mascotDismiss: () => invoke<void>('mascot_dismiss'),
  mascotLook: () => invoke<[number, number] | null>('mascot_look'),
  mascotImage: () => invoke<string | null>('mascot_image'),
  /** PNG dalam base64 tanpa awalan `data:`. */
  saveMascotImage: (data: string) => invoke<void>('save_mascot_image', { data }),
  exportCsv: (filter: Filter) => invoke<string>('export_csv', { filter }),
  accounts: () => invoke<Account[]>('list_accounts'),
  connections: () => invoke<Connections>('list_connections'),
  /** Tanpa `id`, semua akun masuk antrean cek. */
  check: (id: string | null) => invoke<void>('check_account', { id }),
  setAutoCheck: (id: string, enabled: boolean) => invoke<void>('set_auto_check', { id, enabled }),
  decide: (allowed: string[], declined: string[]) =>
    invoke<void>('decide_accounts', { allowed, declined }),
  /** Menunggu sampai login resmi di browser selesai atau dibatalkan. */
  connectLogin: (tool: string, id: string | null) => invoke<void>('connect_login', { tool, id }),
  /** Kode dari halaman login Claude bila browser tidak bisa kembali sendiri. */
  loginCode: (code: string) => invoke<void>('login_code', { code }),
  loginCancel: () => invoke<void>('login_cancel'),
  /** Menjadikan akun ini yang dipakai alatnya. */
  switchAccount: (id: string) => invoke<void>('switch_account', { id }),
  /** `false` bila pemilih berkas ditutup. */
  connectFile: (tool: string) => invoke<boolean>('connect_file', { tool }),
  connectKey: (tool: string, name: string, key: string, url: string | null) =>
    invoke<void>('connect_key', { tool, name, key, url }),
  /** Kode yang dimasukkan pengguna di GitHub. */
  githubCode: () => invoke<string>('github_code'),
  githubOpen: () => invoke<void>('github_open'),
  /** Menunggu sampai disetujui, ditolak, atau dibatalkan. */
  githubWait: () => invoke<void>('github_wait'),
  githubCancel: () => invoke<void>('github_cancel'),
  disconnect: (id: string) => invoke<void>('disconnect_account', { id }),
  /** Hilang dari daftar. Login di alat aslinya tidak disentuh. */
  mascotShow: () => invoke<void>('mascot_show'),
  mascotToggle: () => invoke<void>('mascot_toggle'),
  removeAccount: (id: string) => invoke<void>('remove_account', { id }),
  removedAccounts: () => invoke<number>('removed_accounts'),
  restoreAccounts: () => invoke<void>('restore_accounts'),
  rescan: () => invoke<void>('rescan'),
  progress: () => invoke<Progress>('scan_progress'),
  settings: () => invoke<Settings>('get_settings'),
  saveSettings: (settings: Settings) => invoke<Settings>('save_settings', { settings }),
  autostart: () => invoke<boolean>('get_autostart'),
  setAutostart: (enabled: boolean) => invoke<void>('set_autostart', { enabled }),
};
