<script lang="ts">
  import { onMount } from 'svelte';
  import { state, filteredEntries } from '$lib/stores.svelte.ts';
  import { getPorts, onPortsUpdated, onConfigUpdated, getConfig } from '$lib/ipc.ts';
  import PortRow from './PortRow.svelte';
  import SecurityDrawer from './SecurityDrawer.svelte';
  import KillConfirmModal from './KillConfirmModal.svelte';

  let showSecurity = false;
  let showKillConfirm = false;
  let killTarget: { pid: number; startTime: number | null } | null = null;

  onMount(async () => {
    const config = await getConfig();
    state.config = config;
    state.securityMode = config.security_mode_enabled;

    const ports = await getPorts();
    state.entries = ports;
    state.loading = false;

    onPortsUpdated((entries) => {
      state.entries = entries;
    });

    onConfigUpdated((config) => {
      state.config = config;
      state.securityMode = config.security_mode_enabled;
    });
  });

  async function refresh() {
    state.loading = true;
    const ports = await getPorts();
    state.entries = ports;
    state.loading = false;
  }

  function getSecurityColor(level: string): string {
    switch (level) {
      case 'danger': return 'text-red-400 bg-red-900/20 border-red-500/30';
      case 'warning': return 'text-yellow-400 bg-yellow-900/20 border-yellow-500/30';
      default: return 'text-emerald-400 bg-emerald-900/20 border-emerald-500/30';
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
      {:else if filteredEntries.length === 0}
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
            {#each filteredEntries as entry (entry.id)}
              <PortRow {entry} onKill={(pid, startTime) => {
                killTarget = { pid, startTime };
                showKillConfirm = true;
              }} />
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </div>

  {#if showSecurity}
    <SecurityDrawer {showSecurity} />
  {/if}

  {#if showKillConfirm && killTarget}
    <KillConfirmModal
      {showKillConfirm}
      {killTarget}
      onConfirm={async () => {
        if (killTarget) {
          // kill logic will be wired to Tauri command
          showKillConfirm = false;
          killTarget = null;
          await refresh();
        }
      }}
      onCancel={() => {
        showKillConfirm = false;
        killTarget = null;
      }}
    />
  {/if}
</div>
