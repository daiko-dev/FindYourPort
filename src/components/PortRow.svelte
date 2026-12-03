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

  // Cargar ícono al montar
  if (entry.icon_key) {
    loadIcon();
  }
</script>

<tr class="group hover:bg-slate-800/50 transition">
  <td class="p-3 pl-2 pr-4">
    {#if entry.icon_key && !iconLoaded}
      <div class="w-8 h-8 rounded flex items-center justify-center bg-slate-800 text-slate-400 text-xs font-mono">
        {entry.process_name.charAt(0).toUpperCase()}
      </div>
    {:else if iconData}
      <img class="w-8 h-8 rounded" src={iconData} alt="" />
    {:else}
      <div class="w-8 h-8 rounded flex items-center justify-center bg-slate-800 text-slate-400 text-xs font-mono">
        {entry.process_name.charAt(0).toUpperCase()}
      </div>
    {/if}
  </td>
  <td class="p-3 pr-4">
    <div class="text-sm font-medium text-slate-200">{entry.process_name}</div>
    {#if entry.exe_path}
      <div class="text-xs text-slate-500 truncate max-w-[200px]">{entry.exe_path}</div>
    {/if}
  </td>
  <td class="p-3 pr-4">
    <span class="text-sm font-mono font-bold text-blue-400 bg-blue-900/20 px-2 py-1 rounded border border-blue-500/30">
      {entry.local_port}
    </span>
  </td>
  <td class="p-3 pr-4">
    <span class={`
      text-xs font-medium px-2 py-1 rounded border
      ${entry.state === 'Listen'
        ? 'bg-emerald-900/20 text-emerald-400 border-emerald-500/30'
        : 'bg-blue-900/20 text-blue-400 border-blue-500/30'
      }`}>
      {entry.state}
    </span>
  </td>
  <td class="p-3 pr-4">
    <div class="text-sm text-slate-200 truncate max-w-[200px]">{entry.display_context}</div>
  </td>
  <td class="p-3 pr-4">
    <span class={`
      text-xs font-medium px-2 py-1 rounded border
      ${entry.security_level === 'danger'
        ? 'bg-red-900/20 text-red-400 border-red-500/30'
        : entry.security_level === 'warning'
        ? 'bg-yellow-900/20 text-yellow-400 border-yellow-500/30'
        : 'bg-emerald-900/20 text-emerald-400 border-emerald-500/30'
      }`}>
      {entry.security_level}
    </span>
    {#if entry.security_reasons.length > 0}
      <div class="text-xs text-slate-500 mt-1 truncate max-w-[200px]">
        {entry.security_reasons.join(', ')}
      </div>
    {/if}
  </td>
  <td class="p-3 pr-4 text-right">
    <button
      onclick={handlePin}
      class="px-3 py-1.5 rounded bg-blue-900/20 text-blue-400 hover:bg-blue-900/50 hover:text-blue-300 text-xs font-medium border border-blue-500/30 transition mr-2"
    >
      Pin
    </button>
    <button
      onclick={handleKill}
      class="px-3 py-1.5 rounded bg-red-900/20 text-red-400 hover:bg-red-900/50 hover:text-red-300 text-xs font-medium border border-red-500/30 transition"
    >
      Kill
    </button>
  </td>
</tr>
