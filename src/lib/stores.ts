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
}

export const state: PortState = {
  entries: [],
  filter: '',
  tab: 'listen',
  groupByApp: false,
  securityMode: true,
  config: null,
  loading: false,
};

export function getFilteredEntries(): SocketEntry[] {
  const { entries, filter, tab, groupByApp } = state;
  let result = entries.filter((e: SocketEntry) => {
    const matchTab = tab === 'listen' ? e.state === 'Listen' : e.state !== 'Listen';
    const matchFilter =
      !filter ||
      e.process_name.toLowerCase().includes(filter.toLowerCase()) ||
      e.local_port.toString().includes(filter) ||
      e.display_context.toLowerCase().includes(filter.toLowerCase());
    return matchTab && matchFilter;
  });

  if (groupByApp) {
    const byApp = new Map<string, SocketEntry[]>();
    for (const e of result) {
      const key = e.process_name;
      if (!byApp.has(key)) byApp.set(key, []);
      byApp.get(key)!.push(e);
    }
    return Array.from(byApp.values()).flat();
  }

  return result;
}

export async function initStores(): Promise<{ unsubscribePorts: () => void; unsubscribeConfig: () => void }> {
  state.loading = true;

  const config = await getConfig();
  state.config = config;
  state.securityMode = config.security_mode_enabled;

  const ports = await getPorts();
  state.entries = ports;
  state.loading = false;

  const unsubscribePorts = await onPortsUpdated((entries: SocketEntry[]) => {
    state.entries = entries;
  });

  const unsubscribeConfig = await onConfigUpdated((config: AppConfig) => {
    state.config = config;
    state.securityMode = config.security_mode_enabled;
  });

  return { unsubscribePorts, unsubscribeConfig };
}
