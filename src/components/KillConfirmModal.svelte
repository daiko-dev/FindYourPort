<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  export let showKillConfirm: boolean;
  export let killTarget: { pid: number; startTime: number | null } | null = null;
  export let onConfirm: () => void;
  export let onCancel: () => void;

  const dispatch = createEventDispatcher<{ confirm: []; cancel: [] }>();

  function confirm() {
    dispatch('confirm');
    onConfirm();
  }

  function cancel() {
    dispatch('cancel');
    onCancel();
  }
</script>

<div
  class="fixed inset-0 z-50 flex items-center justify-center"
  class:hidden={!showKillConfirm}
  onclick={cancel}
>
  <div class="fixed inset-0 bg-black/60 backdrop-blur-sm" onclick={(e) => e.stopPropagation()} />

  <div class="relative bg-[#0f172a] border border-red-500/30 rounded-xl shadow-2xl p-6 w-full max-w-md mx-4" onclick={(e) => e.stopPropagation()}>
    <div class="flex items-start gap-3 mb-6">
      <div class="w-8 h-8 rounded-full bg-red-500/20 text-red-400 flex items-center justify-center text-xl">⚠</div>
      <div>
        <h3 class="text-lg font-semibold text-slate-100">Terminate Process</h3>
        <p class="text-sm text-slate-400 mt-1">
          Are you sure you want to terminate <span class="font-mono text-slate-200">PID {killTarget?.pid}</span>?
          This action cannot be undone.
        </p>
      </div>
    </div>

    <div class="flex justify-end gap-3">
      <button onclick={cancel} class="px-6 py-2.5 rounded bg-slate-800 text-slate-300 hover:bg-slate-700 text-sm font-medium">
        Cancel
      </button>
      <button onclick={confirm} class="px-6 py-2.5 rounded bg-red-600 text-white hover:bg-red-700 text-sm font-medium shadow-red-500/20">
        Terminate
      </button>
    </div>
  </div>
</div>
