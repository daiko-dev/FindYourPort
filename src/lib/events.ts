import type { SocketEntry, AppConfig } from './types';

/**
 * Listen for ports-updated events from the Tauri backend.
 */
export function onPortsUpdated(
  callback: (entries: SocketEntry[]) => void,
): Promise<() => void> {
  return Promise.resolve(() => {});
}

/**
 * Listen for config-updated events from the Tauri backend.
 */
export function onConfigUpdated(
  callback: (config: AppConfig) => void,
): Promise<() => void> {
  return Promise.resolve(() => {});
}
