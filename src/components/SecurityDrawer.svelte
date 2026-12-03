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
  <div class="flex-1 bg-black/60 backdrop-blur-sm" onclick={(e) => e.stopPropagation()} />

  <div class="w-full max-w-2xl bg-[#0f172a] border border-slate-800 shadow-2xl flex flex-col">
    <div class="p-6 border-b border-slate-800 flex items-center justify-between">
      <h2 class="text-lg font-semibold">Security Mode</h2>
      <button onclick={close} aria-label="Close security drawer">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
      </button>
    </div>

    <div class="p-6 overflow-auto max-h-[60vh]">
      <div class="text-xs uppercase text-slate-500 mb-4 font-bold">Offline Heuristic Results</div>
      <div class="space-y-3">
        <div class="p-4 rounded-lg bg-red-900/20 border border-red-500/30">
          <div class="flex items-start gap-3">
            <div class="w-6 h-6 rounded-full bg-red-500/20 text-red-400 flex items-center justify-center text-xs">!</div>
            <div>
              <div class="font-medium text-slate-200">Suspicious binary path</div>
              <div class="text-sm text-slate-400">Process running from temporary directory</div>
            </div>
          </div>
        </div>
        <div class="p-4 rounded-lg bg-yellow-900/20 border border-yellow-500/30">
          <div class="flex items-start gap-3">
            <div class="w-6 h-6 rounded-full bg-yellow-500/20 text-yellow-400 flex items-center justify-center text-xs">!</div>
            <div>
              <div class="font-medium text-slate-200">LAN-exposed listener</div>
              <div class="text-sm text-slate-400">Listening on 0.0.0.0 (all interfaces)</div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div class="p-6 border-t border-slate-800 flex justify-end gap-3">
      <button onclick={close} class="px-6 py-2.5 rounded bg-slate-800 text-slate-300 hover:bg-slate-700 text-sm font-medium">
        Close
      </button>
    </div>
  </div>
</div>
