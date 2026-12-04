<script lang="ts">
  type Shape = { t: 'path' | 'circle' | 'rect' | 'line'; a: Record<string, string | number> };

  let {
    name,
    size = 16,
    strokeWidth = 1.75,
    class: className = '',
  }: { name: string; size?: number; strokeWidth?: number; class?: string } = $props();

  const icons: Record<string, Shape[]> = {
    search: [
      { t: 'circle', a: { cx: 11, cy: 11, r: 7 } },
      { t: 'path', a: { d: 'M16.7 16.7 21 21' } },
    ],
    x: [{ t: 'path', a: { d: 'M6 6l12 12M18 6 6 18' } }],
    refresh: [
      { t: 'path', a: { d: 'M21 12a9 9 0 1 1-2.64-6.36' } },
      { t: 'path', a: { d: 'M21 4v5h-5' } },
    ],
    shield: [
      { t: 'path', a: { d: 'M12 3.5 19 6v5.2c0 4.3-2.9 7.3-7 9.3-4.1-2-7-5-7-9.3V6l7-2.5Z' } },
      { t: 'path', a: { d: 'm9.2 11.8 2 2 3.7-3.8' } },
    ],
    pin: [
      { t: 'path', a: { d: 'M12 17.5V22' } },
      { t: 'path', a: { d: 'M9 2.5h6l-1 6 4 4H6l4-4-1-6Z' } },
    ],
    power: [
      { t: 'path', a: { d: 'M12 3v9' } },
      { t: 'path', a: { d: 'M6.4 6.4a8 8 0 1 0 11.2 0' } },
    ],
    layers: [
      { t: 'path', a: { d: 'm12 3 9 5-9 5-9-5 9-5Z' } },
      { t: 'path', a: { d: 'm3 13 9 5 9-5' } },
    ],
    sort: [
      { t: 'path', a: { d: 'm8 9 4-4 4 4' } },
      { t: 'path', a: { d: 'm8 15 4 4 4-4' } },
    ],
    'arrow-up': [
      { t: 'path', a: { d: 'M12 19V5' } },
      { t: 'path', a: { d: 'm6 11 6-6 6 6' } },
    ],
    'arrow-down': [
      { t: 'path', a: { d: 'M12 5v14' } },
      { t: 'path', a: { d: 'm6 13 6 6 6-6' } },
    ],
    port: [
      { t: 'rect', a: { x: 3, y: 7, width: 18, height: 10, rx: 2 } },
      { t: 'path', a: { d: 'M7 12h.01M11 12h.01M15 12h.01' } },
    ],
    activity: [{ t: 'path', a: { d: 'M3 12h4l3-8 4 16 3-8h4' } }],
    alert: [
      { t: 'path', a: { d: 'M12 9v4M12 17h.01' } },
      { t: 'path', a: { d: 'M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z' } },
    ],
    lock: [
      { t: 'rect', a: { x: 4, y: 11, width: 16, height: 10, rx: 2 } },
      { t: 'path', a: { d: 'M8 11V7a4 4 0 0 1 8 0v4' } },
    ],
    check: [{ t: 'path', a: { d: 'M4 12l5 5L20 6' } }],
    'chevron-right': [{ t: 'path', a: { d: 'm9 6 6 6-6 6' } }],
  };

  const shapes = $derived(icons[name] ?? []);
</script>

<svg
  class={className}
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"
>
  {#each shapes as shape}
    {#if shape.t === 'path'}
      <path {...shape.a} />
    {:else if shape.t === 'circle'}
      <circle {...shape.a} />
    {:else if shape.t === 'rect'}
      <rect {...shape.a} />
    {:else}
      <line {...shape.a} />
    {/if}
  {/each}
</svg>
