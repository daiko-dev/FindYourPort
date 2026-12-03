import { listen, UnsubscribeFn } from '@tauri-apps/api/core';
import type { SocketEntry, AppConfig } from './types';

/**
 * Listen for ports-updated events from the Tauri backend.
 * Emitted only on snapshot diff (added/removed/changed entries).
 */
export function onPortsUpdated(
  callback: (entries: SocketEntry[]) => void,
): Promise<UnsubscribeFn> {
  return listen<SocketEntry[]>('ports-updated', (event) => {
    callback(event.payload);
  });
}

/**
 * Listen for config-updated events from the Tauri backend.
 * Emitted when pinned targets or allowlist changes.
 */
export function onConfigUpdated(
  callback: (config: AppConfig) => void,
): Promise<UnsubscribeFn> {
  return listen<AppConfig>('config-updated', (event) => {
    callback(event.payload);
  });
}
