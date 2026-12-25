<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { TextureNode } from '../lib/types';
  import Icon from './Icon.svelte';

  type Tool = 'pencil' | 'fill' | 'line' | 'rect' | 'eyedropper';
  type Rgba = [number, number, number, number];

  interface Palette {
    name: string;
    colors: string[];
  }

  const palettes: Palette[] = [
    { name: 'اخگر', colors: ['#26120c', '#3a2b27', '#5c2212', '#ff802c', '#ffd67a'] },
    { name: 'سنگ', colors: ['#1b1f27', '#2e3440', '#4b5563', '#7b8798', '#c2ccd9'] },
    { name: 'چوب', colors: ['#2b1a10', '#4a2c18', '#6f4324', '#94603a', '#c08a58'] },
    { name: 'فلز', colors: ['#1c2430', '#344254', '#556a85', '#93a9c4', '#e3eefc'] },
    { name: 'برگ', colors: ['#102419', '#1c4429', '#2f6b3a', '#4f9451', '#9acb75'] },
    { name: 'یاقوت', colors: ['#2a0d12', '#5c1420', '#a11f33', '#e14357', '#ffb3c0'] }
  ];

  const tools: { id: Tool; icon: string; label: string }[] = [
    { id: 'pencil', icon: 'pencil', label: 'مداد' },
    { id: 'fill', icon: 'fill', label: 'پر کردن' },
    { id: 'line', icon: 'line', label: 'خط' },
    { id: 'rect', icon: 'rect', label: 'مستطیل' },
    { id: 'eyedropper', icon: 'eyedropper', label: 'رنگ‌بردار' }
  ];

  const generators: { id: string; label: string; icon: string }[] = [
    { id: 'ore', label: 'سنگ معدنی', icon: 'sparkle' },
    { id: 'planks', label: 'تخته', icon: 'block' },
    { id: 'stone', label: 'سنگ', icon: 'cube' },
    { id: 'metal', label: 'فلز', icon: 'shield' },
    { id: 'leaves', label: 'برگ', icon: 'texture' }
  ];

  let canvasEl: HTMLCanvasElement | undefined = $state();
  let tool = $state<Tool>('pencil');
  let mirror = $state(false);
  let color = $state('#ffd67a');
  let paletteIndex = $state(0);
  let advancedOpen = $state(false);
  let generator = $state('ore');
  let seed = $state(7);
  let newTexName = $state('');
  let newTexSize = $state(16);
  let provAuthor = $state('');
  let provLicense = $state('CC-BY-4.0');
  let provNote = $state('');
  let draftVersion = $state(0);
  let draft: Uint8ClampedArray | null = null;
  let pending = false;
  let strokeMap = new Map<string, Rgba>();
  let strokeBase: Uint8ClampedArray | null = null;
  let dragStart: { x: number; y: number } | null = null;
  let dragging = false;

  const textures = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<typeof n, { kind: 'texture' }> => n.kind === 'texture')
  );

  function resolveTexture(): TextureNode | null {
    if (!app.snapshot) return null;
    const node = app.selectedNode();
    if (!node) return textures[0] ?? null;
    if (node.kind === 'texture') return node;
    if (node.kind === 'item' || node.kind === 'block') {
      if (node.textureRef) {
        const t = app.snapshot.project.nodes[node.textureRef];
        if (t && t.kind === 'texture') return t;
      }
    }
    if (node.kind === 'recipe' && node.result) {
      const res = app.snapshot.project.nodes[node.result];
      const ref = res && (res.kind === 'item' || res.kind === 'block') ? res.textureRef : null;
      if (ref) {
        const t = app.snapshot.project.nodes[ref];
        if (t && t.kind === 'texture') return t;
      }
    }
    return textures[0] ?? null;
  }

  const tex = $derived(resolveTexture());
  const size = $derived(tex?.size ?? 16);

  function hexToRgba(hex: string): Rgba {
    const h = hex.replace('#', '');
    const r = parseInt(h.slice(0, 2), 16) || 0;
    const g = parseInt(h.slice(2, 4), 16) || 0;
    const b = parseInt(h.slice(4, 6), 16) || 0;
    // Keep the painted pixel opaque but preserve existing alpha if needed by caller.
    return [r, g, b, 255];
  }

  function rgbaToHex(rgba: Rgba): string {
    const p = (n: number) => n.toString(16).padStart(2, '0');
    return `#${p(rgba[0])}${p(rgba[1])}${p(rgba[2])}`;
  }

  function bumpDraft() {
    untrack(() => {
      draftVersion = draftVersion + 1;
    });
  }

  function syncDraft(force = false) {
    if (!tex) {
      draft = null;
      bumpDraft();
      return;
    }
    if (!force && (dragging || pending)) return;
    draft = new Uint8ClampedArray(tex.pixels);
    bumpDraft();
  }

  $effect(() => {
    const rev = app.snapshot?.revision;
    const uuid = tex?.uuid;
    const pixelsLen = tex?.pixels.length;
    void rev;
    void uuid;
    void pixelsLen;
    syncDraft();
    if (tex) {
      provAuthor = tex.provenance.author;
      provLicense = tex.provenance.license;
      provNote = tex.provenance.note;
    }
  });

  function drawCanvas() {
    if (!canvasEl || !draft || !tex) return;
    const s = tex.size;
    if (canvasEl.width !== s) canvasEl.width = s;
    if (canvasEl.height !== s) canvasEl.height = s;
    const ctx = canvasEl.getContext('2d');
    if (!ctx) return;
    const img = new ImageData(new Uint8ClampedArray(draft), s, s);
    ctx.putImageData(img, 0, 0);
  }

  $effect(() => {
    void draftVersion;
    drawCanvas();
  });

  function cellAt(ev: PointerEvent): { x: number; y: number } | null {
    if (!canvasEl || !tex) return null;
    const rect = canvasEl.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return null;
    const x = Math.floor(((ev.clientX - rect.left) / rect.width) * tex.size);
    const y = Math.floor(((ev.clientY - rect.top) / rect.height) * tex.size);
    if (x < 0 || y < 0 || x >= tex.size || y >= tex.size) return null;
    return { x, y };
  }

  function addCell(map: Map<string, Rgba>, x: number, y: number, rgba: Rgba, s: number) {
    const put = (px: number, py: number) => {
      map.set(`${px},${py}`, rgba);
      if (draft) {
        const idx = (py * s + px) * 4;
        draft[idx] = rgba[0];
        draft[idx + 1] = rgba[1];
        draft[idx + 2] = rgba[2];
        draft[idx + 3] = 255;
      }
    };
    if (x < 0 || y < 0 || x >= s || y >= s) return;
    put(x, y);
    if (mirror) {
      const mx = s - 1 - x;
      if (mx !== x) put(mx, y);
    }
  }

  function pixelsForTool(start: { x: number; y: number }, end: { x: number; y: number }, s: number): { x: number; y: number }[] {
    const out: { x: number; y: number }[] = [];
    if (tool === 'line') {
      let x0 = start.x;
      let y0 = start.y;
      const x1 = end.x;
      const y1 = end.y;
      const dx = Math.abs(x1 - x0);
      const dy = Math.abs(y1 - y0);
      const sx = x0 < x1 ? 1 : -1;
      const sy = y0 < y1 ? 1 : -1;
      let err = dx - dy;
      while (true) {
        out.push({ x: x0, y: y0 });
        if (x0 === x1 && y0 === y1) break;
        const e2 = err * 2;
        if (e2 > -dy) {
          err -= dy;
          x0 += sx;
        }
        if (e2 < dx) {
          err += dx;
          y0 += sy;
        }
      }
    } else if (tool === 'rect') {
      const x0 = Math.min(start.x, end.x);
      const x1 = Math.max(start.x, end.x);
      const y0 = Math.min(start.y, end.y);
      const y1 = Math.max(start.y, end.y);
      for (let x = x0; x <= x1; x++) {
        out.push({ x, y: y0 });
        if (y1 !== y0) out.push({ x, y: y1 });
      }
      for (let y = y0; y <= y1; y++) {
        out.push({ x: x0, y });
        if (x1 !== x0) out.push({ x: x1, y });
      }
      void s;
    }
    return out;
  }

  function floodFill(sx: number, sy: number, rgba: Rgba) {
    if (!tex || !draft) return;
    const s = tex.size;
    const idx0 = (sy * s + sx) * 4;
    const target: Rgba = [draft[idx0], draft[idx0 + 1], draft[idx0 + 2], draft[idx0 + 3]];
    if (target[0] === rgba[0] && target[1] === rgba[1] && target[2] === rgba[2] && target[3] === 255) return;
    const visited = new Set<number>();
    const stack: number[] = [sy * s + sx];
    const map = new Map<string, Rgba>();
    while (stack.length) {
      const p = stack.pop()!;
      if (visited.has(p)) continue;
      visited.add(p);
      const x = p % s;
      const y = Math.floor(p / s);
      const idx = p * 4;
      if (draft[idx] !== target[0] || draft[idx + 1] !== target[1] || draft[idx + 2] !== target[2] || draft[idx + 3] !== target[3]) {
        continue;
      }
      addCell(map, x, y, rgba, s);
      if (x > 0) stack.push(p - 1);
      if (x < s - 1) stack.push(p + 1);
      if (y > 0) stack.push(p - s);
      if (y < s - 1) stack.push(p + s);
    }
    applyMapAndCommit(map, s);
  }

  async function commitMap(map: Map<string, Rgba>) {
    if (!tex || map.size === 0) return;
    const pixels = [...map.entries()].map(([key, rgba]) => {
      const [x, y] = key.split(',').map(Number);
      return { x, y, rgba };
    });
    bumpDraft();
    pending = true;
    await app.runCommand({ cmd: 'PaintTexturePixels', uuid: tex.uuid, pixels });
    pending = false;
    syncDraft(true);
  }

  function applyMapAndCommit(map: Map<string, Rgba>, s: number) {
    bumpDraft();
    void commitMap(map);
    void s;
  }

  function onPointerDown(ev: PointerEvent) {
    if (!tex || !draft) return;
    const cell = cellAt(ev);
    if (!cell) return;
    const s = tex.size;
    const rgba = hexToRgba(color);
    if (tool === 'eyedropper') {
      const idx = (cell.y * s + cell.x) * 4;
      color = rgbaToHex([draft[idx], draft[idx + 1], draft[idx + 2], 255]);
      return;
    }
    canvasEl?.setPointerCapture(ev.pointerId);
    if (tool === 'fill') {
      floodFill(cell.x, cell.y, rgba);
      bumpDraft();
      return;
    }
    dragging = true;
    dragStart = cell;
    strokeMap = new Map();
    strokeBase = new Uint8ClampedArray(draft);
    addCell(strokeMap, cell.x, cell.y, rgba, s);
    bumpDraft();
  }

  function onPointerMove(ev: PointerEvent) {
    if (!dragging || !tex || !draft || !dragStart) return;
    const cell = cellAt(ev);
    if (!cell) return;
    const s = tex.size;
    const rgba = hexToRgba(color);
    if (tool === 'pencil') {
      addCell(strokeMap, cell.x, cell.y, rgba, s);
      bumpDraft();
    } else if (tool === 'line' || tool === 'rect') {
      if (strokeBase) draft.set(strokeBase);
      strokeMap = new Map();
      for (const p of pixelsForTool(dragStart, cell, s)) addCell(strokeMap, p.x, p.y, rgba, s);
      bumpDraft();
    }
  }

  function onPointerUp(ev: PointerEvent) {
    if (!dragging) return;
    dragging = false;
    if (canvasEl?.hasPointerCapture(ev.pointerId)) canvasEl.releasePointerCapture(ev.pointerId);
    const map = strokeMap;
    strokeMap = new Map();
    dragStart = null;
    strokeBase = null;
    bumpDraft();
    void commitMap(map);
  }

  function pickTexture(uuid: string) {
    app.select(uuid, 'painter');
  }

  async function beautify() {
    if (!tex) return;
    await app.runCommand({ cmd: 'ShadeTexture', uuid: tex.uuid, strength: 1 });
    app.notify('ok', 'یه کم سایه و نور به بافت اضافه شد.');
  }

  async function generate() {
    if (!tex) return;
    const palette = palettes[paletteIndex].colors;
    const ok = await app.runCommand({
      cmd: 'GenerateTexture',
      uuid: tex.uuid,
      generator,
      seed: Math.max(0, Math.floor(Number(seed) || 1)),
      palette
    });
    if (ok) app.notify('ok', 'بافت خودکار ساخته شد. می‌تونی با مداد تغییرش بدی.');
  }

  async function saveProvenance() {
    if (!tex) return;
    const ok = await app.runCommand({
      cmd: 'SetTextureProvenance',
      uuid: tex.uuid,
      provenance: {
        source: tex.provenance.source,
        author: provAuthor,
        license: provLicense,
        url: tex.provenance.url,
        date: tex.provenance.date,
        note: provNote
      }
    });
    if (ok) app.notify('ok', 'منبع و مجوز بافت ثبت شد.');
  }

  async function createTexture() {
    if (!app.snapshot) return;
    const name = newTexName.trim() || `بافت ${textures.length + 1}`;
    const sug = await api.suggestId(name, 'texture');
    const made = await app.runCommand({
      cmd: 'CreateTexture',
      id: sug.suggestion,
      size: newTexSize,
      fillRgba: hexToRgba(palettes[paletteIndex].colors[1]),
      provenance: null
    });
    if (made && made.createdNodes.length > 0) {
      app.select(made.createdNodes[0], 'painter');
      newTexName = '';
      app.notify('ok', 'بافت نو ساخته شد؛ حالا رنگش کن.');
    }
  }

  function randomSeed() {
    seed = Math.floor(Math.random() * 9000) + 100;
  }

  function faNum(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  function provenanceSummary(t: TextureNode): string {
    if (t.provenance.source.startsWith('procedural')) return 'تولید خودکار';
    if (t.provenance.source === 'painted') return 'دست‌ساز';
    return t.provenance.source;
  }
</script>

<div class="painter">
  {#if !tex}
    <div class="empty">
      <Icon name="texture" size={26} />
      <h3>هنوز بافتی نداری</h3>
      <p>یه بافت کوچیک بساز تا روش بکشی.</p>
      <button class="btn primary" onclick={() => createTexture()}>
        <Icon name="plus" size={15} />
        بافت نو
      </button>
    </div>
  {:else}
    <div class="top-line">
      <div class="tex-select grow">
        <select
          class="select"
          value={tex.uuid}
          onchange={(e) => pickTexture((e.currentTarget as HTMLSelectElement).value)}
          aria-label="انتخاب بافت"
          data-testid="painter-texture-select"
        >
          {#each textures as t (t.uuid)}
            <option value={t.uuid}>{t.id}</option>
          {/each}
        </select>
      </div>
      <span class="pill">{faNum(tex.size)}×{faNum(tex.size)}</span>
    </div>
    <div class="tex-meta ltr mono ellipsis" title={tex.id}>{tex.id}</div>

    <div class="canvas-wrap">
      <div class="canvas-box" style:--cells={size}>
        <canvas
          bind:this={canvasEl}
          class="paint-canvas"
          onpointerdown={onPointerDown}
          onpointermove={onPointerMove}
          onpointerup={onPointerUp}
          onpointercancel={onPointerUp}
          aria-label="بوم نقاشی بافت"
          data-testid="paint-canvas"
        ></canvas>
        <div class="pixel-grid" aria-hidden="true"></div>
      </div>
    </div>

    <div class="tools-row" role="toolbar" aria-label="ابزارهای نقاشی">
      {#each tools as t (t.id)}
        <button
          class="tool"
          class:active={tool === t.id}
          onclick={() => (tool = t.id)}
          aria-label={t.label}
          aria-pressed={tool === t.id}
          title={t.label}
          data-testid={`tool-${t.id}`}
        >
          <Icon name={t.icon} size={15} />
          <span>{t.label}</span>
        </button>
      {/each}
    </div>

    <div class="row">
      <button
        class="btn small"
        class:active={mirror}
        onclick={() => (mirror = !mirror)}
        aria-pressed={mirror}
        title="هر پیکسل که بکشی، قرینه‌اش هم کنارش کشیده می‌شه"
        data-testid="mirror-toggle"
      >
        <Icon name="mirror" size={14} />
        قرینه
      </button>
      <span class="grow"></span>
      <button
        class="btn small primary"
        onclick={beautify}
        disabled={app.busy}
        title="کمی سایه و نور به بافت اضافه کن"
        data-testid="beautify"
      >
        <Icon name="sparkle" size={14} />
        خوشگلش کن
      </button>
    </div>

    <div class="palette-row">
      <span class="field-label">پالت</span>
      <div class="palette-picks">
        {#each palettes as p, i (p.name)}
          <button
            class="palette-chip"
            class:active={paletteIndex === i}
            onclick={() => {
              paletteIndex = i;
              color = p.colors[3];
            }}
            title={p.name}
            aria-label={`پالت ${p.name}`}
            aria-pressed={paletteIndex === i}
          >
            <span class="mini-bars">
              {#each p.colors as c}
                <span style:background={c}></span>
              {/each}
            </span>
            <span>{p.name}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="colors-row">
      {#each palettes[paletteIndex].colors as c}
        <button
          class="swatch"
          class:active={color.toLowerCase() === c.toLowerCase()}
          style:background={c}
          onclick={() => (color = c)}
          aria-label={`رنگ ${c}`}
          data-testid={`color-${c}`}
        ></button>
      {/each}
      <label class="custom-color" title="رنگ دلخواه">
        <input type="color" bind:value={color} aria-label="رنگ دلخواه" />
        <span class="current-dot" style:background={color}></span>
      </label>
      <span class="grow"></span>
      <span class="ltr mono current-hex">{color}</span>
    </div>

    <div class="prov-line">
      <span class="pill">{provenanceSummary(tex)}</span>
      <span class="prov-text ellipsis" title={`${tex.provenance.author} · ${tex.provenance.license}`}>
        {tex.provenance.author} · {tex.provenance.license}
      </span>
    </div>

    <button
      class="expander"
      onclick={() => (advancedOpen = !advancedOpen)}
      aria-expanded={advancedOpen}
      data-testid="painter-advanced"
    >
      <Icon name="chevron" size={14} />
      تنظیمات بیشتر
      <span class="faint">خودکار، منبع، بافت نو</span>
    </button>

    {#if advancedOpen}
      <div class="advanced">
        <section>
          <h4><Icon name="sparkle" size={13} /> ساخت خودکار بافت</h4>
          <div class="gen-grid">
            {#each generators as g (g.id)}
              <button
                class="gen-btn"
                class:active={generator === g.id}
                onclick={() => (generator = g.id)}
                aria-pressed={generator === g.id}
                data-testid={`gen-${g.id}`}
              >
                <Icon name={g.icon} size={14} />
                <span>{g.label}</span>
              </button>
            {/each}
          </div>
          <div class="row">
            <label class="seed-field grow">
              <span class="field-label">دانه</span>
              <div class="row">
                <input class="input ltr mono" type="number" bind:value={seed} min="0" aria-label="دانه" />
                <button class="icon-btn" onclick={randomSeed} aria-label="دانهٔ تصادفی" title="یه دانهٔ دیگه">
                  <Icon name="refresh" size={15} />
                </button>
              </div>
            </label>
            <button class="btn primary small" onclick={generate} disabled={app.busy} data-testid="generate-texture">
              بساز
            </button>
          </div>
          <p class="hint">از پالت انتخاب‌شده استفاده می‌کنه؛ می‌تونی بعدش با مداد تغییرش بدی.</p>
        </section>

        <div class="divider"></div>

        <section>
          <h4><Icon name="shield" size={13} /> منبع و مجوز</h4>
          <div class="field">
            <label for="prov-author">اسم سازنده</label>
            <input id="prov-author" class="input" bind:value={provAuthor} />
          </div>
          <div class="row">
            <div class="field grow">
              <label for="prov-license">مجوز</label>
              <select id="prov-license" class="select" bind:value={provLicense}>
                <option value="CC-BY-4.0">CC-BY-4.0</option>
                <option value="CC0-1.0">CC0-1.0</option>
                <option value="MIT">MIT</option>
                <option value="OFL-1.1">OFL-1.1</option>
              </select>
            </div>
          </div>
          <div class="field">
            <label for="prov-note">توضیح کوتاه</label>
            <input id="prov-note" class="input" bind:value={provNote} />
          </div>
          {#if app.errorField?.field === 'provenance'}
            <div class="field-error"><Icon name="warning" size={12} /> {app.errorField.message}</div>
          {/if}
          <button class="btn small" onclick={saveProvenance} disabled={app.busy}>ثبت منبع</button>
        </section>

        <div class="divider"></div>

        <section>
          <h4><Icon name="plus" size={13} /> بافت نو</h4>
          <div class="row">
            <input class="input grow" placeholder="اسم بافت" bind:value={newTexName} aria-label="اسم بافت نو" />
            <select class="select size-select" bind:value={newTexSize} aria-label="اندازهٔ بافت نو">
              <option value={16}>۱۶</option>
              <option value={32}>۳۲</option>
              <option value={64}>۶۴</option>
            </select>
          </div>
          <button class="btn small" onclick={createTexture} disabled={app.busy}>
            <Icon name="plus" size={13} />
            بساز
          </button>
        </section>
      </div>
    {/if}
  {/if}
</div>

<style>
  .painter {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 11px;
    height: 100%;
    min-height: 0;
    overflow-y: auto;
  }
  .top-line {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 0 0 auto;
  }
  .tex-select {
    min-width: 0;
  }
  .tex-meta {
    font-size: 9.5px;
    color: var(--faint);
    margin-top: -4px;
  }
  .canvas-wrap {
    display: flex;
    justify-content: center;
    flex: 0 0 auto;
  }
  .canvas-box {
    position: relative;
    width: min(100%, 282px);
    aspect-ratio: 1;
    border-radius: 13px;
    overflow: hidden;
    border: 1px solid var(--border-strong);
    background: #0a0e14;
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.4), 0 0 0 4px rgba(255, 255, 255, 0.025);
  }
  .paint-canvas {
    width: 100%;
    height: 100%;
    display: block;
    image-rendering: pixelated;
    cursor: crosshair;
    touch-action: none;
  }
  .pixel-grid {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background-image: linear-gradient(to right, rgba(255, 255, 255, 0.09) 1px, transparent 1px),
      linear-gradient(to bottom, rgba(255, 255, 255, 0.09) 1px, transparent 1px);
    background-size: calc(100% / var(--cells)) calc(100% / var(--cells));
    opacity: 0.55;
  }
  .tools-row {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 4px;
    flex: 0 0 auto;
  }
  .tool {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 5px 2px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
    color: var(--muted);
    font-size: 9.5px;
    line-height: 1.3;
    white-space: nowrap;
    transition: all var(--t-fast) var(--ease);
  }
  .tool span {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tool:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }
  .tool.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.45);
    background: var(--accent-soft);
  }
  .btn.small.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.45);
    background: var(--accent-soft);
  }
  .palette-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .palette-picks {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .palette-chip {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px 6px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font-size: 10px;
    white-space: nowrap;
  }
  .palette-chip.active {
    color: var(--text);
    border-color: rgba(255, 180, 84, 0.45);
    background: var(--accent-soft);
  }
  .mini-bars {
    display: flex;
    gap: 1px;
  }
  .mini-bars span {
    width: 4px;
    height: 10px;
    border-radius: 1px;
  }
  .colors-row {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .swatch {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    padding: 0;
    transition: transform var(--t-fast) var(--ease);
  }
  .swatch:hover {
    transform: translateY(-1px);
  }
  .swatch.active {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .custom-color {
    position: relative;
    width: 22px;
    height: 20px;
    border-radius: 6px;
    border: 1px dashed var(--border-strong);
    display: grid;
    place-items: center;
    overflow: hidden;
    cursor: pointer;
  }
  .custom-color input {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }
  .current-dot {
    width: 11px;
    height: 11px;
    border-radius: 50%;
    border: 1px solid rgba(255, 255, 255, 0.4);
  }
  .current-hex {
    font-size: 10px;
    color: var(--muted);
  }
  .prov-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding-top: 2px;
  }
  .prov-text {
    font-size: 10px;
    color: var(--faint);
  }
  .expander {
    display: flex;
    align-items: center;
    gap: 5px;
    width: 100%;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text-soft);
    font-size: 11px;
    text-align: right;
  }
  .expander .faint {
    margin-inline-start: auto;
    font-size: 9.5px;
  }
  .advanced {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .advanced section {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .advanced h4 {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-soft);
  }
  .gen-grid {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 3px;
  }
  .gen-btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 4px 1px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font-size: 8.5px;
    line-height: 1.3;
  }
  .gen-btn span {
    white-space: nowrap;
  }
  .gen-btn.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.45);
    background: var(--accent-soft);
  }
  .seed-field {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .seed-field .input {
    padding: 4px 7px;
  }
  .size-select {
    width: 66px;
    flex: 0 0 auto;
  }
  .hint {
    margin: 0;
    font-size: 10px;
    color: var(--faint);
    line-height: 1.55;
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 36px 16px;
    color: var(--muted);
  }
  .empty h3 {
    margin: 4px 0 0;
    font-size: 14px;
    color: var(--text);
  }
  .empty p {
    margin: 0;
    font-size: 12px;
  }
</style>
