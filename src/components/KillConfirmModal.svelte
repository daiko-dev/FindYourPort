<script lang="ts">
  let {
    showKillConfirm,
    killTarget = null,
    onconfirm,
    oncancel,
  }: {
    showKillConfirm: boolean;
    killTarget?: { pid: number; startTime: number | null } | null;
    onconfirm: () => void;
    oncancel: () => void;
  } = $props();

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && showKillConfirm) oncancel();
  }
</script>

<svelte:window {onkeydown} />

{#if showKillConfirm}
  <div class="fixed inset-0 z-50 flex items-center justify-center">
    <button type="button" class="dialog-overlay" aria-label="Cancel" onclick={oncancel}></button>

    <div class="dialog" role="dialog" aria-modal="true" aria-label="Terminate process" tabindex="-1">
      <button class="close-btn" onclick={oncancel} aria-label="Close">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"
          ><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg
        >
      </button>

      <h3>Terminate process?</h3>
      <p>
        PID <span class="font-mono text-slate-100">{killTarget?.pid}</span> will be killed immediately.
        Unsaved work in that process is lost.
      </p>

      <div class="dialog-actions">
        <button onclick={oncancel}>Cancel</button>
        <button onclick={onconfirm} class="danger">Terminate</button>
      </div>
    </div>
  </div>
{/if}
