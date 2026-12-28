<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type { Command, Node, RecipeType, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  let creating = $state(false);
  let newResult = $state('');
  let newType = $state<RecipeType>('shaped');
  let newCount = $state(1);
  let newId = $state('');
  let resultOptions = $state<{ uuid: string; label: string; id: string }[]>([]);
  let paletteUuid = $state<string | null>(null);
  let advancedOpen = $state(false);
  let idDraft = $state('');

  type ItemNode = Extract<Node, { kind: 'item' }>;
  type RecipeNode = Extract<Node, { kind: 'recipe' }>;
  type AnyNode = Extract<Node, { kind: 'item' | 'block' }>;

  const recipes = $derived(
    app
      .sortedNodes()
      .filter((n): n is RecipeNode => n.kind === 'recipe')
  );
  const items = $derived(
    app
      .sortedNodes()
      .filter((n): n is ItemNode => n.kind === 'item')
  );
  const results = $derived(
    app
      .sortedNodes()
      .filter((n): n is AnyNode => n.kind === 'item' || n.kind === 'block')
  );
  const selectedNode = $derived(app.selectedNode());
  const recipe = $derived(
    selectedNode && selectedNode.kind === 'recipe'
      ? (selectedNode as RecipeNode)
      : recipes[0] ?? null
  );

  $effect(() => {
    const r = recipe;
    if (!r) return;
    untrack(() => {
      if (idDraft !== r.id) idDraft = r.id;
    });
  });

  $effect(() => {
    if (!creating) return;
    const opts = results.map((n) => ({
      uuid: n.uuid,
      label: n.nameFa || n.nameEn || n.id,
      id: n.id
    }));
    untrack(() => {
      resultOptions = opts;
      if (!newResult && opts.length > 0) {
        newResult = opts[0].uuid;
        const path = opts[0].id.split(':')[1] ?? opts[0].id;
        newId = `${app.snapshot?.project.meta.modId ?? 'mod'}:${path}_recipe`;
      }
    });
  });

  function nodeTexture(node: Node | null | undefined): Extract<Node, { kind: 'texture' }> | null {
    if (!node || !app.snapshot) return null;
    if (node.kind === 'texture') return node;
    if ((node.kind === 'item' || node.kind === 'block') && node.textureRef) {
      const t = app.snapshot.project.nodes[node.textureRef];
      if (t && t.kind === 'texture') return t;
    }
    if (node.kind === 'recipe' && node.result) {
      const res = app.snapshot.project.nodes[node.result];
      if (res && (res.kind === 'item' || res.kind === 'block') && res.textureRef) {
        const t = app.snapshot.project.nodes[res.textureRef];
        if (t && t.kind === 'texture') return t;
      }
    }
    return null;
  }

  function nodeName(node: Node | null | undefined): string {
    if (!node) return '';
    if (node.kind === 'item' || node.kind === 'block') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'recipe') return node.id;
    if (node.kind === 'lang_entry') return node.key;
    if (node.kind === 'food_profile') return 'غذا';
    if (node.kind === 'tool_profile') return 'ابزار';
    if (node.kind === 'armor_set' || node.kind === 'model' || node.kind === 'loot_table') return node.nameFa || node.nameEn || node.id;
    if (node.kind === 'tag_set') return node.id;
    if (node.kind === 'config_key') return node.key;
    if (node.kind === 'direct_java') return node.className;
    return node.id;
  }

  function cellItem(uuid: string | null | undefined): ItemNode | null {
    if (!uuid) return null;
    const n = app.node(uuid);
    return n && n.kind === 'item' ? n : null;
  }

  function cellErrors(): string[] {
    if (!recipe || !app.snapshot) return [];
    const out: string[] = [];
    for (const e of app.snapshot.validation.errors.filter(
      (i: ValidationIssue) => i.nodeUuid === recipe.uuid && (i.field === 'grid' || i.field === 'result')
    )) {
      if (!out.includes(e.messageFa)) out.push(e.messageFa);
    }
    return out;
  }

  function resultErrors(): string[] {
    if (app.errorField && app.errorField.field === 'result') return [app.errorField.message];
    return [];
  }

  function createErrors(field: string): string[] {
    if (app.errorField && app.errorField.field === field) return [app.errorField.message];
    return [];
  }

  function resultOf(r: RecipeNode): AnyNode | null {
    if (!r.result) return null;
    const n = app.node(r.result);
    return n && (n.kind === 'item' || n.kind === 'block') ? n : null;
  }

  function startCreating() {
    creating = true;
    newResult = '';
    newType = 'shaped';
    newCount = 1;
    newId = '';
    paletteUuid = items[0]?.uuid ?? null;
    app.clearErrorField();
  }

  async function createRecipe() {
    if (!newResult) {
      app.notify('error', 'اول انتخاب کن این دستور ساخت چی می‌سازه.');
      return;
    }
    if (!newId.trim()) {
      app.notify('error', 'یه شناسه برای دستور ساخت بنویس.');
      return;
    }
    const made = await app.runCommand({
      cmd: 'CreateRecipe',
      id: newId.trim(),
      result: newResult,
      resultCount: Math.max(1, Math.min(64, Math.round(Number(newCount) || 1))),
      recipeType: newType
    });
    if (!made || made.createdNodes.length === 0) return;
    creating = false;
    app.select(made.createdNodes[0], 'recipe');
    app.notify('ok', 'دستور ساخت ساخته شد؛ حالا وسایل رو بکش توی جدول ۳ در ۳.');
  }

  async function setCell(x: number, y: number, value: string | null) {
    if (!recipe) return;
    if ((recipe.grid[y * 3 + x] ?? null) === value) return;
    await app.runCommand({ cmd: 'SetRecipeCell', uuid: recipe.uuid, x, y, value });
  }

  type DragPayload = { source: 'palette'; uuid: string } | { source: 'cell'; x: number; y: number; uuid: string };

  function onDragStart(e: DragEvent, payload: DragPayload) {
    e.dataTransfer?.setData('application/json', JSON.stringify(payload));
    e.dataTransfer?.setData('text/plain', payload.uuid);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move';
  }

  function readPayload(e: DragEvent): DragPayload | null {
    const raw = e.dataTransfer?.getData('application/json');
    if (raw) {
      try {
        return JSON.parse(raw) as DragPayload;
      } catch {
        // fall through to plain uuid
      }
    }
    const plain = e.dataTransfer?.getData('text/plain');
    if (plain) return { source: 'palette', uuid: plain };
    return null;
  }

  async function onDrop(e: DragEvent, x: number, y: number) {
    e.preventDefault();
    if (!recipe) return;
    const p = readPayload(e);
    const target = recipe.grid[y * 3 + x] ?? null;
    if (!p) {
      if (paletteUuid) await setCell(x, y, paletteUuid);
      return;
    }
    if (p.source === 'palette') {
      await setCell(x, y, p.uuid);
      return;
    }
    if (p.x === x && p.y === y) return;
    if (target === p.uuid) return;
    const commands: Command[] = [{ cmd: 'SetRecipeCell', uuid: recipe.uuid, x, y, value: p.uuid }];
    if (target) {
      commands.unshift({ cmd: 'SetRecipeCell', uuid: recipe.uuid, x: p.x, y: p.y, value: target });
    } else {
      commands.unshift({ cmd: 'SetRecipeCell', uuid: recipe.uuid, x: p.x, y: p.y, value: null });
    }
    await app.runTransaction(commands);
  }

  async function onCellClick(x: number, y: number) {
    if (!paletteUuid) return;
    await setCell(x, y, paletteUuid);
  }

  async function clearCell(e: MouseEvent, x: number, y: number) {
    e.stopPropagation();
    await setCell(x, y, null);
  }

  function chooseRecipe(e: Event) {
    const uuid = (e.currentTarget as HTMLSelectElement).value;
    if (uuid) app.select(uuid, 'recipe');
  }

  async function commitId() {
    if (!recipe) return;
    const v = idDraft.trim();
    if (v !== recipe.id) {
      await app.runCommand({ cmd: 'RenameRegistryId', uuid: recipe.uuid, newId: v });
    }
  }

  const gridRows = [0, 1, 2];
  const gridCols = [0, 1, 2];
</script>

<div class="panel-body">
  <div class="switch-row">
    {#if recipes.length > 0}
      <select
        class="select grow"
        value={recipe?.uuid ?? ''}
        onchange={chooseRecipe}
        aria-label="انتخاب دستور ساخت"
        data-testid="recipe-select"
      >
        {#each recipes as r (r.uuid)}
          <option value={r.uuid}>{r.id.split(':')[1] ?? r.id}</option>
        {/each}
      </select>
    {/if}
    <button class="btn small primary" onclick={startCreating} data-testid="new-recipe">
      <Icon name="plus" size={14} />
      دستور ساخت جدید
    </button>
  </div>

  {#if creating}
    <div class="create-card" data-testid="recipe-create-card">
      <div class="row">
        <span class="pill accent"><Icon name="sparkle" size={11} /> یه دستور ساخت تازه</span>
        <span class="grow"></span>
        <button class="icon-btn" onclick={() => (creating = false)} aria-label="بستن">
          <Icon name="close" size={14} />
        </button>
      </div>

      <div class="field" class:has-error={createErrors('result').length > 0}>
        <label for="new-recipe-result">چی می‌سازه؟</label>
        {#if results.length === 0}
          <span class="hint">اول یه آیتم یا بلوک بساز تا بشه نتیجهٔ دستور ساخت باشه.</span>
        {:else}
          <select
            id="new-recipe-result"
            class="select"
            bind:value={newResult}
            onchange={() => {
              const opt = resultOptions.find((o) => o.uuid === newResult);
              if (opt) {
                const path = opt.id.split(':')[1] ?? opt.id;
                newId = `${app.snapshot?.project.meta.modId ?? 'mod'}:${path}_recipe`;
              }
            }}
            data-testid="new-recipe-result"
          >
            {#each results as r (r.uuid)}
              <option value={r.uuid}>{r.nameFa || r.nameEn || r.id}</option>
            {/each}
          </select>
        {/if}
        {#each resultErrors() as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>

      <div class="row">
        <button
          class="btn small grow"
          class:active={newType === 'shaped'}
          onclick={() => (newType = 'shaped')}
          aria-pressed={newType === 'shaped'}
          data-testid="new-recipe-shaped"
        >
          <Icon name="recipe" size={13} />
          با ترتیب (۳×۳)
        </button>
        <button
          class="btn small grow"
          class:active={newType === 'shapeless'}
          onclick={() => (newType = 'shapeless')}
          aria-pressed={newType === 'shapeless'}
          data-testid="new-recipe-shapeless"
        >
          <Icon name="sparkle" size={13} />
          بی‌ترتیب
        </button>
      </div>

      <div class="field ltr" class:has-error={createErrors('id').length > 0}>
        <label class="ltr" for="new-recipe-id">شناسهٔ دستور ساخت</label>
        <input
          id="new-recipe-id"
          class="input mono"
          bind:value={newId}
          oninput={() => app.clearErrorField('id')}
          data-testid="new-recipe-id"
        />
        {#each createErrors('id') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>

      <div class="row">
        <button
          class="btn primary grow small"
          onclick={createRecipe}
          disabled={app.busy || results.length === 0}
          data-testid="create-recipe-submit"
        >
          <Icon name="check" size={13} />
          بساز و جدول رو پر کن
        </button>
        <div class="field count-field">
          <label for="new-recipe-count">تعداد خروجی</label>
          <input
            id="new-recipe-count"
            class="input ltr"
            type="number"
            min="1"
            max="64"
            bind:value={newCount}
          />
        </div>
      </div>
    </div>
  {:else if recipe}
    <div class="recipe-head">
      <div class="result-box" data-testid="recipe-result">
        {#if nodeTexture(resultOf(recipe))}
          <PixelSwatch
            pixels={nodeTexture(resultOf(recipe))?.pixels}
            size={nodeTexture(resultOf(recipe))?.size ?? 16}
            display={44}
            radius={10}
            label="نتیجهٔ دستور ساخت"
          />
        {:else}
          <div class="placeholder"><Icon name="cube" size={20} /></div>
        {/if}
        <div class="result-meta">
          <span class="tiny-label">نتیجه</span>
          <span class="result-name ellipsis">{nodeName(resultOf(recipe)) || 'انتخاب نشده'}</span>
          <span class="ltr mono tiny-id ellipsis" title={resultOf(recipe)?.id}>{resultOf(recipe)?.id ?? ''}</span>
        </div>
        <span class="pill accent" data-testid="recipe-count-pill">× {recipe.resultCount.toLocaleString('fa-IR')}</span>
        <span class="pill" data-testid="recipe-type-pill">
          {recipe.recipeType === 'shaped' ? 'با ترتیب' : recipe.recipeType === 'shapeless' ? 'بی‌ترتیب' : recipe.recipeType}
        </span>
      </div>
    </div>

    <div class="craft-wrap">
      <div class="craft-grid" role="grid" aria-label="جدول ۳ در ۳ دستور ساخت" data-testid="recipe-grid">
        {#each gridRows as row (row)}
          {#each gridCols as col (col)}
            {@const index = row * 3 + col}
            {@const item = cellItem(recipe.grid[index])}
            <div
              class="craft-cell"
              class:filled={!!item}
              role="gridcell"
              tabindex="0"
              draggable={!!item}
              ondragstart={(e) => {
                if (item) onDragStart(e, { source: 'cell', x: col, y: row, uuid: item.uuid });
              }}
              ondragover={(e) => e.preventDefault()}
              ondrop={(e) => onDrop(e, col, row)}
              onclick={() => onCellClick(col, row)}
              onkeydown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  onCellClick(col, row);
                }
              }}
              data-testid={`recipe-cell-${col}-${row}`}
              aria-label={`خانهٔ ${col + 1} از ${row + 1}: ${item ? nodeName(item) : 'خالی'}`}
            >
              {#if item}
                {#if nodeTexture(item)}
                  <PixelSwatch
                    pixels={nodeTexture(item)?.pixels}
                    size={nodeTexture(item)?.size ?? 16}
                    display={38}
                    radius={7}
                    label={nodeName(item)}
                  />
                {:else}
                  <div class="placeholder small"><Icon name="item" size={17} /></div>
                {/if}
                <span class="cell-name ellipsis">{nodeName(item)}</span>
                <button
                  class="cell-clear"
                  onclick={(e) => clearCell(e, col, row)}
                  aria-label="بردار"
                  title="بردار"
                  data-testid={`recipe-clear-${col}-${row}`}
                >
                  <Icon name="close" size={10} />
                </button>
              {/if}
            </div>
          {/each}
        {/each}
      </div>
      <div class="craft-side">
        <div class="craft-note">
          <Icon name="info" size={13} />
          <span>
            {recipe.recipeType === 'shaped'
              ? 'ترتیب وسایل مهمه. از لیست پایین بکش و بذار توی خانه‌ها؛ بین خانه‌ها هم می‌تونی جابه‌جا کنی.'
              : 'ترتیب مهم نیست؛ هر چی بذاری با هم ترکیب می‌شه.'}
          </span>
        </div>
        <div class="result-arrow">
          <Icon name="chevron" size={16} />
          <span>خروجی</span>
        </div>
        {#each cellErrors() as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
    </div>

    <div class="palette-head">
      <span class="field-label">وسایل قابل گذاشتن</span>
      <span class="faint">یکی رو انتخاب کن یا بکش</span>
    </div>
    {#if items.length === 0}
      <div class="hint">هنوز آیتمی نداری؛ از بخش «ساخت آیتم» یکی بساز.</div>
    {:else}
      <div class="item-palette" role="listbox" aria-label="آیتم‌ها">
        {#each items as it (it.uuid)}
          {@const t = nodeTexture(it)}
          <button
            class="palette-item"
            class:active={paletteUuid === it.uuid}
            draggable="true"
            ondragstart={(e) => onDragStart(e, { source: 'palette', uuid: it.uuid })}
            onclick={() => (paletteUuid = it.uuid)}
            aria-pressed={paletteUuid === it.uuid}
            data-testid={`palette-item-${it.id.split(':')[1] ?? it.id}`}
          >
            {#if t}
              <PixelSwatch pixels={t.pixels} size={t.size} display={28} radius={6} label={nodeName(it)} />
            {:else}
              <div class="placeholder small"><Icon name="item" size={14} /></div>
            {/if}
            <span class="ellipsis">{nodeName(it)}</span>
          </button>
        {/each}
      </div>
    {/if}

    <button
      class="expander"
      onclick={() => (advancedOpen = !advancedOpen)}
      aria-expanded={advancedOpen}
      data-testid="recipe-advanced"
    >
      <Icon name="chevron" size={14} />
      تنظیمات بیشتر
      <span class="faint">شناسه، گروه، خلاصه</span>
    </button>

    {#if advancedOpen}
      <div class="advanced">
        <div class="field ltr">
          <label class="ltr" for="recipe-id">شناسهٔ دستور ساخت</label>
          <input
            id="recipe-id"
            class="input mono"
            bind:value={idDraft}
            onblur={commitId}
            onkeydown={(e) => {
              if (e.key === 'Enter') commitId();
            }}
            data-testid="recipe-id"
          />
        </div>
        <div class="field">
          <label for="recipe-group">گروه</label>
          <input id="recipe-group" class="input ltr mono" value={recipe.group ?? '—'} readonly />
          <span class="hint">اسم گروه توی کتاب دستور ساخت؛ برای مرتب شدن کنار هم استفاده می‌شه.</span>
        </div>
        <div class="grid-summary">
          <span class="pill">{recipe.grid.filter(Boolean).length.toLocaleString('fa-IR')} خانه پر</span>
          <span class="pill ltr mono">{recipe.id}</span>
        </div>
      </div>
    {/if}
  {:else}
    <div class="empty">
      <div class="art"><Icon name="recipe" size={26} /></div>
      <h3>هنوز دستور ساختی نداری</h3>
      <p>با «دستور ساخت جدید» یکی بساز؛ نتیجه‌اش رو انتخاب کن و وسایل رو بکش توی جدول ۳ در ۳.</p>
      <button class="btn primary" onclick={startCreating} disabled={results.length === 0}>
        <Icon name="plus" size={15} />
        اولین دستور ساخت
      </button>
    </div>
  {/if}
</div>

<style>
  .panel-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 11px;
    height: 100%;
    min-height: 0;
    overflow-y: auto;
  }
  .switch-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 0 0 auto;
  }
  .create-card {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 180, 84, 0.28);
    background: linear-gradient(180deg, rgba(255, 180, 84, 0.08), rgba(255, 180, 84, 0.02));
  }
  .btn.small.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.45);
    background: var(--accent-soft);
  }
  .count-field {
    width: 84px;
  }
  .recipe-head {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .result-box {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 8px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.04), rgba(255, 255, 255, 0.015));
  }
  .result-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1 1 auto;
    gap: 1px;
  }
  .tiny-label {
    font-size: 9px;
    color: var(--faint);
  }
  .result-name {
    font-size: 12.5px;
    font-weight: 700;
  }
  .tiny-id {
    font-size: 9px;
    color: var(--faint);
  }
  .placeholder {
    width: 44px;
    height: 44px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    border: 1px dashed var(--border-strong);
    color: var(--muted);
    background: rgba(255, 255, 255, 0.025);
    flex: 0 0 auto;
  }
  .placeholder.small {
    width: 38px;
    height: 38px;
    border-radius: 7px;
  }
  .craft-wrap {
    display: grid;
    grid-template-columns: 196px minmax(0, 1fr);
    gap: 10px;
    align-items: start;
  }
  .craft-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 5px;
    padding: 7px;
    border-radius: 13px;
    border: 1px solid var(--border-strong);
    background: radial-gradient(circle at 30% 20%, rgba(255, 180, 84, 0.08), transparent 60%),
      rgba(5, 9, 15, 0.5);
    direction: ltr;
  }
  .craft-cell {
    position: relative;
    aspect-ratio: 1;
    min-height: 52px;
    border-radius: 9px;
    border: 1px dashed rgba(160, 185, 214, 0.2);
    background: rgba(255, 255, 255, 0.025);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    padding: 3px;
    transition: border-color var(--t-fast) var(--ease), background var(--t-fast) var(--ease),
      transform var(--t-fast) var(--ease);
    cursor: pointer;
    overflow: hidden;
  }
  .craft-cell:hover {
    border-color: rgba(255, 180, 84, 0.5);
    background: rgba(255, 180, 84, 0.07);
  }
  .craft-cell:active {
    transform: scale(0.97);
  }
  .craft-cell.filled {
    border-style: solid;
    border-color: rgba(255, 180, 84, 0.34);
    background: rgba(255, 180, 84, 0.07);
  }
  .cell-name {
    max-width: 100%;
    font-size: 8.5px;
    line-height: 1.2;
    color: var(--text-soft);
    direction: rtl;
  }
  .cell-clear {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 15px;
    height: 15px;
    border-radius: 50%;
    border: 1px solid rgba(255, 133, 133, 0.35);
    background: rgba(20, 8, 8, 0.82);
    color: var(--danger);
    display: grid;
    place-items: center;
    padding: 0;
    opacity: 0;
    transition: opacity var(--t-fast) var(--ease);
  }
  .craft-cell:hover .cell-clear,
  .craft-cell:focus-within .cell-clear {
    opacity: 1;
  }
  .craft-side {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  .craft-note {
    display: flex;
    gap: 5px;
    align-items: flex-start;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.02);
    font-size: 10px;
    line-height: 1.6;
    color: var(--muted);
  }
  .craft-note :global(svg) {
    margin-top: 2px;
    color: var(--info);
  }
  .result-arrow {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--accent);
    font-size: 10.5px;
  }
  .result-arrow :global(svg) {
    transform: rotate(-90deg);
  }
  .palette-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 10.5px;
  }
  .palette-head .faint {
    font-size: 9.5px;
  }
  .item-palette {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 5px;
  }
  .palette-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 6px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
    color: var(--text-soft);
    font-size: 10.5px;
    text-align: right;
    min-width: 0;
    cursor: grab;
    transition: border-color var(--t-fast) var(--ease), background var(--t-fast) var(--ease),
      transform var(--t-fast) var(--ease);
  }
  .palette-item:hover {
    border-color: var(--border-strong);
    background: rgba(255, 255, 255, 0.05);
    transform: translateY(-1px);
  }
  .palette-item:active {
    cursor: grabbing;
  }
  .palette-item.active {
    border-color: rgba(255, 180, 84, 0.45);
    background: var(--accent-soft);
    color: var(--accent);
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
    gap: 9px;
    padding: 9px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .grid-summary {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 18px 10px;
    color: var(--muted);
  }
  .empty .art {
    width: 58px;
    height: 58px;
    border-radius: 16px;
    display: grid;
    place-items: center;
    background: var(--accent-soft);
    border: 1px solid rgba(255, 180, 84, 0.28);
    color: var(--accent);
  }
  .empty h3 {
    margin: 0;
    font-size: 13px;
    color: var(--text);
  }
  .empty p {
    margin: 0;
    font-size: 11px;
    line-height: 1.7;
  }
  .hint {
    font-size: 10px;
    color: var(--faint);
    line-height: 1.55;
  }
  @media (max-width: 1100px) {
    .craft-wrap {
      grid-template-columns: 184px minmax(0, 1fr);
    }
    .item-palette {
      grid-template-columns: 1fr;
    }
  }
</style>
