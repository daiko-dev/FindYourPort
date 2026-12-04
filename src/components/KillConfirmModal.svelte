<script lang="ts">
  import Icon from './Icon.svelte';

  let {
    showKillConfirm,
    killTarget = null,
    onconfirm,
    oncancel,
  }: {
    showKillConfirm: boolean;
    killTarget?: { pid: number; startTime: number | null; name?: string } | null;
    onconfirm: () => void;
    oncancel: () => void;
  } = $props();

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && showKillConfirm) oncancel();
  }
</script>

<svelte:window {onkeydown} />

{#if showKillConfirm}
  <div class="modal-layer">
    <button type="button" class="dialog-overlay" aria-label="Cancel" onclick={oncancel}></button>

    <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="kill-title" tabindex="-1">
      <div class="dialog-icon"><Icon name="alert" size={20} /></div>

      <h3 id="kill-title">Terminate process?</h3>
      <p class="dialog-target-row">
        <span class="dialog-target">{killTarget?.name ?? 'This process'}</span>
        {#if killTarget?.pid}<span class="dialog-pid">PID {killTarget.pid}</span>{/if}
      </p>
      <p>This process will be killed immediately. Unsaved work is lost.</p>

      <div class="dialog-actions">
        <button type="button" class="btn btn-ghost" onclick={oncancel}>Cancel</button>
        <button type="button" class="btn btn-danger" onclick={onconfirm}>Terminate</button>
      </div>
    </div>
  </div>
{/if}
