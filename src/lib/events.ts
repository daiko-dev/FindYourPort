import { listen } from '@tauri-apps/api/event';
import type { SocketEntry, AppConfig } from './types';

const inTauri = typeof window !== 'undefined' && '__TAURI_IPC__' in window;

export function onPortsUpdated(
  callback: (entries: SocketEntry[]) => void,
): Promise<() => void> {
  if (!inTauri) return Promise.resolve(() => {});
  return listen<SocketEntry[]>('ports-updated', (event) => {
    callback(event.payload);
  }).then((unlisten) => () => unlisten());
}

export function onConfigUpdated(
  callback: (config: AppConfig) => void,
): Promise<() => void> {
  if (!inTauri) return Promise.resolve(() => {});
  return listen<AppConfig>('config-updated', (event) => {
    callback(event.payload);
  }).then((unlisten) => () => unlisten());
}
