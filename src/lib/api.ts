import { invoke } from '@tauri-apps/api/core';
import type { Account, Connections, Filter, Progress, Settings, Summary } from './types';

export const api = {
  summary: (filter: Filter) => invoke<Summary>('usage_summary', { filter }),
  monthCost: () => invoke<number>('month_cost'),
  availableUpdate: () => invoke<string | null>('available_update'),
  openRelease: () => invoke<void>('open_release'),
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
  /** `false` bila pemilih berkas ditutup. */
  connectFile: (tool: string) => invoke<boolean>('connect_file', { tool }),
  connectKey: (tool: string, name: string, key: string) =>
    invoke<void>('connect_key', { tool, name, key }),
  disconnect: (id: string) => invoke<void>('disconnect_account', { id }),
  rescan: () => invoke<void>('rescan'),
  progress: () => invoke<Progress>('scan_progress'),
  settings: () => invoke<Settings>('get_settings'),
  saveSettings: (settings: Settings) => invoke<Settings>('save_settings', { settings }),
  autostart: () => invoke<boolean>('get_autostart'),
  setAutostart: (enabled: boolean) => invoke<void>('set_autostart', { enabled }),
};
