<script lang="ts">
  import { onMount } from 'svelte';
  import { state } from '$lib/stores.svelte.ts';
  import { getPorts, onPortsUpdated } from '$lib/ipc.ts';

  onMount(async () => {
    const ports = await getPorts();
    state.entries = ports;

    onPortsUpdated((entries) => {
      state.entries = entries;
    });
  });
</script>

<div class="w-80 p-4 bg-[#0f172a] border border-slate-800 rounded-xl shadow-2xl">
  <div class="flex items-center justify-between mb-4">
    <div class="flex items-center gap-2">
      <div class="w-6 h-6 rounded bg-blue-500 flex items-center justify-center text-white text-xs font-bold">F</div>
      <span class="text-sm font-semibold text-slate-200">Compact</span>
    </div>
    <span class="text-xs text-slate-500">Always-on-top</span>
  </div>

  <div class="space-y-2">
    {#each state.entries.slice(0, 8) as entry (entry.id)}
      <div class="flex items-center gap-3 p-2 rounded bg-slate-900/50 border border-slate-800">
        <div class="w-5 h-5 rounded flex items-center justify-center bg-slate-800 text-slate-400 text-[10px] font-mono">
          {entry.process_name.charAt(0).toUpperCase()}
        </div>
        <div class="flex-1 min-w-0">
          <div class="text-xs text-slate-200 truncate">{entry.process_name}</div>
          <div class="text-[10px] text-slate-500 font-mono">{entry.local_port}</div>
        </div>
        <span class={`
          text-[10px] font-medium px-1.5 py-0.5 rounded border
          ${entry.security_level === 'danger'
            ? 'bg-red-900/20 text-red-400 border-red-500/30'
            : entry.security_level === 'warning'
            ? 'bg-yellow-900/20 text-yellow-400 border-yellow-500/30'
            : 'bg-emerald-900/20 text-emerald-400 border-emerald-500/30'
          }`}>
          {entry.security_level}
        </span>
      </div>
    {:else}
      <div class="text-xs text-slate-500 text-center py-4">No ports</div>
    {/each}
  </div>
</div>
