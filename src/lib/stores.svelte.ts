import { derive } from 'svelte/reactivity';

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

export const filteredEntries = derive(() => {
  const { entries, filter, tab, groupByApp } = state;
  let result = entries.filter((e) => {
    const matchTab = tab === 'listen' ? e.state === 'Listen' : e.state !== 'Listen';
    const matchFilter = !filter ||
      e.process_name.toLowerCase().includes(filter.toLowerCase()) ||
      e.local_port.toString().includes(filter) ||
      e.display_context.toLowerCase().includes(filter.toLowerCase());
    return matchTab && matchFilter;
  });

  if (groupByApp) {
    const byApp = new Map<string, typeof result[]>();
    for (const e of result) {
      const key = e.process_name;
      if (!byApp.has(key)) byApp.set(key, []);
      byApp.get(key)!.push(e);
    }
    return Array.from(byApp.entries()).flatMap(([_, rows]) => rows);
  }

  return result;
});