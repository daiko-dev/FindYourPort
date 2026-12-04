<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { state, getFilteredEntries, initStores } from '../lib/stores';
  import { killProcess, togglePin, allowlistExe, refreshPorts } from '../lib/ipc';
  import PortRow from './PortRow.svelte';
  import SecurityDrawer from './SecurityDrawer.svelte';
  import KillConfirmModal from './KillConfirmModal.svelte';

  let showSecurity = false;
  let showKillConfirm = false;
  let killTarget: { pid: number; startTime: number | null } | null = null;
  let unsubs: { unsubscribePorts: () => void; unsubscribeConfig: () => void } | null = null;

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
    state.loading = true;
    const ports = await refreshPorts();
    state.entries = ports;
    state.loading = false;
  }

  async function handleKill(pid: number, startTime: number | null) {
    const entry = state.entries.find((e: any) => e.pid === pid);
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
</script>

<div class="h-screen flex flex-col slate-bg slate-text">
  <header class="h-16 border-b slate-border flex items-center justify-between px-6 slate-surface z-10">
    <div class="flex items-center gap-3">
      <div class="w-8 h-8 slate-border flex items-center justify-center text-xs font-bold text-accent">FYP</div>
      <h1 class="text-lg font-semibold tracking-tight">Find Your Port</h1>
    </div>
    <div class="flex items-center gap-4">
      <button
        class="primary"
        onclick={refresh}
      >
        Refresh
      </button>
      <button
        onclick={() => (showSecurity = true)}
      >
        Security Mode
      </button>
    </div>
  </header>

  <div class="flex-1 overflow-hidden flex flex-col">
    <div class="p-4 border-b slate-border flex flex-col gap-4 sm:flex-row sm:items-center">
      <div class="relative sm:w-96">
        <input
          type="search"
          placeholder="Search process, port, context…"
          bind:value={state.filter}
          class="w-full slate-bg slate-border slate-text"
        />
        <svg class="w-4 h-4 absolute left-3 top-3 text-slate-500" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" /></svg>
      </div>

      <div class="flex gap-2 sm:w-auto">
        <button
          class={`primary ${state.tab === 'listen' ? '' : 'opacity-50'}`}
          onclick={() => (state.tab = 'listen')}
        >
          Listening
        </button>
        <button
          class={`primary ${state.tab === 'established' ? '' : 'opacity-50'}`}
          onclick={() => (state.tab = 'established')}
        >
          Active
        </button>
        <button
          onclick={() => (state.groupByApp = !state.groupByApp)}
        >
          {state.groupByApp ? 'Ungroup' : 'Group by App'}
        </button>
      </div>
    </div>

    <div class="flex-1 overflow-auto p-4">
      {#if state.loading}
        <div class="loading-state">
          <svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" /></svg>
          <p>Scanning ports…</p>
        </div>
      {:else if getFilteredEntries().length === 0}
        <div class="empty-state">
          <svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2h12a2 2 0 002-2z" /><path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M12 13v4" /></svg>
          <p>No ports found</p>
        </div>
      {:else}
        <table>
          <thead>
            <tr>
              <th class="icon-cell">Icon</th>
              <th class="w-48">Process</th>
              <th class="port-cell">Port</th>
              <th class="state-cell">State</th>
              <th class="context-cell">Context</th>
              <th class="security-cell">Security</th>
              <th class="text-right">Action</th>
            </tr>
          </thead>
          <tbody>
            {#each getFilteredEntries() as entry (entry.id)}
              <PortRow
                {entry}
                onKill={(pid, startTime) => handleKill(pid, startTime)}
                onPin={(protocol, localPort, processName) => handlePin(protocol, localPort, processName)}
              />
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </div>

  {#if showSecurity}
    <SecurityDrawer {showSecurity} on:close={() => (showSecurity = false)} />
  {/if}

  {#if showKillConfirm && killTarget}
    <KillConfirmModal
      {showKillConfirm}
      {killTarget}
      on:confirm={async () => {
        if (killTarget) {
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
      }}
      on:cancel={() => {
        showKillConfirm = false;
        killTarget = null;
      }}
    />
  {/if}
</div>
