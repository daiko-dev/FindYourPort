<script lang="ts">
  let { showSecurity, onclose }: { showSecurity: boolean; onclose: () => void } = $props();

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && showSecurity) onclose();
  }
</script>

<svelte:window {onkeydown} />

{#if showSecurity}
  <div class="fixed inset-0 z-50 flex justify-end">
    <button type="button" class="dialog-overlay" aria-label="Close security panel" onclick={onclose}></button>

    <aside class="dialog dialog-drawer" aria-label="Security Mode">
      <div class="drawer-header">
        <div>
          <h2>Security Mode</h2>
          <p class="text-xs uppercase text-slate-500 font-bold mt-1">Offline heuristics</p>
        </div>
        <button class="close-btn" onclick={onclose} aria-label="Close security panel">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"
            ><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg
          >
        </button>
      </div>

      <div class="drawer-body">
        <p class="text-sm text-slate-400 mb-4">
          Every socket is scored locally. Nothing is uploaded, and no external reputation service is
          queried.
        </p>

        <div class="drawer-item">
          <h3>Suspicious binary path</h3>
          <p>Process running from a temporary, AppData or Downloads directory.</p>
        </div>
        <div class="drawer-item">
          <h3>LAN-exposed listener</h3>
          <p>Socket bound to 0.0.0.0 or :: — reachable from other machines on the network.</p>
        </div>
        <div class="drawer-item">
          <h3>Deleted or protected binary</h3>
          <p>Executable removed from disk, or its descriptors are not readable.</p>
        </div>
        <div class="drawer-item">
          <h3>Fully offline</h3>
          <p>No network requests leave this machine.</p>
        </div>
      </div>

      <div class="drawer-footer">
        <button onclick={onclose}>Close</button>
      </div>
    </aside>
  </div>
{/if}
