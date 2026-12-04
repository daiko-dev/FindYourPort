<script lang="ts">
  import { onMount } from 'svelte';
  import { appState } from '../lib/stores.svelte';
  import { getPorts } from '../lib/ipc';

  const visible = $derived(appState.entries.slice(0, 8));

  onMount(async () => {
    try {
      appState.entries = await getPorts();
    } catch (err) {
      console.error('Compact scan failed:', err);
    }
  });
</script>

<div class="w-80 p-4 slate-surface slate-border rounded-sm shadow-md">
  <div class="flex items-center justify-between mb-4">
    <div class="flex items-center gap-2">
      <div class="w-5 h-5 slate-border flex items-center justify-center text-xs font-bold text-accent">F</div>
      <span class="text-sm font-semibold text-slate-100">Compact</span>
    </div>
    <span class="text-[10px] text-slate-500">Always-on-top</span>
  </div>

  <div class="space-y-1.5">
    {#each visible as entry, i (entry.id + '#' + i)}
      <div class="flex items-center gap-2 p-1.5 rounded-sm slate-border slate-surface">
        <div class="w-4 h-4 rounded-sm flex items-center justify-center text-[10px] font-bold text-slate-500 bg-slate-800/50 border border-slate-700">
          {entry.process_name.charAt(0).toUpperCase()}
        </div>
        <div class="flex-1 min-w-0">
          <div class="text-xs text-slate-100 truncate">{entry.process_name}</div>
          <div class="text-[10px] text-slate-500 font-mono">{entry.local_port}</div>
        </div>
        <span class={`badge text-[10px] px-2 py-0.5 ${entry.security_level === 'danger' ? 'badge-danger' : entry.security_level === 'warning' ? 'badge-warning' : 'badge-safe'}`}>
          {entry.security_level}
        </span>
      </div>
    {:else}
      <div class="text-xs text-slate-500 text-center py-4">No ports</div>
    {/each}
  </div>
</div>
