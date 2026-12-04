<script lang="ts">
  import { securityCounts } from '../lib/stores.svelte';
  import Icon from './Icon.svelte';

  let { showSecurity, onclose }: { showSecurity: boolean; onclose: () => void } = $props();

  const counts = $derived(securityCounts());

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && showSecurity) onclose();
  }
</script>

<svelte:window {onkeydown} />

{#if showSecurity}
  <div class="drawer-layer">
    <button
      type="button"
      class="dialog-overlay"
      aria-label="Close security panel"
      onclick={onclose}
    ></button>

    <aside class="drawer" aria-label="Security mode">
      <header class="drawer-head">
        <div class="drawer-title">
          <div class="drawer-icon"><Icon name="shield" size={18} /></div>
          <div>
            <h2>Security mode</h2>
            <p>Offline heuristics · no network calls</p>
          </div>
        </div>
        <button type="button" class="icon-btn" onclick={onclose} aria-label="Close security panel">
          <Icon name="x" size={16} />
        </button>
      </header>

      <div class="drawer-body">
        <div class="drawer-stats">
          <div class="drawer-stat">
            <span class="metric-value">{counts.flagged}</span>
            <span class="metric-label"><span class="dot dot-danger"></span>Flagged</span>
          </div>
          <div class="drawer-stat">
            <span class="metric-value">{counts.exposed}</span>
            <span class="metric-label"><span class="dot dot-warn"></span>Exposed</span>
          </div>
          <div class="drawer-stat">
            <span class="metric-value">{counts.elevated}</span>
            <span class="metric-label"><span class="dot dot-muted"></span>Elevated</span>
          </div>
        </div>

        <p class="drawer-lede">
          Every socket is scored locally. Nothing is uploaded, and no external reputation service is
          queried.
        </p>

        <div class="finding">
          <span class="level level-danger"><span class="level-dot"></span>flagged</span>
          <h3>Suspicious binary path</h3>
          <p>Process running from a temporary, AppData or Downloads directory.</p>
        </div>
        <div class="finding">
          <span class="level level-warning"><span class="level-dot"></span>exposed</span>
          <h3>LAN-exposed listener</h3>
          <p>Socket bound to 0.0.0.0 or :: — reachable from other machines on the network.</p>
        </div>
        <div class="finding">
          <span class="level level-warning"><span class="level-dot"></span>exposed</span>
          <h3>Deleted or protected binary</h3>
          <p>Executable removed from disk, or its descriptors are not readable.</p>
        </div>
        <div class="finding">
          <span class="level level-safe"><span class="level-dot"></span>safe</span>
          <h3>Fully offline</h3>
          <p>No network requests leave this machine.</p>
        </div>
      </div>

      <footer class="drawer-foot">
        <span class="drawer-foot-note"><Icon name="lock" size={13} /> Local only</span>
        <button type="button" class="btn btn-ghost" onclick={onclose}>Close</button>
      </footer>
    </aside>
  </div>
{/if}
