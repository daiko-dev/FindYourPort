<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  export let showSecurity: boolean;

  const dispatch = createEventDispatcher();

  function close() {
    dispatch('close');
  }
</script>

<div
  class="fixed inset-0 z-50 flex"
  class:hidden={!showSecurity}
  role="dialog"
  aria-modal="true"
  aria-label="Security Mode"
  onclick={close}
>
  <div class="dialog-overlay" onclick={(e) => e.stopPropagation()} />

  <div class="dialog" onclick={(e) => e.stopPropagation()}>
    <button class="close-btn" onclick={close} aria-label="Close security drawer">
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
    </button>

    <div class="p-6 border-b slate-border flex items-center justify-between">
      <h2 class="text-lg font-semibold">Security Mode</h2>
    </div>

    <div class="p-6 overflow-auto max-h-[60vh]">
      <div class="text-xs uppercase text-slate-500 mb-4 font-bold">Offline Heuristic Results</div>
      <div class="space-y-3">
        <div class="p-4 slate-border slate-surface">
          <div class="flex items-start gap-3">
            <div class="w-5 h-5 rounded-sm flex items-center justify-center text-xs font-bold text-red-400 bg-red-500/10 border border-red-500/20">!</div>
            <div>
              <div class="font-medium text-slate-100">Suspicious binary path</div>
              <div class="text-sm text-slate-500 mt-1">Process running from temporary directory</div>
            </div>
          </div>
        </div>
        <div class="p-4 slate-border slate-surface">
          <div class="flex items-start gap-3">
            <div class="w-5 h-5 rounded-sm flex items-center justify-center text-xs font-bold text-amber-400 bg-amber-500/10 border border-amber-500/20">!</div>
            <div>
              <div class="font-medium text-slate-100">LAN-exposed listener</div>
              <div class="text-sm text-slate-500 mt-1">Listening on 0.0.0.0 (all interfaces)</div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div class="p-6 border-t slate-border flex justify-end gap-3">
      <button onclick={close} class="text-xs font-medium text-slate-400 hover:text-slate-100">Close</button>
    </div>
  </div>
</div>
