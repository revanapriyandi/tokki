import { invoke } from '@tauri-apps/api/core';
import type {
  Account,
  Connections,
  Filter,
  Progress,
  Settings,
  Summary,
  Destination,
  Forecasts,
  LiveTool,
  ModelPrice,
  SyncStatus,
} from './types';

export const api = {
  summary: (filter: Filter) => invoke<Summary>('usage_summary', { filter }),
  monthCost: () => invoke<number>('month_cost'),
  /** Perkiraan hari ini dan bulan ini, dipelajari dari pemakaian sebelumnya. */
  forecasts: () => invoke<Forecasts>('forecasts'),
  /** Alat yang sedang bekerja menurut lognya. */
  liveTools: () => invoke<LiveTool[]>('live_tools'),
  /** Membuka jendela utama di tampilan tertentu. */
  openView: (destination: Destination) => invoke<void>('open_view', { destination }),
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
  mascotWalk: (distance: number) => invoke<boolean>('mascot_walk', { distance }),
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
