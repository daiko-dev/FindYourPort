<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import {
    appState,
    getFilteredEntries,
    initStores,
    listeningCount,
    activeCount,
    securityCounts,
    toggleSort,
    setSecurityFilter,
  } from '../lib/stores.svelte';
  import type { SecurityFilter, SortKey } from '../lib/stores.svelte';
  import { killProcess, togglePin, allowlistExe, refreshPorts } from '../lib/ipc';
  import PortRow from './PortRow.svelte';
  import SecurityDrawer from './SecurityDrawer.svelte';
  import KillConfirmModal from './KillConfirmModal.svelte';
  import Icon from './Icon.svelte';

  let showSecurity = $state(false);
  let showKillConfirm = $state(false);
  let killTarget = $state<{ pid: number; startTime: number | null; name: string } | null>(null);
  let searchEl = $state<HTMLInputElement | null>(null);
  let unsubs: { unsubscribePorts: () => void; unsubscribeConfig: () => void } | null = null;

  const filtered = $derived(getFilteredEntries());
  const listeningTotal = $derived(listeningCount());
  const activeTotal = $derived(activeCount());
  const counts = $derived(securityCounts());
  const lastScanLabel = $derived(
    appState.lastScan
      ? new Date(appState.lastScan).toLocaleTimeString('en-GB', { hour12: false })
      : 'pending',
  );
  const tabTotal = $derived(appState.tab === 'listen' ? listeningTotal : activeTotal);
  const hasNarrowing = $derived(
    appState.filter.trim().length > 0 || appState.securityFilter !== 'all',
  );

  const securityFilters: { id: SecurityFilter; label: string }[] = [
    { id: 'all', label: 'All' },
    { id: 'exposed', label: 'Exposed' },
    { id: 'flagged', label: 'Flagged' },
    { id: 'elevated', label: 'Elevated' },
  ];

  onMount(async () => {
    unsubs = await initStores();
  });

  onDestroy(() => {
    if (unsubs) {
      unsubs.unsubscribePorts();
      unsubs.unsubscribeConfig();
    }
  });

  function onKeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    const typing =
      target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;

    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      searchEl?.focus();
      searchEl?.select();
      return;
    }

    if (event.key === 'Escape' && target === searchEl) {
      appState.filter = '';
      searchEl?.blur();
      return;
    }

    if (event.key === '/' && !typing) {
      event.preventDefault();
      searchEl?.focus();
    }
  }

  function sortIcon(key: SortKey): string {
    if (appState.sortKey !== key) return 'sort';
    return appState.sortDir === 1 ? 'arrow-up' : 'arrow-down';
  }

  function ariaSort(key: SortKey): 'ascending' | 'descending' | 'none' {
    if (appState.sortKey !== key) return 'none';
    return appState.sortDir === 1 ? 'ascending' : 'descending';
  }

  function selectTab(tab: 'listen' | 'established') {
    appState.tab = tab;
  }

  async function refresh() {
    appState.loading = true;
    appState.error = null;
    try {
      appState.entries = await refreshPorts();
      appState.lastScan = Date.now();
    } catch (err) {
      appState.error = err instanceof Error ? err.message : String(err);
    } finally {
      appState.loading = false;
    }
  }

  async function handleKill(pid: number, startTime: number | null) {
    const entry = appState.entries.find((e) => e.pid === pid);
    const elevated = entry?.is_elevated || false;

    try {
      await killProcess(pid, startTime, false, elevated);
      await refresh();
    } catch (err) {
      console.error('Kill failed:', err);
      killTarget = { pid, startTime, name: entry?.process_name ?? 'Unknown process' };
      showKillConfirm = true;
    }
  }

  async function handlePin(protocol: string, localPort: number, processName: string) {
    try {
      await togglePin({ protocol, local_port: localPort, process_name: processName });
    } catch (err) {
      console.error('Pin failed:', err);
    }
  }

  async function handleAllowlist(exePath: string, trusted: boolean) {
    try {
      appState.config = await allowlistExe(exePath, trusted);
      await refresh();
    } catch (err) {
      console.error('Allowlist failed:', err);
    }
  }

  async function confirmKill() {
    if (!killTarget) return;
    const { pid, startTime } = killTarget;
    showKillConfirm = false;
    killTarget = null;
    try {
      await killProcess(pid, startTime, true, true);
      await refresh();
    } catch (err) {
      console.error('Elevated kill failed:', err);
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app-shell">
  <header class="app-header">
    <div class="brand">
      <div class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 512 512" width="24" height="24" fill="currentColor" aria-hidden="true" focusable="false">
          <rect x="68.12" y="230.38" width="68.32" height="51.24" rx="9.76" />
          <rect x="375.56" y="230.38" width="68.32" height="51.24" rx="9.76" />
          <polygon points="382.88,256.00 319.44,365.88 192.56,365.88 129.12,256.00 192.56,146.12 319.44,146.12" fill="none" stroke="currentColor" stroke-width="51.24" stroke-linejoin="round" />
          <circle cx="256.00" cy="256.00" r="56.12" />
        </svg>
      </div>
      <div class="brand-text">
        <h1>Find Your Port</h1>
        <span>Local socket explorer</span>
      </div>
    </div>

    <div class="header-status" aria-live="polite">
      <span class="live" class:live-busy={appState.loading}>
        <span class="live-dot"></span>
        {appState.loading ? 'Scanning' : 'Live'}
      </span>
      <span class="status-sep" aria-hidden="true"></span>
      <span class="socket-count">{appState.entries.length} sockets</span>
    </div>

    <div class="header-actions">
      <button type="button" class="btn btn-ghost" onclick={() => (showSecurity = true)}>
        <Icon name="shield" size={15} />
        Security
      </button>
      <button type="button" class="btn btn-primary" onclick={refresh} disabled={appState.loading}>
        <span class="spin-wrap" class:spinning={appState.loading}>
          <Icon name="refresh" size={15} />
        </span>
        {appState.loading ? 'Scanning' : 'Refresh'}
      </button>
    </div>
  </header>

  <div class="metrics" aria-label="Scan summary">
    <button
      type="button"
      class="metric"
      class:metric-active={appState.tab === 'listen' && appState.securityFilter === 'all'}
      onclick={() => {
        selectTab('listen');
        setSecurityFilter('all');
      }}
    >
      <span class="metric-label"><span class="dot dot-accent"></span>Listening</span>
      <span class="metric-value">{listeningTotal}</span>
    </button>
    <button
      type="button"
      class="metric"
      class:metric-active={appState.tab === 'established' && appState.securityFilter === 'all'}
      onclick={() => {
        selectTab('established');
        setSecurityFilter('all');
      }}
    >
      <span class="metric-label"><span class="dot dot-safe"></span>Active</span>
      <span class="metric-value">{activeTotal}</span>
    </button>
    <button
      type="button"
      class="metric"
      class:metric-active={appState.securityFilter === 'exposed'}
      onclick={() => setSecurityFilter('exposed')}
    >
      <span class="metric-label"><span class="dot dot-warn"></span>Exposed</span>
      <span class="metric-value">{counts.exposed}</span>
    </button>
    <button
      type="button"
      class="metric"
      class:metric-active={appState.securityFilter === 'flagged'}
      onclick={() => setSecurityFilter('flagged')}
    >
      <span class="metric-label"><span class="dot dot-danger"></span>Flagged</span>
      <span class="metric-value">{counts.flagged}</span>
    </button>
    <button
      type="button"
      class="metric"
      class:metric-active={appState.securityFilter === 'elevated'}
      onclick={() => setSecurityFilter('elevated')}
    >
      <span class="metric-label"><span class="dot dot-muted"></span>Elevated</span>
      <span class="metric-value">{counts.elevated}</span>
    </button>
  </div>

  <div class="workspace">
    <div class="toolbar">
      <div class="search">
        <Icon name="search" size={15} class="search-icon" />
        <input
          bind:this={searchEl}
          bind:value={appState.filter}
          type="search"
          placeholder="Search process, port, path…"
          aria-label="Search sockets"
          spellcheck="false"
          autocomplete="off"
        />
        {#if appState.filter}
          <button
            type="button"
            class="search-clear"
            onclick={() => {
              appState.filter = '';
              searchEl?.focus();
            }}
            aria-label="Clear search"
          >
            <Icon name="x" size={14} />
          </button>
        {:else}
          <kbd class="search-kbd">Ctrl K</kbd>
        {/if}
      </div>

      <div class="segmented" role="tablist" aria-label="Socket state">
        <button
          type="button"
          role="tab"
          aria-selected={appState.tab === 'listen'}
          class:active={appState.tab === 'listen'}
          onclick={() => selectTab('listen')}
        >
          Listening <span class="seg-count">{listeningTotal}</span>
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={appState.tab === 'established'}
          class:active={appState.tab === 'established'}
          onclick={() => selectTab('established')}
        >
          Active <span class="seg-count">{activeTotal}</span>
        </button>
      </div>

      <div class="chips" role="group" aria-label="Security filter">
        {#each securityFilters as filter (filter.id)}
          <button
            type="button"
            class="chip"
            class:chip-active={appState.securityFilter === filter.id}
            aria-pressed={appState.securityFilter === filter.id}
            onclick={() => setSecurityFilter(filter.id)}
          >
            {filter.label}
          </button>
        {/each}
      </div>

      <button
        type="button"
        class="btn btn-ghost group-toggle"
        class:is-on={appState.groupByApp}
        aria-pressed={appState.groupByApp}
        onclick={() => (appState.groupByApp = !appState.groupByApp)}
        title="Group rows by application"
      >
        <Icon name="layers" size={15} />
        Group
      </button>
    </div>

    <section class="table-card" aria-label="Ports">
      {#if appState.loading && appState.entries.length === 0}
        <div class="skeleton" aria-hidden="true">
          {#each Array(9) as _, i (i)}
            <div class="skeleton-row">
              <span class="sk sk-icon"></span>
              <span class="sk sk-name"></span>
              <span class="sk sk-port"></span>
              <span class="sk sk-short"></span>
              <span class="sk sk-addr"></span>
              <span class="sk sk-short"></span>
            </div>
          {/each}
        </div>
        <p class="sr-only" role="status">Scanning ports…</p>
      {:else if appState.error}
        <div class="panel-state panel-state-error" role="alert">
          <div class="state-icon"><Icon name="alert" size={22} /></div>
          <p class="state-title">Could not load ports</p>
          <p class="state-detail">{appState.error}</p>
          <button type="button" class="btn btn-primary" onclick={refresh}>Retry scan</button>
        </div>
      {:else if filtered.length === 0}
        <div class="panel-state">
          <div class="state-icon"><Icon name="port" size={22} /></div>
          <p class="state-title">No matching sockets</p>
          <p class="state-detail">
            {#if appState.filter.trim()}
              Nothing matches “{appState.filter.trim()}”.
            {:else if appState.securityFilter !== 'all'}
              No {appState.tab === 'listen' ? 'listeners' : 'connections'} match this security filter.
            {:else if appState.tab === 'listen'}
              Nothing is listening right now.
            {:else}
              No active sockets.
            {/if}
          </p>
          {#if hasNarrowing}
            <button
              type="button"
              class="btn"
              onclick={() => {
                appState.filter = '';
                appState.securityFilter = 'all';
              }}
            >
              Clear filters
            </button>
          {/if}
        </div>
      {:else}
        <div class="table-scroll">
          <table>
            <colgroup>
              <col style="width: 46px" />
              <col />
              <col style="width: 76px" />
              <col style="width: 56px" />
              <col style="width: 94px" />
              <col style="width: 152px" />
              <col style="width: 136px" />
              <col style="width: 92px" />
            </colgroup>
            <thead>
              <tr>
                <th scope="col"><span class="sr-only">Application</span></th>
                <th scope="col" aria-sort={ariaSort('process')}>
                  <button type="button" class="th-sort" onclick={() => toggleSort('process')}>
                    Process
                    <Icon name={sortIcon('process')} size={12} />
                  </button>
                </th>
                <th scope="col" class="th-port" aria-sort={ariaSort('port')}>
                  <button type="button" class="th-sort" onclick={() => toggleSort('port')}>
                    Port
                    <Icon name={sortIcon('port')} size={12} />
                  </button>
                </th>
                <th scope="col">Proto</th>
                <th scope="col" aria-sort={ariaSort('state')}>
                  <button type="button" class="th-sort" onclick={() => toggleSort('state')}>
                    State
                    <Icon name={sortIcon('state')} size={12} />
                  </button>
                </th>
                <th scope="col">Address</th>
                <th scope="col">Security</th>
                <th scope="col" class="th-actions">Actions</th>
              </tr>
            </thead>
            <tbody>
              {#each filtered as entry, i (entry.id + '#' + i)}
                <PortRow
                  {entry}
                  onKill={handleKill}
                  onPin={handlePin}
                  onAllowlist={handleAllowlist}
                />
              {/each}
            </tbody>
          </table>
        </div>
      {/if}

      <footer class="table-footer">
        <span class="footer-count">
          Showing <b>{filtered.length}</b> of {tabTotal}
          {appState.tab === 'listen' ? 'listeners' : 'sockets'}
        </span>
        <span class="footer-hint">
          <kbd>Ctrl K</kbd> search <span class="hint-sep">·</span> <kbd>Esc</kbd> clear
        </span>
        <span class="footer-scan">Last scan {lastScanLabel}</span>
      </footer>
    </section>
  </div>

  <SecurityDrawer {showSecurity} onclose={() => (showSecurity = false)} />

  <KillConfirmModal
    {showKillConfirm}
    {killTarget}
    onconfirm={confirmKill}
    oncancel={() => {
      showKillConfirm = false;
      killTarget = null;
    }}
  />
</div>
