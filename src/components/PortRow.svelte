<script lang="ts">
  import { getProcessIcon, killProcess } from '../lib/ipc';

  export let entry: any;
  export let onKill: (pid: number, startTime: number | null) => void = () => {};
  export let onPin: (protocol: string, localPort: number, processName: string) => void = () => {};

  let iconData: string | null = null;
  let iconLoaded = false;

  async function loadIcon() {
    if (!entry.icon_key || iconLoaded) return;
    iconLoaded = true;
    const data = await getProcessIcon(entry.icon_key);
    iconData = data;
  }

  function handleKill() {
    onKill(entry.pid ?? 0, entry.process_start_time ?? null);
  }

  function handlePin() {
    onPin(entry.protocol, entry.local_port, entry.process_name);
  }

  if (entry.icon_key) {
    loadIcon();
  }
</script>

<tr class="group hover:bg-slate-900/30 transition-colors">
  <td class="icon-cell p-0">
    {#if entry.icon_key && !iconLoaded}
      <div class="icon-cell">{entry.process_name.charAt(0).toUpperCase()}</div>
    {:else if iconData}
      <img class="w-8 h-8 rounded-sm" src={iconData} alt="" />
    {:else}
      <div class="icon-cell">{entry.process_name.charAt(0).toUpperCase()}</div>
    {/if}
  </td>
  <td class="w-48">
    <div class="font-medium text-slate-100">{entry.process_name}</div>
    {#if entry.exe_path}
      <div class="path-cell">{entry.exe_path}</div>
    {/if}
  </td>
  <td class="port-cell p-3 pr-4">{entry.local_port}</td>
  <td class="state-cell p-3 pr-4">
    <span class={`badge ${entry.state === 'Listen' ? 'badge-safe' : 'badge-warning'}`}>
      {entry.state}
    </span>
  </td>
  <td class="context-cell p-3 pr-4">{entry.display_context}</td>
  <td class="security-cell p-3 pr-4">
    <span class={`badge ${entry.security_level === 'danger' ? 'badge-danger' : entry.security_level === 'warning' ? 'badge-warning' : 'badge-safe'}`}>
      {entry.security_level}
    </span>
    {#if entry.security_reasons.length > 0}
      <div class="path-cell mt-1">{entry.security_reasons.join(', ')}</div>
    {/if}
  </td>
  <td class="p-3 pr-4 text-right">
    <button onclick={handlePin} class="text-xs font-medium text-accent hover:underline mr-2">Pin</button>
    <button onclick={handleKill} class="danger">Kill</button>
  </td>
</tr>
