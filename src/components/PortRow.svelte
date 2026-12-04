<script lang="ts">
  import { getProcessIcon } from '../lib/ipc';
  import type { SocketEntry } from '../lib/types';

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
  const isListener = $derived(String(entry.state).toLowerCase() === 'listen');
  const initial = $derived(entry.process_name.charAt(0).toUpperCase() || '?');
  const hue = $derived(
    [...entry.process_name].reduce((acc, ch) => (acc * 31 + ch.charCodeAt(0)) % 360, 7),
  );
  const proto = $derived(String(entry.protocol).toUpperCase());
  const remote = $derived(
    entry.remote_addr ? `${entry.remote_addr}:${entry.remote_port ?? ''}` : null,
  );
  const otherReasons = $derived(
    entry.security_reasons.filter((reason) => !reason.includes('LAN-exposed')),
  );
  const securityLabel = $derived(
    entry.security_level === 'danger'
      ? 'danger'
      : entry.security_level === 'warning'
        ? 'exposed'
        : 'safe',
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
    if (entry.exe_path) onAllowlist(entry.exe_path, entry.security_level !== 'safe');
  }
</script>

<tr class="group">
  <td>
    <div class="icon-cell" style={`border-color: hsl(${hue} 60% 45% / 0.45); color: hsl(${hue} 70% 72%)`}>
      {#if iconData}
        <img class="w-6 h-6 rounded-sm" src={iconData} alt="" />
      {:else}
        {initial}
      {/if}
    </div>
  </td>

  <td>
    <div class="row-name" title={entry.exe_path ?? entry.process_name}>{entry.process_name}</div>
    <div class="row-sub" title={entry.exe_path ?? ''}>
      {entry.pid ? `pid ${entry.pid}` : 'no pid'}{#if entry.is_elevated} · admin{/if}
    </div>
  </td>

  <td class="port-cell">{entry.local_port}</td>

  <td><span class="proto-badge">{proto}</span></td>

  <td class="state-cell">
    <span class={`badge ${isListener ? 'badge-safe' : 'badge-neutral'}`}>{stateLabel}</span>
  </td>

  <td>
    <div class="addr-cell" title={`${entry.local_addr}:${entry.local_port}`}>{entry.local_addr}</div>
    {#if remote}
      <div class="addr-cell remote" title={remote}>→ {remote}</div>
    {/if}
  </td>

  <td>
    <button
      class={`badge ${entry.security_level === 'danger' ? 'badge-danger' : entry.security_level === 'warning' ? 'badge-warning' : 'badge-safe'}`}
      onclick={handleTrust}
      title={entry.security_reasons.join('\n') || 'No findings'}
    >
      {securityLabel}
    </button>
    {#if otherReasons.length > 0}
      <div>
        {#each otherReasons.slice(0, 2) as reason (reason)}
          <span class="reason-chip" title={reason}>{shortReason(reason)}</span>
        {/each}
      </div>
    {/if}
  </td>

  <td class="text-right">
    <button class="row-action" onclick={handlePin} title="Pin this port">Pin</button>
    <button class="danger row-action" onclick={handleKill} title="Terminate process">Kill</button>
  </td>
</tr>
