<script lang="ts">
  import { getProcessIcon } from '../lib/ipc';
  import { appState } from '../lib/stores.svelte';
  import type { SocketEntry } from '../lib/types';
  import Icon from './Icon.svelte';

  let {
    entry,
    onKill,
    onPin,
    onAllowlist,
  }: {
    entry: SocketEntry;
    onKill: (pid: number, startTime: number | null) => void;
    onPin: (protocol: string, localPort: number, processName: string) => void;
    onAllowlist: (exePath: string, trusted: boolean) => void;
  } = $props();

  let iconData = $state<string | null>(null);

  $effect(() => {
    const key = entry.icon_key;
    iconData = null;
    if (!key) return;

    let cancelled = false;
    getProcessIcon(key)
      .then((data) => {
        if (!cancelled) iconData = data;
      })
      .catch(() => {
        if (!cancelled) iconData = null;
      });

    return () => {
      cancelled = true;
    };
  });

  const stateLabel = $derived(String(entry.state).toUpperCase());
  const stateKind = $derived.by(() => {
    const state = String(entry.state).toLowerCase();
    if (state === 'listen') return 'listen';
    if (state === 'established') return 'established';
    return 'idle';
  });
  const initial = $derived(entry.process_name.charAt(0).toUpperCase() || '?');
  const proto = $derived(String(entry.protocol).toUpperCase());
  const remote = $derived(
    entry.remote_addr && entry.remote_addr !== '0.0.0.0' && entry.remote_addr !== '::'
      ? `${entry.remote_addr}:${entry.remote_port ?? ''}`
      : null,
  );
  const otherReasons = $derived(
    entry.security_reasons.filter((reason) => !reason.includes('LAN-exposed')),
  );
  const level = $derived(
    entry.security_level === 'danger'
      ? 'flagged'
      : entry.security_level === 'warning'
        ? 'exposed'
        : 'safe',
  );
  const reasonsTitle = $derived(entry.security_reasons.join('\n') || 'No findings');
  const isAllowlisted = $derived(
    Boolean(entry.exe_path) &&
      (appState.config?.allowlisted_exes ?? []).includes(entry.exe_path as string),
  );
  const canToggleTrust = $derived(
    Boolean(entry.exe_path) && (isAllowlisted || entry.security_level !== 'safe'),
  );
  const levelLabel = $derived(isAllowlisted ? 'trusted' : level);
  const levelKind = $derived(isAllowlisted ? 'trusted' : level);
  const trustTitle = $derived(
    isAllowlisted
      ? 'Allowlisted — click to remove trust'
      : `${reasonsTitle}\nClick to mark this binary as trusted`,
  );
  const contextPath = $derived(
    entry.exe_path ??
      (entry.display_context && entry.display_context !== entry.process_name
        ? entry.display_context
        : ''),
  );

  function shortReason(reason: string): string {
    if (reason.includes('LAN-exposed')) return 'LAN';
    if (reason.includes('Suspicious binary path')) return 'suspicious path';
    if (reason.includes('Deleted binary')) return 'deleted binary';
    if (reason.includes('Elevated')) return 'elevated';
    if (reason.includes('Access denied')) return 'protected';
    return reason;
  }

  function handleKill() {
    onKill(entry.pid ?? 0, entry.process_start_time ?? null);
  }

  function handlePin() {
    onPin(entry.protocol, entry.local_port, entry.process_name);
  }

  function handleTrust() {
    if (entry.exe_path) onAllowlist(entry.exe_path, !isAllowlisted);
  }
</script>

<tr class="row" class:row-flagged={entry.security_level === 'danger'}>
  <td class="cell-icon">
    <div class="app-icon" aria-hidden="true">
      {#if iconData}
        <img src={iconData} alt="" />
      {:else}
        {initial}
      {/if}
    </div>
  </td>

  <td class="cell-process">
    <div class="row-name" title={entry.exe_path ?? entry.process_name}>{entry.process_name}</div>
    <div class="row-sub" title={contextPath}>
      <span class="mono">{entry.pid ? `pid ${entry.pid}` : 'no pid'}</span>
      {#if entry.is_elevated}<span class="sub-tag">admin</span>{/if}
      {#if entry.is_protected_unknown}<span class="sub-tag">protected</span>{/if}
      {#if contextPath}<span class="row-path">{contextPath}</span>{/if}
    </div>
  </td>

  <td class="cell-port"><span class="port">{entry.local_port}</span></td>

  <td><span class="proto">{proto}</span></td>

  <td>
    <span class="state state-{stateKind}">
      <span class="state-dot"></span>
      {stateLabel}
    </span>
  </td>

  <td class="cell-address">
    <div class="addr" title={`${entry.local_addr}:${entry.local_port}`}>{entry.local_addr}</div>
    {#if remote}
      <div class="addr addr-remote" title={remote}>
        <span class="arrow">→</span>{remote}
      </div>
    {/if}
  </td>

  <td class="cell-security">
    {#if canToggleTrust}
      <button
        type="button"
        class="level level-{levelKind}"
        onclick={handleTrust}
        title={trustTitle}
        aria-label={`Security: ${levelLabel}. ${isAllowlisted ? 'Click to remove trust.' : 'Click to mark trusted.'}`}
      >
        <span class="level-dot"></span>
        {levelLabel}
      </button>
    {:else}
      <span class="level level-{levelKind}" title={reasonsTitle}>
        <span class="level-dot"></span>
        {levelLabel}
      </span>
    {/if}
    {#if otherReasons.length > 0}
      <span class="reason" title={entry.security_reasons.join('\n')}>
        {shortReason(otherReasons[0])}{otherReasons.length > 1 ? ` +${otherReasons.length - 1}` : ''}
      </span>
    {/if}
  </td>

  <td class="cell-actions">
    <button
      type="button"
      class="icon-btn"
      onclick={handlePin}
      title="Pin this port"
      aria-label={`Pin port ${entry.local_port}`}
    >
      <Icon name="pin" size={15} />
    </button>
    <button
      type="button"
      class="icon-btn icon-btn-danger"
      onclick={handleKill}
      title="Terminate process"
      aria-label={`Terminate ${entry.process_name}`}
    >
      <Icon name="power" size={15} />
    </button>
  </td>
</tr>
