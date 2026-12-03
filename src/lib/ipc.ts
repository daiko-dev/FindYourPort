import { invoke, listen } from '@tauri-apps/api/core';

export async function getPorts(): Promise<SocketEntry[]> {
  return invoke<SocketEntry[]>('get_ports');
}

export async function killProcess(
  pid: number,
  expectedStartTime: number | null,
  force: boolean,
  elevated: boolean,
): Promise<void> {
  return invoke('kill_process', { pid, expected_start_time: expectedStartTime, force, elevated });
}

export async function getProcessIcon(iconKey: string): Promise<string | null> {
  return invoke<string | null>('get_process_icon', { icon_key: iconKey });
}

export async function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>('get_config');
}

export async function togglePin(target: PinnedTarget): Promise<AppConfig> {
  return invoke<AppConfig>('toggle_pin', { target });
}

export async function allowlistExe(exePath: string, trusted: boolean): Promise<AppConfig> {
  return invoke<AppConfig>('allowlist_exe', { exe_path: exePath, trusted });
}

export async function openCompactMode(): Promise<void> {
  return invoke('open_compact_mode');
}

export async function closeCompactMode(): Promise<void> {
  return invoke('close_compact_mode');
}

export function onPortsUpdated(callback: (entries: SocketEntry[]) => void) {
  return listen<SocketEntry[]>('ports-updated', (event) => {
    callback(event.payload);
  });
}

export function onConfigUpdated(callback: (config: AppConfig) => void) {
  return listen<AppConfig>('config-updated', (event) => {
    callback(event.payload);
  });
}

import type { SocketEntry, AppConfig, PinnedTarget } from './types';
