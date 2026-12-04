import type { SocketEntry, AppConfig } from './types';
import { onPortsUpdated, onConfigUpdated } from './events';
import { getPorts, getConfig } from './ipc';

export interface PortState {
  entries: SocketEntry[];
  filter: string;
  tab: 'listen' | 'established';
  groupByApp: boolean;
  securityMode: boolean;
  config: AppConfig | null;
  loading: boolean;
  error: string | null;
}

export const appState = $state<PortState>({
  entries: [],
  filter: '',
  tab: 'listen',
  groupByApp: false,
  securityMode: true,
  config: null,
  loading: true,
  error: null,
});

export function isListening(entry: SocketEntry): boolean {
  return String(entry.state).toLowerCase() === 'listen';
}

export function getFilteredEntries(): SocketEntry[] {
  const needle = appState.filter.trim().toLowerCase();

  const result = appState.entries.filter((entry) => {
    if (appState.tab === 'listen' ? !isListening(entry) : isListening(entry)) return false;
    if (!needle) return true;
    return (
      entry.process_name.toLowerCase().includes(needle) ||
      entry.local_port.toString().includes(needle) ||
      entry.display_context.toLowerCase().includes(needle) ||
      (entry.exe_path ?? '').toLowerCase().includes(needle)
    );
  });

  const rank = (entry: SocketEntry) =>
    String(entry.state).toLowerCase() === 'established' ? 0 : 1;

  return result.sort((a, b) => {
    if (appState.groupByApp) {
      return a.process_name.localeCompare(b.process_name) || a.local_port - b.local_port;
    }
    if (appState.tab === 'established') {
      return rank(a) - rank(b) || a.local_port - b.local_port;
    }
    return a.local_port - b.local_port;
  });
}

export function listeningCount(): number {
  return appState.entries.filter(isListening).length;
}

function withTimeout<T>(promise: Promise<T>, ms: number, label: string): Promise<T> {
  return Promise.race([
    promise,
    new Promise<T>((_, reject) =>
      setTimeout(() => reject(new Error(`${label} timed out after ${ms}ms`)), ms),
    ),
  ]);
}

export async function initStores(): Promise<{
  unsubscribePorts: () => void;
  unsubscribeConfig: () => void;
}> {
  appState.loading = true;
  appState.error = null;

  try {
    const ports = await withTimeout(getPorts(), 15000, 'Port scan');
    appState.entries = ports;
    appState.loading = false;

    const config = await withTimeout(getConfig(), 5000, 'Config load');
    appState.config = config;
    appState.securityMode = config.security_mode_enabled;
  } catch (err) {
    appState.error = err instanceof Error ? err.message : String(err);
    appState.loading = false;
  }

  const unsubscribePorts = await onPortsUpdated((entries: SocketEntry[]) => {
    appState.entries = entries;
    appState.error = null;
  });

  const unsubscribeConfig = await onConfigUpdated((config: AppConfig) => {
    appState.config = config;
    appState.securityMode = config.security_mode_enabled;
  });

  return { unsubscribePorts, unsubscribeConfig };
}
