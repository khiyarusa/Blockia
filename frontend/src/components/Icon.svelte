<script lang="ts">
  interface Props {
    name: string;
    size?: number;
    stroke?: number;
    label?: string;
  }
  let { name, size = 18, stroke = 1.7, label }: Props = $props();

  // Original Blockia SVG icon set (drawn for this repo, CC0). No emoji.
  const icons: Record<string, string> = {
    cube: `<path d="M12 2.8 20.4 7.4v9.2L12 21.2 3.6 16.6V7.4L12 2.8Z"/><path d="M3.8 7.5 12 12l8.2-4.5M12 12v9.1"/>`,
    item: `<path d="M12 3 19 7.2v8.1L12 20.5 5 15.3V7.2L12 3Z"/><path d="M12 3v9.2l7-4.9M12 12.2 5 7.3"/><path d="m12 7.2 2.1 2.2-2.1 2.4-2.1-2.4L12 7.2Z" fill="currentColor" stroke="none"/>`,
    block: `<path d="M4 7.5 12 3l8 4.5v9L12 21l-8-4.5v-9Z"/><path d="M4 7.5 12 12l8-4.5M12 12v9"/><path d="M8 5.2 16 9.7" opacity=".5"/>`,
    texture: `<path d="M14.8 4.6 19.4 9.2 9.2 19.4c-1.2 1.2-3.4 1.3-4.6.1-1.2-1.2-1.1-3.4.1-4.6L14.8 4.6Z"/><path d="m12.6 6.8 4.6 4.6M4.8 16.2c1.3.2 2.8 1.7 3 3M18.2 5.8l.9-.9a1.5 1.5 0 0 1 2.1 2.1l-.9.9"/>`,
    recipe: `<rect x="3.5" y="3.5" width="17" height="17" rx="3"/><path d="M9.2 3.8v16.4M14.8 3.8v16.4M3.8 9.2h16.4M3.8 14.8h16.4"/>`,
    history: `<path d="M4.2 12a7.8 7.8 0 1 0 2.4-5.6"/><path d="M4 4.8v4.4h4.4"/><path d="M12 7.8V12l2.8 1.7"/>`,
    export: `<path d="M12 3.5v10.8M8.2 10.7 12 14.5l3.8-3.8"/><path d="M4.5 15.2v3.3a1.5 1.5 0 0 0 1.5 1.5h12a1.5 1.5 0 0 0 1.5-1.5v-3.3"/>`,
    agent: `<path d="M12 3.2 13.8 9l5.8 1.8-5.8 1.8L12 18.4l-1.8-5.8L4.4 10.8 10.2 9 12 3.2Z"/><path d="m18.5 15.5.7 2 2 .7-2 .7-.7 2-.7-2-2-.7 2-.7.7-2Z" fill="currentColor" stroke="none"/>`,
    settings: `<path d="M4 7h9M17 7h3M4 17h3M11 17h9M4 12h5M13 12h7"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/><circle cx="11" cy="12" r="2"/>`,
    undo: `<path d="M8 5.5 4 9.5l4 4"/><path d="M4 9.5h9.2a5 5 0 0 1 0 10H10"/>`,
    redo: `<path d="m16 5.5 4 4-4 4"/><path d="M20 9.5h-9.2a5 5 0 0 0 0 10H14"/>`,
    save: `<path d="M5 4.5h11.5L19.5 7.5V19a1.5 1.5 0 0 1-1.5 1.5H6A1.5 1.5 0 0 1 4.5 19V6A1.5 1.5 0 0 1 6 4.5Z"/><path d="M8 4.8v5h7.2v-5M8 20.2v-6.5h8v6.5"/>`,
    close: `<path d="m6 6 12 12M18 6 6 18"/>`,
    plus: `<path d="M12 5v14M5 12h14"/>`,
    trash: `<path d="M4.5 7h15M9 7V4.8h6V7M6.5 7l.9 12.2a1.5 1.5 0 0 0 1.5 1.4h6.2a1.5 1.5 0 0 0 1.5-1.4L17.5 7M10 11v5.5M14 11v5.5"/>`,
    check: `<path d="m5 12.5 4.5 4.5L19 7.5"/>`,
    warning: `<path d="M12 4 21 19.5H3L12 4Z"/><path d="M12 9.5v4.8M12 17.2v.3"/>`,
    info: `<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.2M12 7.8v.3"/>`,
    palette: `<path d="M12 3.5a8.5 8.5 0 1 0 0 17c1.4 0 2.3-.9 2.3-2 0-.7-.3-1.2-.3-1.8 0-1 .8-1.8 1.9-1.8h1.7a2.9 2.9 0 0 0 2.9-2.9A8.5 8.5 0 0 0 12 3.5Z"/><circle cx="7.8" cy="11.2" r="1" fill="currentColor" stroke="none"/><circle cx="10.2" cy="7.6" r="1" fill="currentColor" stroke="none"/><circle cx="14.2" cy="7.4" r="1" fill="currentColor" stroke="none"/><circle cx="16.9" cy="10.3" r="1" fill="currentColor" stroke="none"/>`,
    pencil: `<path d="m4.5 19.5.9-4.4L16.7 3.8a1.8 1.8 0 0 1 2.5 0l1 1a1.8 1.8 0 0 1 0 2.5L8.9 18.6l-4.4.9Z"/><path d="m14.8 5.7 3.5 3.5"/>`,
    fill: `<path d="m11 4 7.5 7.5-6.8 6.8a1.7 1.7 0 0 1-2.4 0l-5.1-5.1a1.7 1.7 0 0 1 0-2.4L11 4Z"/><path d="m7.4 7.6-3.2 3.2M19.5 15.5c1 1.6 1 3.5 0 4.4-.8.8-2.4.8-3.2 0-.9-.9-.9-2.8.1-4.4l1.5-2.3 1.6 2.3Z" fill="currentColor" stroke="none"/>`,
    line: `<path d="m5 19 14-14"/><circle cx="5" cy="19" r="1.5" fill="currentColor" stroke="none"/><circle cx="19" cy="5" r="1.5" fill="currentColor" stroke="none"/>`,
    rect: `<rect x="4.5" y="6" width="15" height="12" rx="1.5" stroke-dasharray="2.5 2"/>`,
    eyedropper: `<path d="m14.5 4.5 5 5M4 20l1.2-4.6L15.8 4.8a2 2 0 0 1 2.8 0l.6.6a2 2 0 0 1 0 2.8L8.6 18.8 4 20Z"/><path d="m13 7.6 3.4 3.4"/>`,
    mirror: `<path d="M12 3.5v17" stroke-dasharray="2.5 2.5"/><path d="M9 7.5 4.5 12 9 16.5V7.5ZM15 7.5 19.5 12 15 16.5V7.5Z"/>`,
    sparkle: `<path d="M11 3.5 12.6 8.4 17.5 10l-4.9 1.6L11 16.5l-1.6-4.9L4.5 10l4.9-1.6L11 3.5Z"/><path d="m18 14 .9 2.6 2.6.9-2.6.9L18 21l-.9-2.6-2.6-.9 2.6-.9L18 14Z"/>`,
    light: `<circle cx="12" cy="12" r="3.6"/><path d="M12 3.2v2.1M12 18.7v2.1M3.2 12h2.1M18.7 12h2.1M5.8 5.8l1.5 1.5M16.7 16.7l1.5 1.5M18.2 5.8l-1.5 1.5M7.3 16.7l-1.5 1.5"/>`,
    play: `<path d="M7.5 4.8v14.4L19 12 7.5 4.8Z" fill="currentColor" stroke="none"/>`,
    stop: `<rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor" stroke="none"/>`,
    folder: `<path d="M3.8 7.2a1.7 1.7 0 0 1 1.7-1.7h4l2 2.2h7a1.7 1.7 0 0 1 1.7 1.7v8.9a1.7 1.7 0 0 1-1.7 1.7H5.5a1.7 1.7 0 0 1-1.7-1.7V7.2Z"/>`,
    keyboard: `<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M6.5 10h1M10 10h1M13.5 10h1M17 10h1M6.5 13.5h1M10 13.5h1M13.5 13.5h4"/>`,
    shield: `<path d="M12 3.2 19.5 6v6.2c0 4.2-3.2 7.2-7.5 8.6-4.3-1.4-7.5-4.4-7.5-8.6V6L12 3.2Z"/><path d="m8.8 12 2.2 2.2 4.2-4.4"/>`,
    key: `<circle cx="8.2" cy="15.8" r="3.3"/><path d="m10.6 13.4 8.2-8.2M16.2 7.8l2.3 2.3M13.8 10.2l2.3 2.3"/>`,
    search: `<circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5 5"/>`,
    eye: `<path d="M2.8 12S6.2 6.2 12 6.2 21.2 12 21.2 12 17.8 17.8 12 17.8 2.8 12 2.8 12Z"/><circle cx="12" cy="12" r="2.6"/>`,
    chevron: `<path d="m8 10 4 4 4-4"/>`,
    external: `<path d="M13 5h6v6M19 5l-8 8M11 6H6a1.5 1.5 0 0 0-1.5 1.5v10A1.5 1.5 0 0 0 6 19h10a1.5 1.5 0 0 0 1.5-1.5V13"/>`,
    refresh: `<path d="M19.5 8.5V4.2M19.5 8.5h-4.3M19.3 8.7A8 8 0 1 0 20 14"/><path d="M19.5 8.5 15.2 8.5"/>`,
    sword: `<path d="m19.8 4.2-2.9 2.9-8.6 8.6-2.2-.6 6.7-8.1 6.1-2.3Z"/><path d="m14 10.2 2.2 2.2M8.3 15.7l-2.6 2.6M4.8 14.4l4.8 4.8M6.1 16.9l1.7 1.7"/>`,
    armor: `<path d="M12 3.2c1.8 1.3 3.6 1.8 5.4 1.6l1.2 5.4c.5 4.9-1.7 8.3-6.6 10.6-4.9-2.3-7.1-5.7-6.6-10.6l1.2-5.4c1.8.2 3.6-.3 5.4-1.6Z"/><path d="M8.4 9.8h7.2M12 6.4v10.8"/>`,
    model: `<path d="M4 8.5 12 4l8 4.5-8 4.5-8-4.5Z"/><path d="M4 8.5v7L12 20l8-4.5v-7M12 13v7"/><path d="M8 6.2 16 10.8" opacity=".55"/>`,
    loot: `<path d="M4 8.5h16v10.2a1.3 1.3 0 0 1-1.3 1.3H5.3A1.3 1.3 0 0 1 4 18.7V8.5Z"/><path d="M4.5 8.5 6.4 5.2h11.2l1.9 3.3M4 12.2h16M10.4 12.2v2.8h3.2v-2.8"/>`,
    tag: `<path d="M3.8 11.2V4.6a.8.8 0 0 1 .8-.8h6.6l8.9 8.9a1 1 0 0 1 0 1.4l-6.2 6.2a1 1 0 0 1-1.4 0l-8.7-8.7Z"/><circle cx="8.1" cy="8.1" r="1.3" fill="currentColor" stroke="none"/>`,
    moon: `<path d="M19 14.5A8 8 0 0 1 9.5 5a7.9 7.9 0 1 0 9.5 9.5Z"/>`,
    book: `<path d="M4.5 5.5A2 2 0 0 1 6.5 3.5H19v15H6.5a2 2 0 0 0-2 2v-15ZM4.5 18.5A2 2 0 0 1 6.5 16.5H19"/>`,
    tabs: `<rect x="3.5" y="5" width="17" height="5" rx="1.6"/><path d="M5 10v3.2a1.4 1.4 0 0 0 1.4 1.4h11.2A1.4 1.4 0 0 0 19 13.2V10M7.5 17.8h9"/>`,
    mob: `<path d="M5 8.4 12 4l7 4.4v7.2L12 20l-7-4.4V8.4Z"/><path d="M9 10.4v2.2M15 10.4v2.2M9.5 15.6v1.4M14.5 15.6v1.4M12 12.6v1.8"/><path d="M5.2 8.6 2.8 7.2M18.8 8.6l2.4-1.4" opacity=".6"/>`,
    biome: `<path d="M3.2 18.8 9 8.4l3.2 5.2L14.6 10l6.2 8.8H3.2Z"/><circle cx="17.4" cy="6.2" r="1.8"/><path d="M7.4 18.8v-3.1M5.7 17.2l1.7-1.5 1.7 1.5"/>`,
    feature: `<path d="M12 3.2 18.5 7v7.2L12 20.8 5.5 14.2V7L12 3.2Z"/><path d="M8.4 12.8 12 9l3.6 3.8-3.6 3.7-3.6-3.7Z" fill="currentColor" stroke="none" opacity=".75"/><path d="M5.8 7.2 12 11l6.2-3.8M12 11v9.4"/>`,
    structure: `<path d="M3.5 19.5h17M5 19.5V9.5l7-5 7 5v10M9 19.5v-5h6v5M9.5 11.2h1.5M13 11.2h1.5"/><path d="M8 9.5h8"/>`,
    enchant: `<path d="M6 3.8h12v16.4H6z"/><path d="M9 3.8v16.4"/><path d="M12.4 8.2 13.4 11l2.8 1-2.8 1-1 2.8-1-2.8-2.8-1 2.8-1 1-2.8Z" fill="currentColor" stroke="none" opacity=".8"/>`,
    effect: `<path d="M9.5 3.5h5M10.5 3.5v5.2L5.2 17.8a2.3 2.3 0 0 0 2 3.2h9.6a2.3 2.3 0 0 0 2-3.2l-5.3-9.1V3.5"/><path d="M7.8 14.8h8.4"/><circle cx="10.4" cy="17.2" r="1" fill="currentColor" stroke="none"/><circle cx="14" cy="16.2" r=".8" fill="currentColor" stroke="none"/>`,
    particle: `<path d="M12 3.2 13.4 8l4.8 1.4-4.8 1.4L12 15.6l-1.4-4.8L5.8 9.4 10.6 8 12 3.2Z"/><path d="M18 14.4l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8.8-2.2ZM6 15l.6 1.7 1.7.6-1.7.6L6 19.6l-.6-1.7-1.7-.6 1.7-.6L6 15Z"/>`,
    sound: `<path d="M4 9.5v5h3l4 3.2V6.3L7 9.5H4Z"/><path d="M14.5 8.2a5 5 0 0 1 0 7.6M17 6a8 8 0 0 1 0 12"/>`,
    gui: `<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 8.2h18M7 12h4M7 15h6M14 12h3"/>`,
    java: `<path d="M9.5 3.5h5l4.2 4.2v11.8a1 1 0 0 1-1 1H6.3a1 1 0 0 1-1-1V4.5a1 1 0 0 1 1-1h3.2Z"/><path d="M14.5 3.5v4.2h4.2M9 11.2c-.8.7-1.2 1.5-1.2 2.4M14.8 10.5c.8.7 1.2 1.5 1.2 2.4M9.5 16.8c1.7.8 3.3.8 5 0" opacity=".75"/>`,
    config: `<path d="M4 7h16M4 12h16M4 17h16" opacity=".4"/><circle cx="8" cy="7" r="2.1"/><circle cx="15" cy="12" r="2.1"/><circle cx="10" cy="17" r="2.1"/><path d="M18.5 4.2v2.2M17.4 5.3h2.2" opacity=".8"/>`,
    speed: `<path d="M4 16a8 8 0 1 1 16 0"/><path d="M12 12l4-4"/><circle cx="12" cy="12" r="1.4"/><path d="M5 19h14" opacity=".55"/>`,
    share: `<circle cx="6" cy="12" r="2.4"/><circle cx="17" cy="6" r="2.4"/><circle cx="17" cy="18" r="2.4"/><path d="M8.2 10.8l6.6-3.6M8.2 13.2l6.6 3.6"/>`,
    upload: `<path d="M12 16V4M7.8 8.2 12 4l4.2 4.2"/><path d="M4 15v5h16v-5"/>`,
    import: `<path d="M12 3v12M7.5 10.5 12 15l4.5-4.5"/><path d="M4 17v2.5h16V17"/>`,
    wrench: `<path d="M14.7 6.3a4 4 0 0 0-5.4 5.4L4 17l3 3 5.3-5.3a4 4 0 0 0 5.4-5.4l-2.4 2.4-2.2-.5-.5-2.2 2.4-2.7Z"/>`,
    dimension: `<circle cx="12" cy="12" r="8.2"/><path d="M3.8 12h16.4M12 3.8c2.6 2.4 3.8 5.2 3.8 8.2S14.6 17.8 12 20.2M12 3.8C9.4 6.2 8.2 9 8.2 12s1.2 5.8 3.8 8.2"/><path d="M17.4 4.4a1.6 1.6 0 1 0 0 .1" fill="currentColor" stroke="none"/>`,
    advancement: `<path d="M8 3.4h8v3.2a4 4 0 0 1-8 0V3.4Z"/><path d="M8 5H5.2v1.6A3 3 0 0 0 8 9.5M16 5h2.8v1.6A3 3 0 0 1 16 9.5"/><path d="M12 10.6v4.2M8.6 20.4h6.8M9.4 17.8h5.2l.8 2.6H8.6l.8-2.6Z"/><path d="m12 11.6 1 1.9 2.1.3-1.5 1.5.4 2.1-2-1.1-2 1.1.4-2.1-1.5-1.5 2.1-.3 1-1.9Z" fill="currentColor" stroke="none" opacity=".7"/>`,
    command: `<rect x="3" y="4.5" width="18" height="15" rx="2.5"/><path d="m7.2 9.2 3 2.8-3 2.8M12.8 15h4"/><path d="M3.5 7.8h17" opacity=".45"/>`,
    fluid: `<path d="M12 3.2c2.8 3.5 5.2 6.4 5.2 9.7a5.2 5.2 0 0 1-10.4 0c0-3.3 2.4-6.2 5.2-9.7Z"/><path d="M8.6 13.2c.3 1.7 1.6 2.9 3.3 3.1"/><path d="M5.2 19.9c1.3-.8 2.2-.8 3.5 0s2.2.8 3.5 0 2.2-.8 3.5 0 2.2.8 3.5 0" opacity=".65"/>`,
    crop: `<path d="M12 20.5V9.2M12 13.4c-2.8.2-5-1.6-5.4-4.4 2.8-.3 5 1.4 5.4 4.4ZM12 16.2c2.6.1 4.8-1.5 5.2-4.1-2.6-.2-4.7 1.4-5.2 4.1Z"/><path d="M8.2 20.5h7.6M9.4 20.5l.4-2.8h4.4l.4 2.8"/><path d="M12 9.2c-1.7-1.8-1.8-4 .2-5.7 1.9 1.8 1.7 4-.2 5.7Z" fill="currentColor" stroke="none" opacity=".75"/>`,
    machine: `<path d="M5 8.2h14a1.5 1.5 0 0 1 1.5 1.5v5.6a1.5 1.5 0 0 1-1.5 1.5H5a1.5 1.5 0 0 1-1.5-1.5v-5.6A1.5 1.5 0 0 1 5 8.2Z"/><path d="M7 8.2V6.4A2.4 2.4 0 0 1 9.4 4h5.2A2.4 2.4 0 0 1 17 6.4v1.8M6.5 12h4M13.5 12h4M6.5 14.8h11"/>`,
    redstone: `<path d="M13.5 3.2 6.8 13h4.7l-.8 7.8L17.2 11h-4.8l1.1-7.8Z"/><path d="M4 19.5h4M16 4.5h4" opacity=".5"/>`,
    gametest: `<path d="M6 4h12v16H6z"/><path d="m9 9 2 2-2 2M13 13h3" opacity=".7"/>`,
    crash: `<path d="M12 3 3.5 19h17L12 3Z"/><path d="M12 9v4.5M12 16.5h.01"/>`,
    target: `<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.4"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>`,
    profession: `<path d="M12 3.2a3.4 3.4 0 0 0-3.4 3.4c0 1 .4 1.9 1 2.5L5.4 12v3.2h13.2V12l-4.2-2.9c.6-.6 1-1.5 1-2.5A3.4 3.4 0 0 0 12 3.2Z"/><path d="M8.2 15.2h7.6V19H8.2zM4 19h16" opacity=".55"/>`,
  };
</script>

<svg
  viewBox="0 0 24 24"
  width={size}
  height={size}
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden={label ? undefined : 'true'}
  aria-label={label}
  role={label ? 'img' : undefined}
>
  {@html icons[name] ?? icons.cube}
</svg>

<style>
  svg {
    display: block;
    flex: 0 0 auto;
  }
</style>
