import type { SocketEntry, AppConfig } from './types';
import { onPortsUpdated, onConfigUpdated } from './events';
import { getPorts, getConfig } from './ipc';

export type SortKey = 'process' | 'port' | 'state';
export type SecurityFilter = 'all' | 'exposed' | 'flagged' | 'elevated';

export interface PortState {
  entries: SocketEntry[];
  filter: string;
  tab: 'listen' | 'established';
  groupByApp: boolean;
  securityMode: boolean;
  securityFilter: SecurityFilter;
  sortKey: SortKey;
  sortDir: 1 | -1;
  lastScan: number | null;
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
  securityFilter: 'all',
  sortKey: 'port',
  sortDir: 1,
  lastScan: null,
  config: null,
  loading: true,
  error: null,
});

export function isListening(entry: SocketEntry): boolean {
  return String(entry.state).toLowerCase() === 'listen';
}

export function toggleSort(key: SortKey): void {
  if (appState.sortKey === key) {
    appState.sortDir = appState.sortDir === 1 ? -1 : 1;
  } else {
    appState.sortKey = key;
    appState.sortDir = 1;
  }
}

export function setSecurityFilter(filter: SecurityFilter): void {
  appState.securityFilter = appState.securityFilter === filter ? 'all' : filter;
}

function matchesSecurityFilter(entry: SocketEntry): boolean {
  switch (appState.securityFilter) {
    case 'exposed':
      return entry.security_level === 'warning';
    case 'flagged':
      return entry.security_level === 'danger';
    case 'elevated':
      return entry.is_elevated;
    default:
      return true;
  }
}

export function getFilteredEntries(): SocketEntry[] {
  const needle = appState.filter.trim().toLowerCase();

  const result = appState.entries.filter((entry) => {
    if (appState.tab === 'listen' ? !isListening(entry) : isListening(entry)) return false;
    if (!matchesSecurityFilter(entry)) return false;
    if (!needle) return true;
    return (
      entry.process_name.toLowerCase().includes(needle) ||
      entry.local_port.toString().includes(needle) ||
      entry.display_context.toLowerCase().includes(needle) ||
      (entry.exe_path ?? '').toLowerCase().includes(needle) ||
      (entry.remote_addr ?? '').toLowerCase().includes(needle)
    );
  });

  const dir = appState.sortDir;

  return result.sort((a, b) => {
    if (appState.groupByApp) {
      const byApp = a.process_name.localeCompare(b.process_name);
      if (byApp !== 0) return byApp;
      return (a.local_port - b.local_port) * dir;
    }

    switch (appState.sortKey) {
      case 'process': {
        const byName = a.process_name.localeCompare(b.process_name);
        return (byName !== 0 ? byName : a.local_port - b.local_port) * dir;
      }
      case 'state': {
        const byState = String(a.state).localeCompare(String(b.state));
        return (byState !== 0 ? byState : a.local_port - b.local_port) * dir;
      }
      default:
        return (a.local_port - b.local_port) * dir;
    }
  });
}

export function listeningCount(): number {
  return appState.entries.filter(isListening).length;
}

export function activeCount(): number {
  return appState.entries.length - listeningCount();
}

export function securityCounts() {
  let exposed = 0;
  let flagged = 0;
  let elevated = 0;

  for (const entry of appState.entries) {
    if (appState.tab === 'listen' ? !isListening(entry) : isListening(entry)) continue;
    if (entry.security_level === 'warning') exposed += 1;
    if (entry.security_level === 'danger') flagged += 1;
    if (entry.is_elevated) elevated += 1;
  }

  return { exposed, flagged, elevated };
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
    appState.lastScan = Date.now();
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
    appState.lastScan = Date.now();
    appState.error = null;
  });

  const unsubscribeConfig = await onConfigUpdated((config: AppConfig) => {
    appState.config = config;
    appState.securityMode = config.security_mode_enabled;
  });

  return { unsubscribePorts, unsubscribeConfig };
}
