<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  export let showKillConfirm: boolean;
  export let killTarget: { pid: number; startTime: number | null } | null = null;

  const dispatch = createEventDispatcher();

  function confirm() {
    dispatch('confirm');
  }

  function cancel() {
    dispatch('cancel');
  }
</script>

<div
  class="dialog-overlay"
  class:hidden={!showKillConfirm}
  role="dialog"
  aria-modal="true"
  aria-label="Terminate Process"
  onclick={cancel}
>
  <div class="dialog" onclick={(e) => e.stopPropagation()}>
    <button class="close-btn" onclick={cancel} aria-label="Close">
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
    </button>

    <div class="flex items-start gap-3 mb-6">
      <div class="w-8 h-8 rounded-sm flex items-center justify-center text-red-400 bg-red-500/10 border border-red-500/20">!</div>
      <div>
        <h3 class="text-lg font-semibold text-slate-100">Terminate Process</h3>
        <p class="text-sm text-slate-500 mt-1">
          Are you sure you want to terminate <span class="font-mono text-slate-100">PID {killTarget?.pid}</span>?
          This action cannot be undone.
        </p>
      </div>
    </div>

    <div class="flex justify-end gap-3">
      <button onclick={cancel} class="text-xs font-medium text-slate-400 hover:text-slate-100">Cancel</button>
      <button onclick={confirm} class="danger px-4 py-2 text-xs font-medium">Terminate</button>
    </div>
  </div>
</div>
