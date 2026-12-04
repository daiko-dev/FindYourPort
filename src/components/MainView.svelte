<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { appState, getFilteredEntries, initStores, listeningCount } from '../lib/stores.svelte';
  import { killProcess, togglePin, allowlistExe, refreshPorts } from '../lib/ipc';
  import PortRow from './PortRow.svelte';
  import SecurityDrawer from './SecurityDrawer.svelte';
  import KillConfirmModal from './KillConfirmModal.svelte';

  let showSecurity = $state(false);
  let showKillConfirm = $state(false);
  let killTarget = $state<{ pid: number; startTime: number | null } | null>(null);
  let unsubs: { unsubscribePorts: () => void; unsubscribeConfig: () => void } | null = null;

  const filtered = $derived(getFilteredEntries());
  const listeningTotal = $derived(listeningCount());

  onMount(async () => {
    unsubs = await initStores();
  });

  onDestroy(() => {
    if (unsubs) {
      unsubs.unsubscribePorts();
      unsubs.unsubscribeConfig();
    }
  });

  async function refresh() {
    appState.loading = true;
    appState.error = null;
    try {
      appState.entries = await refreshPorts();
    } catch (err) {
      appState.error = err instanceof Error ? err.message : String(err);
    } finally {
      appState.loading = false;
    }
  }

  async function handleKill(pid: number, startTime: number | null) {
    const entry = appState.entries.find((e) => e.pid === pid);
    const elevated = entry?.is_elevated || false;

    try {
      await killProcess(pid, startTime, false, elevated);
      await refresh();
    } catch (err) {
      console.error('Kill failed:', err);
      killTarget = { pid, startTime };
      showKillConfirm = true;
    }
  }

  async function handlePin(protocol: string, localPort: number, processName: string) {
    try {
      await togglePin({ protocol, local_port: localPort, process_name: processName });
    } catch (err) {
      console.error('Pin failed:', err);
    }
  }

  async function handleAllowlist(exePath: string, trusted: boolean) {
    try {
      await allowlistExe(exePath, trusted);
      await refresh();
    } catch (err) {
      console.error('Allowlist failed:', err);
    }
  }

  async function confirmKill() {
    if (!killTarget) return;
    const { pid, startTime } = killTarget;
    showKillConfirm = false;
    killTarget = null;
    try {
      await killProcess(pid, startTime, true, true);
      await refresh();
    } catch (err) {
      console.error('Elevated kill failed:', err);
    }
  }
</script>

<div class="h-screen flex flex-col slate-bg slate-text">
  <header class="h-16 border-b slate-border flex items-center justify-between px-6 slate-surface z-10">
    <div class="flex items-center gap-3">
      <div class="w-8 h-8 border slate-border flex items-center justify-center text-xs font-bold text-accent">FYP</div>
      <h1 class="text-lg font-semibold tracking-tight">Find Your Port</h1>
    </div>
    <div class="flex items-center gap-4">
      <button class="primary" onclick={refresh}>Refresh</button>
      <button onclick={() => (showSecurity = true)}>Security Mode</button>
    </div>
  </header>

  <div class="flex-1 overflow-hidden flex flex-col">
    <div class="p-4 border-b slate-border flex flex-col gap-4 sm:flex-row sm:items-center">
      <div class="relative sm:w-96">
        <input
          type="search"
          placeholder="Search process, port, context…"
          bind:value={appState.filter}
          class="w-full slate-bg slate-border slate-text search-input"
        />
        <svg class="w-4 h-4 absolute left-3 top-3 text-slate-500" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" /></svg>
      </div>

      <div class="flex gap-2 sm:w-auto">
        <button
          class={`tab ${appState.tab === 'listen' ? 'tab-active' : ''}`}
          onclick={() => (appState.tab = 'listen')}
        >
          Listening
        </button>
        <button
          class={`tab ${appState.tab === 'established' ? 'tab-active' : ''}`}
          onclick={() => (appState.tab = 'established')}
        >
          Active
        </button>
        <button onclick={() => (appState.groupByApp = !appState.groupByApp)}>
          {appState.groupByApp ? 'Ungroup' : 'Group by App'}
        </button>
      </div>

      <div class="toolbar-meta">
        {filtered.length}
        {appState.tab === 'listen' ? 'listening' : 'active'} · {listeningTotal} listening total
      </div>
    </div>

    <div class="flex-1 overflow-auto">
      {#if appState.loading}
        <div class="loading-state">
          <svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" /></svg>
          <p>Scanning ports…</p>
        </div>
      {:else if appState.error}
        <div class="error-state">
          <svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v4m0 4h.01M10.29 3.86L1.82 18a2 2 0 001.71 3h16.94a2 2 0 001.71-3L13.71 3.86a2 2 0 00-3.42 0z" /></svg>
          <p>Could not load ports</p>
          <p class="error-detail">{appState.error}</p>
          <button class="primary mt-4" onclick={refresh}>Retry</button>
        </div>
      {:else if filtered.length === 0}
        <div class="empty-state">
          <svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2h12a2 2 0 002-2z" /><path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M12 13v4" /></svg>
          <p>No ports found</p>
          <p class="error-detail">
            {#if appState.filter.trim()}
              Nothing matches “{appState.filter.trim()}”.
            {:else if appState.tab === 'listen'}
              Nothing is listening right now.
            {:else}
              No active connections.
            {/if}
          </p>
        </div>
      {:else}
        <table>
          <thead>
            <tr>
              <th style="width: 56px"></th>
              <th style="width: auto">Process</th>
              <th style="width: 74px">Port</th>
              <th style="width: 58px">Proto</th>
              <th style="width: 96px">State</th>
              <th style="width: 150px">Address</th>
              <th style="width: 148px">Security</th>
              <th style="width: 116px" class="text-right">Action</th>
            </tr>
          </thead>
          <tbody>
            {#each filtered as entry, i (entry.id + '#' + i)}
              <PortRow
                {entry}
                onKill={handleKill}
                onPin={handlePin}
                onAllowlist={handleAllowlist}
              />
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </div>

  <SecurityDrawer {showSecurity} onclose={() => (showSecurity = false)} />

  <KillConfirmModal
    {showKillConfirm}
    {killTarget}
    onconfirm={confirmKill}
    oncancel={() => {
      showKillConfirm = false;
      killTarget = null;
    }}
  />
</div>
