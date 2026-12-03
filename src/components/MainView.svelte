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
    // Determinar si necesita elevación basado en el proceso
    const entry = state.entries.find((e: any) => e.pid === pid);
    const elevated = entry?.is_elevated || false;

    try {
      await killProcess(pid, startTime, false, elevated);
      // Refrescar después de matar
      await refresh();
    } catch (err) {
      console.error('Kill failed:', err);
      // Si falla por acceso denegado, el usuario puede intentar con elevación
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

<div class="h-screen flex flex-col bg-[#0f172a] text-slate-200">
  <header class="h-16 border-b border-slate-800 flex items-center justify-between px-6 bg-[#0f172a]/80 backdrop-blur z-10">
    <div class="flex items-center gap-3">
      <div class="w-8 h-8 rounded bg-blue-500 flex items-center justify-center text-white font-bold text-xs">FYP</div>
      <h1 class="text-xl font-semibold tracking-tight">Find Your Port</h1>
    </div>
    <div class="flex items-center gap-4">
      <button
        onclick={refresh}
        class="px-4 py-2 rounded bg-slate-800 hover:bg-slate-700 text-sm font-medium transition border border-slate-700"
      >
        Refresh
      </button>
      <button
        onclick={() => (showSecurity = true)}
        class="px-4 py-2 rounded bg-slate-800 hover:bg-slate-700 text-sm font-medium transition border border-slate-700"
      >
        Security Mode
      </button>
    </div>
  </header>

  <div class="flex-1 overflow-hidden flex flex-col">
    <div class="p-4 border-b border-slate-800 flex flex-col gap-4 sm:flex-row sm:items-center">
      <div class="relative sm:w-96">
        <input
          type="search"
          placeholder="Search process, port, context…"
          bind:value={state.filter}
          class="w-full px-4 py-3 pl-10 rounded-xl bg-slate-900 border border-slate-700 text-slate-200 focus:ring-2 focus:ring-blue-500 focus:border-transparent outline-none transition"
        />
        <svg class="w-4 h-4 absolute left-3 top-3 text-slate-500" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" /></svg>
      </div>

      <div class="flex gap-2 sm:w-auto">
        <button
          class={`
            px-4 py-2 rounded-lg text-sm font-medium transition
            ${state.tab === 'listen'
              ? 'bg-blue-600 text-white shadow-blue-500/20'
              : 'bg-slate-800 text-slate-400 hover:bg-slate-700 hover:text-slate-200'
            }`}
          onclick={() => (state.tab = 'listen')}
        >
          Listening
        </button>
        <button
          class={`
            px-4 py-2 rounded-lg text-sm font-medium transition
            ${state.tab === 'established'
              ? 'bg-blue-600 text-white shadow-blue-500/20'
              : 'bg-slate-800 text-slate-400 hover:bg-slate-700 hover:text-slate-200'
            }`}
          onclick={() => (state.tab = 'established')}
        >
          Active
        </button>
        <button
          class={`
            px-4 py-2 rounded-lg text-sm font-medium transition flex items-center gap-2
            ${state.groupByApp
              ? 'bg-blue-600 text-white shadow-blue-500/20'
              : 'bg-slate-800 text-slate-400 hover:bg-slate-700 hover:text-slate-200'
            }`}
          onclick={() => (state.groupByApp = !state.groupByApp)}
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4" /></svg>
          {state.groupByApp ? 'Ungroup' : 'Group by App'}
        </button>
      </div>
    </div>

    <div class="flex-1 overflow-auto p-4">
      {#if state.loading}
        <div class="flex flex-col items-center justify-center h-64 text-slate-500">
          <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-500 mb-4"></div>
          <p>Scanning ports…</p>
        </div>
      {:else if getFilteredEntries().length === 0}
        <div class="flex flex-col items-center justify-center h-64 text-slate-500">
          <svg class="w-16 h-16 opacity-20 mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2h12a2 2 0 002-2z" /><path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M12 13v4" /></svg>
          <p>No ports found</p>
        </div>
      {:else}
        <table class="w-full border-collapse text-left">
          <thead>
            <tr class="text-xs uppercase text-slate-500 border-b border-slate-800">
              <th class="pb-3 pl-2 pr-4 font-medium">Icon</th>
              <th class="pb-3 pr-4 font-medium">Process</th>
              <th class="pb-3 pr-4 font-medium">Port</th>
              <th class="pb-3 pr-4 font-medium">State</th>
              <th class="pb-3 pr-4 font-medium">Context</th>
              <th class="pb-3 pr-4 font-medium">Security</th>
              <th class="pb-3 pr-4 font-medium text-right">Action</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-800">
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
