<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    GuiFieldUpdate,
    GuiPreview,
    GuiScreenNode,
    Node,
    ShiftClickRule,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const SCALE = 1.75;
  const RULES_HINT = 'وقتی بازیکن Shift می‌زنه و روی یه خانه کلیک می‌کنه، آیتم از بازهٔ «مبدأ» به بازهٔ «مقصد» منتقل می‌شه.';

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newCols = $state(9);
  let newRows = $state(3);
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let colsDraft = $state(9);
  let rowsDraft = $state(3);
  let playerInvDraft = $state(true);
  let bgRefDraft = $state('');
  let rulesDraft = $state<ShiftClickRule[]>([]);
  let selectedSlot = $state<number | null>(null);
  let bgCanvas: HTMLCanvasElement | undefined = $state();

  const guis = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'gui_screen' }> => n.kind === 'gui_screen')
  );
  const gui = $derived.by<GuiScreenNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'gui_screen') return sel;
    return guis[0] ?? null;
  });
  const preview = $derived<GuiPreview | null>(gui ? app.snapshot?.guiPreview?.[gui.uuid] ?? null : null);
  const textures = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'texture' }> => n.kind === 'texture')
  );
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!gui || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === gui.uuid);
  });
  const cellSize = $derived(18 * SCALE);
  const selectedSlotObj = $derived(
    selectedSlot == null ? null : gui?.slots.find((s) => s.index === selectedSlot) ?? null
  );

  function syncFrom(g: GuiScreenNode | null) {
    if (!g) return;
    untrack(() => {
      nameFaDraft = g.nameFa;
      nameEnDraft = g.nameEn;
      colsDraft = g.cols;
      rowsDraft = g.rows;
      playerInvDraft = g.playerInventory;
      bgRefDraft = g.backgroundRef ?? '';
      rulesDraft = g.shiftClickRules.map((r) => ({ ...r }));
      if (selectedSlot == null || !g.slots.some((s) => s.index === selectedSlot)) {
        selectedSlot = g.slots[0]?.index ?? null;
      }
    });
  }

  $effect(() => {
    const uuid = gui?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(gui);
  });

  $effect(() => {
    const p = preview;
    const canvas = bgCanvas;
    if (!p || !canvas) return;
    canvas.width = p.width;
    canvas.height = p.height;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const data = new Uint8ClampedArray(p.backgroundPixels);
    ctx.putImageData(new ImageData(data, p.width, p.height), 0, 0);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR');
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !gui) return null;
    return {
      code: 'command.gui',
      severity: 'error',
      nodeUuid: gui.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const prefix = field + '[';
    const out = issues.filter((i) => i.field === field || i.field.startsWith(prefix));
    const local = localIssue();
    if (
      local &&
      (local.field === field || local.field.startsWith(prefix)) &&
      !out.some((i) => i.messageFa === local.messageFa)
    ) {
      out.push(local);
    }
    return out;
  }

  async function setField(update: GuiFieldUpdate) {
    if (!gui) return;
    await app.runCommand({ cmd: 'SetGuiField', uuid: gui.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn', value: string) {
    if (!gui) return;
    const v = value.trim();
    if (v !== gui[field]) await setField({ field, value: v } as GuiFieldUpdate);
  }

  async function commitNumber(field: 'cols' | 'rows', raw: string) {
    if (!gui) return;
    const v = Math.round(Number(raw));
    if (!Number.isFinite(v)) return;
    if (v === gui[field]) return;
    if (field === 'cols') colsDraft = v;
    else rowsDraft = v;
    await setField({ field, value: v } as GuiFieldUpdate);
  }

  async function commitPlayerInventory(value: boolean) {
    playerInvDraft = value;
    if (gui && value !== gui.playerInventory) {
      await setField({ field: 'playerInventory', value });
    }
  }

  async function commitBackground(value: string) {
    bgRefDraft = value;
    const next = value || null;
    if (gui && next !== gui.backgroundRef) {
      await setField({ field: 'backgroundRef', value: next });
    }
  }

  async function commitRules(next: ShiftClickRule[]) {
    if (!gui) return;
    rulesDraft = next.map((r) => ({ ...r }));
    await setField({ field: 'shiftClickRules', value: next });
  }

  async function updateRule(index: number, key: keyof ShiftClickRule, raw: string) {
    const v = Math.max(0, Math.round(Number(raw)));
    if (!Number.isFinite(v)) return;
    const next = rulesDraft.map((r) => ({ ...r }));
    if (next[index][key] === v) {
      if (app.errorField?.field?.startsWith('shiftClickRules')) app.clearErrorField();
      return;
    }
    next[index][key] = v;
    await commitRules(next);
  }

  async function addRule() {
    if (!gui || !preview) return;
    const total = preview.totalSlots;
    const used = new Set<number>();
    for (const r of rulesDraft) {
      for (let i = Math.min(r.fromStart, r.fromEnd); i <= Math.max(r.fromStart, r.fromEnd); i += 1) used.add(i);
    }
    const free: number[] = [];
    for (let i = 0; i < total; i += 1) if (!used.has(i)) free.push(i);
    if (free.length < 2) {
      app.notify('info', 'جای خالی برای قانون تازه نیست؛ اول یه قانون رو بردار یا بازه‌ش رو کوچک‌تر کن.');
      return;
    }
    const from = free[0];
    const to = free[free.length - 1];
    await commitRules([...rulesDraft, { fromStart: from, fromEnd: from, toStart: to, toEnd: to }]);
  }

  async function removeRule(index: number) {
    await commitRules(rulesDraft.filter((_, i) => i !== index));
  }

  async function resetRules() {
    if (!gui || !preview) return;
    const container = preview.containerSlots;
    if (!gui.playerInventory) {
      await commitRules([]);
      return;
    }
    await commitRules([
      { fromStart: 0, fromEnd: container - 1, toStart: container, toEnd: container + 35 },
      { fromStart: container, fromEnd: container + 35, toStart: 0, toEnd: container - 1 }
    ]);
  }

  async function moveSelectedTo(col: number, row: number) {
    if (!gui || selectedSlot == null) return;
    const current = gui.slots.find((s) => s.index === selectedSlot);
    if (current && current.col === col && current.row === row) return;
    await app.runCommand({ cmd: 'MoveSlot', guiUuid: gui.uuid, slotIndex: selectedSlot, col, row });
  }

  function onCellDragStart(e: DragEvent, index: number) {
    selectedSlot = index;
    e.dataTransfer?.setData('text/plain', String(index));
  }

  function onCellDrop(e: DragEvent, col: number, row: number) {
    e.preventDefault();
    const idx = Number(e.dataTransfer?.getData('text/plain') ?? selectedSlot);
    if (Number.isFinite(idx)) selectedSlot = idx;
    void moveSelectedTo(col, row);
  }

  async function createGui() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:gui`;
    const outcome = await app.runCommand({
      cmd: 'CreateGui',
      id,
      nameFa: newFa.trim() || 'صفحهٔ تازه',
      nameEn: newEn.trim() || 'New Screen',
      rows: newRows,
      cols: newCols,
      backgroundRef: null
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن صفحهٔ رابط نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) {
      selectedSlot = 0;
      app.select(uuid, 'guis');
    }
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeGui() {
    if (!gui) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: gui.uuid });
    if (outcome) {
      app.notify('info', 'صفحهٔ رابط حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = guis.find((g) => g.uuid !== gui.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const guiPath = $derived(gui ? gui.id.split(':')[1] ?? gui.id : 'gui');
  const pascal = $derived(guiPath.split(/[/_]/).map((s) => s.charAt(0).toUpperCase() + s.slice(1)).join(''));
</script>

{#if !gui}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="gui" size={38} /></div>
      <h3>هنوز صفحهٔ رابطی نساختی</h3>
      <p>
        یه صندوقچه یا منوی سفارشی بساز: اندازه، خانه‌ها، پس‌زمینه، کیف بازیکن و قانون shift-click. سرور خانه‌ها رو
        نگه می‌داره و صفحهٔ گرافیکی سمت بازیکن کشیده می‌شه.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-gui">
        <Icon name="plus" size={14} /> صفحهٔ رابط تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="gui-create-card">
          <div class="two-col">
            <div class="field">
              <label for="new-gui-cols">ستون‌ها (۱ تا ۹)</label>
              <input id="new-gui-cols" class="input" type="number" min="1" max="9" bind:value={newCols} data-testid="new-gui-cols" />
            </div>
            <div class="field">
              <label for="new-gui-rows">ردیف‌ها (۱ تا ۶)</label>
              <input id="new-gui-rows" class="input" type="number" min="1" max="6" bind:value={newRows} data-testid="new-gui-rows" />
            </div>
          </div>
          <div class="field">
            <label for="new-gui-fa">عنوان فارسی</label>
            <input id="new-gui-fa" class="input" bind:value={newFa} data-testid="new-gui-fa" placeholder="صندوق اخگر" />
          </div>
          <div class="field">
            <label for="new-gui-en">عنوان انگلیسی</label>
            <input id="new-gui-en" class="input ltr" bind:value={newEn} data-testid="new-gui-en" placeholder="Ember Chest" />
          </div>
          <div class="field">
            <label for="new-gui-id">شناسه</label>
            <input id="new-gui-id" class="input ltr mono" bind:value={newId} data-testid="new-gui-id" placeholder="firecraft:ember_chest" />
          </div>
          {#if createError}
            <div class="field-error" data-testid="gui-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createGui} disabled={app.busy} data-testid="create-gui-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="gui-panel" data-testid="gui-section">
    <header class="gui-head">
      <div class="row">
        <span class="g-ico"><Icon name="gui" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ صفحهٔ رابط {gui.nameFa || gui.nameEn}</h3>
          <div class="ltr mono faint tiny">{gui.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="gui-new">
          <Icon name="plus" size={13} /> صفحهٔ تازه
        </button>
        <button class="icon-btn danger" onclick={removeGui} aria-label="حذف صفحه" data-testid="gui-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="gui-pills">
        <span class="pill accent">{fa(gui.cols)}×{fa(gui.rows)}</span>
        <span class="pill">{fa(preview?.containerSlots ?? gui.slots.length)} خانهٔ صندوق</span>
        <span class="pill">{fa(preview?.totalSlots ?? gui.slots.length)} خانهٔ کل</span>
        <span class="pill">کیف بازیکن {playerInvDraft ? 'روشن' : 'خاموش'}</span>
        <span class="pill">{fa(rulesDraft.length)} قانون shift-click</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="gui-create-card">
        <div class="two-col">
          <div class="field">
            <label for="new-gui-cols">ستون‌ها (۱ تا ۹)</label>
            <input id="new-gui-cols" class="input" type="number" min="1" max="9" bind:value={newCols} data-testid="new-gui-cols" />
          </div>
          <div class="field">
            <label for="new-gui-rows">ردیف‌ها (۱ تا ۶)</label>
            <input id="new-gui-rows" class="input" type="number" min="1" max="6" bind:value={newRows} data-testid="new-gui-rows" />
          </div>
        </div>
        <div class="field">
          <label for="new-gui-fa">عنوان فارسی</label>
          <input id="new-gui-fa" class="input" bind:value={newFa} data-testid="new-gui-fa" placeholder="صندوق اخگر" />
        </div>
        <div class="field">
          <label for="new-gui-en">عنوان انگلیسی</label>
          <input id="new-gui-en" class="input ltr" bind:value={newEn} data-testid="new-gui-en" placeholder="Ember Chest" />
        </div>
        <div class="field">
          <label for="new-gui-id">شناسه</label>
          <input id="new-gui-id" class="input ltr mono" bind:value={newId} data-testid="new-gui-id" placeholder="firecraft:mini_gui" />
        </div>
        {#if createError}
          <div class="field-error" data-testid="gui-create-error"><Icon name="warning" size={12} /> {createError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createGui} disabled={app.busy} data-testid="create-gui-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}
      <div class="field-error gui-command-error" data-testid="gui-command-error">
        <Icon name="warning" size={12} /> {localIssue()?.messageFa}
      </div>
    {/if}

    <section class="card" data-testid="gui-canvas-section">
      <div class="section-row">
        <div>
          <div class="section-title">بوم خانه‌ها</div>
          <span class="hint">
            اول یه خانه رو انتخاب کن، بعد روی خانهٔ مقصد بزن تا جاشون عوض بشه؛ یا خانه رو بکش و رها کن. برای
            انتخاب خانهٔ دیگه، اول روی خانهٔ انتخاب‌شده بزن تا انتخاب برداشته بشه. شمارهٔ روی خانه‌ها همون ایندکس منو
            در سروره.
          </span>
        </div>
        <span class="pill" data-testid="gui-selected-slot">
          {#if selectedSlotObj}
            خانهٔ {fa(selectedSlotObj.index)} · ({fa(selectedSlotObj.col)}، {fa(selectedSlotObj.row)})
          {:else}
            خانه‌ای انتخاب نشده
          {/if}
        </span>
      </div>
      {#if preview}
        <div class="canvas-scroll">
          <div
            class="gui-canvas"
            data-testid="gui-canvas"
            data-width={preview.width}
            data-height={preview.height}
            data-slots={preview.slots.length}
            style={`width:${preview.width * SCALE}px;height:${preview.height * SCALE}px`}
          >
            <canvas bind:this={bgCanvas} class="gui-bg" data-testid="gui-bg-canvas"></canvas>
            {#each preview.playerSlots as ps (ps.index)}
              <div
                class="player-slot"
                data-testid="gui-player-slot"
                data-slot-index={ps.index}
                style={`left:${ps.x * SCALE}px;top:${ps.y * SCALE}px;width:${16 * SCALE}px;height:${16 * SCALE}px`}
                title={`خانهٔ کیف بازیکن ${ps.index}`}
              ></div>
            {/each}
            {#each Array.from({ length: gui.cols * gui.rows }) as _, i (i)}
              {@const col = i % gui.cols}
              {@const row = Math.floor(i / gui.cols)}
              {@const slotHere = preview.slots.find((s) => s.col === col && s.row === row)}
              <button
                class="canvas-cell"
                class:selected={slotHere && selectedSlot === slotHere.index}
                data-testid={`gui-cell-${col}-${row}`}
                data-slot-index={slotHere?.index ?? ''}
                style={`left:${(8 + col * 18 - 1) * SCALE}px;top:${(18 + row * 18 - 1) * SCALE}px;width:${cellSize}px;height:${cellSize}px`}
                onclick={() => {
                  if (selectedSlot != null && slotHere && slotHere.index === selectedSlot) {
                    selectedSlot = null;
                    return;
                  }
                  if (selectedSlot == null) {
                    selectedSlot = slotHere?.index ?? null;
                    return;
                  }
                  void moveSelectedTo(col, row);
                }}
                ondragover={(e) => e.preventDefault()}
                ondrop={(e) => onCellDrop(e, col, row)}
                aria-label={`خانهٔ ستون ${col + 1} ردیف ${row + 1}`}
              >
                {#if slotHere}
                  <span
                    class="slot-face"
                    draggable="true"
                    ondragstart={(e) => onCellDragStart(e, slotHere.index)}
                  >
                    {fa(slotHere.index)}
                  </span>
                {/if}
              </button>
            {/each}
          </div>
        </div>
        <div class="timing-note">
          <Icon name="info" size={13} />
          پس‌زمینه: {preview.backgroundSourceFa} · اندازهٔ واقعی {fa(preview.width)}×{fa(preview.height)} پیکسل.
        </div>
      {:else}
        <span class="hint">پیش‌نمایش صفحه آماده نیست.</span>
      {/if}
      {#each issuesFor('slots') as e (e.code + e.field + e.messageFa)}
        <div class="field-error" data-testid="gui-slots-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
    </section>

    <section class="card" data-testid="gui-size-section">
      <div class="section-title">اندازه، پس‌زمینه و کیف بازیکن</div>
      <div class="two-col">
        <div class="field">
          <label for="gui-cols">تعداد ستون‌ها (۱ تا ۹)</label>
          <input
            id="gui-cols"
            class="input"
            type="number"
            min="1"
            max="9"
            bind:value={colsDraft}
            onchange={(e) => commitNumber('cols', (e.currentTarget as HTMLInputElement).value)}
            data-testid="gui-cols"
          />
          {#each issuesFor('cols') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="gui-cols-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="gui-rows">تعداد ردیف‌ها (۱ تا ۶)</label>
          <input
            id="gui-rows"
            class="input"
            type="number"
            min="1"
            max="6"
            bind:value={rowsDraft}
            onchange={(e) => commitNumber('rows', (e.currentTarget as HTMLInputElement).value)}
            data-testid="gui-rows"
          />
          {#each issuesFor('rows') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="gui-rows-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <span class="hint">با عوض کردن اندازه، خانه‌ها و قانون‌های پیش‌فرض از نو ساخته می‌شن؛ با Ctrl+Z برمی‌گرده.</span>
      <div class="two-col">
        <div class="field">
          <label for="gui-bg-ref">بافت پس‌زمینه</label>
          <select
            id="gui-bg-ref"
            class="select"
            value={bgRefDraft}
            onchange={(e) => commitBackground((e.currentTarget as HTMLSelectElement).value)}
            data-testid="gui-bg-ref"
          >
            <option value="">پس‌زمینهٔ خودکار بلاکیا (پیشنهادی)</option>
            {#each textures as t (t.uuid)}
              <option value={t.uuid}>{t.id} ({fa(t.size)}×{fa(t.size)})</option>
            {/each}
          </select>
          {#each issuesFor('backgroundRef') as e (e.code + e.messageFa)}
            <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="gui-bg-issue">
              <Icon name="warning" size={12} /> {e.messageFa}
            </div>
          {/each}
        </div>
        <div class="field">
          <label>کیف بازیکن</label>
          <button
            class="toggle"
            class:on={playerInvDraft}
            role="switch"
            aria-checked={playerInvDraft}
            onclick={() => commitPlayerInventory(!playerInvDraft)}
            data-testid="gui-player-inventory"
          >
            <span class="knob"></span>
            {playerInvDraft ? 'نمایش کیف بازیکن روشن' : 'کیف بازیکن خاموش'}
          </button>
          <span class="hint">کیف بازیکن ۲۷ خانه + نوار سریع ۹ خانه‌ست که پایین صفحه اضافه می‌شه.</span>
        </div>
      </div>
    </section>

    <section class="card" data-testid="gui-title-section">
      <div class="section-title">عنوان صفحه</div>
      <div class="two-col">
        <div class="field">
          <label for="gui-name-fa">عنوان فارسی</label>
          <input
            id="gui-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="gui-name-fa"
          />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="gui-name-en">عنوان انگلیسی</label>
          <input
            id="gui-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="gui-name-en"
          />
        </div>
      </div>
      <span class="hint">عنوان بالای صندوق از کلید زبان container.{modId}.{guiPath} خونده می‌شه.</span>
    </section>

    <section class="card" data-testid="gui-shift-section">
      <div class="section-row">
        <div>
          <div class="section-title">قوانین Shift-click</div>
          <span class="hint">{RULES_HINT}</span>
        </div>
        <div class="row wrap">
          <button class="btn small" onclick={addRule} data-testid="gui-add-rule"><Icon name="plus" size={12} /> قانون</button>
          <button class="btn small" onclick={resetRules} data-testid="gui-reset-rules">پیش‌فرض</button>
        </div>
      </div>
      {#if rulesDraft.length === 0}
        <div class="timing-note" data-testid="gui-rules-empty">
          <Icon name="info" size={13} />
          هیچ قانونی نیست؛ با Shift-click آیتم‌ها فقط بین خانه‌های صندوق یا کیف بازیکن (اگه فعال باشه) جابه‌جا نمی‌شن.
        </div>
      {/if}
      {#each rulesDraft as rule, i (i)}
        <div class="rule-row" data-testid="gui-rule-row">
          <span class="rule-num">{fa(i + 1)}</span>
          <div class="rule-fields">
            <label class="mini-field">
              <span>مبدأ از</span>
              <input
                class="input"
                type="number"
                min="0"
                value={rule.fromStart}
                onchange={(e) => updateRule(i, 'fromStart', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`gui-rule-${i}-from-start`}
              />
            </label>
            <label class="mini-field">
              <span>تا</span>
              <input
                class="input"
                type="number"
                min="0"
                value={rule.fromEnd}
                onchange={(e) => updateRule(i, 'fromEnd', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`gui-rule-${i}-from-end`}
              />
            </label>
            <span class="rule-arrow">→</span>
            <label class="mini-field">
              <span>مقصد از</span>
              <input
                class="input"
                type="number"
                min="0"
                value={rule.toStart}
                onchange={(e) => updateRule(i, 'toStart', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`gui-rule-${i}-to-start`}
              />
            </label>
            <label class="mini-field">
              <span>تا</span>
              <input
                class="input"
                type="number"
                min="0"
                value={rule.toEnd}
                onchange={(e) => updateRule(i, 'toEnd', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`gui-rule-${i}-to-end`}
              />
            </label>
          </div>
          <button class="icon-btn danger small-ico" onclick={() => removeRule(i)} aria-label="حذف قانون" data-testid={`gui-rule-remove-${i}`}>
            <Icon name="trash" size={12} />
          </button>
        </div>
      {/each}
      {#each issuesFor('shiftClickRules') as e (e.code + e.field + e.messageFa)}
        <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="gui-shift-issue">
          <Icon name="warning" size={12} /> {e.messageFa}
        </div>
      {/each}
      {#if preview && preview.shiftRuleLabelsFa.length > 0}
        <div class="rule-preview">
          {#each preview.shiftRuleLabelsFa as label (label)}
            <span class="pill">{label}</span>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card sync-card" data-testid="gui-sync-note">
      <div class="section-title">سرور و بازیکن چطور با هم کار می‌کنن؟</div>
      <p>
        سمت <strong>سرور</strong> فقط لیست خانه‌ها، ایندکس‌ها و قانون‌های Shift-click نگه داشته می‌شه تا آیتم‌ها درست
        جابه‌جا بشن و کسی نتونه تقلب کنه. سمت <strong>بازیکن</strong> فقط ظاهر صفحه، پس‌زمینه و محل خانه‌ها کشیده
        می‌شه؛ پس این دو تا باید دقیقاً هم‌اندازه باشن و بلاکیا همین رو موقع ساخت خروجی چک می‌کنه.
      </p>
    </section>

    <section class="card" data-testid="gui-export-section">
      <div class="section-title">فایل‌های خروجی این صفحه</div>
      <div class="file-list">
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/menu/{pascal}Menu.java</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModMenus.java</code>
        <code class="file-chip ltr mono">src/client/java/com/blockia/{modId}/client/{pascal}Screen.java</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/gui/{guiPath}.png</code>
        <code class="file-chip ltr mono">assets/{modId}/lang/fa_ir.json · container.{modId}.{guiPath}</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .gui-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-bottom: 10px;
  }
  .create-card {
    display: grid;
    gap: 8px;
    margin-top: 10px;
    padding: 10px;
    border: 1px dashed var(--border-strong);
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.02);
    text-align: right;
  }
  .gui-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 211, 138, 0.3);
    background: linear-gradient(180deg, rgba(255, 211, 138, 0.1), rgba(255, 211, 138, 0.02));
  }
  .gui-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .g-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(255, 211, 138, 0.14);
    border: 1px solid rgba(255, 211, 138, 0.34);
    flex: 0 0 auto;
  }
  .gui-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
    min-width: 0;
  }
  .section-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .two-col {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .canvas-scroll {
    overflow-x: auto;
    padding: 4px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: radial-gradient(circle at 25% 35%, rgba(255, 180, 84, 0.12), rgba(3, 7, 12, 0.7));
  }
  .gui-canvas {
    position: relative;
    margin: 0 auto;
    image-rendering: pixelated;
  }
  .gui-bg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
    border-radius: 4px;
  }
  .canvas-cell {
    position: absolute;
    padding: 0;
    border: 1px dashed rgba(255, 211, 138, 0.18);
    border-radius: 3px;
    background: transparent;
    cursor: pointer;
    transition: border-color 120ms ease, background 120ms ease;
  }
  .canvas-cell:hover {
    border-color: rgba(255, 211, 138, 0.65);
    background: rgba(255, 180, 84, 0.1);
  }
  .canvas-cell.selected {
    border-color: #ffd38a;
    box-shadow: 0 0 0 1px rgba(255, 211, 138, 0.7), 0 0 12px rgba(255, 180, 84, 0.45);
    background: rgba(255, 180, 84, 0.16);
  }
  .slot-face {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    font-size: 9px;
    font-weight: 700;
    color: #ffe7c4;
    cursor: grab;
    user-select: none;
  }
  .player-slot {
    position: absolute;
    border: 1px dashed rgba(150, 170, 196, 0.28);
    border-radius: 3px;
    background: rgba(150, 170, 196, 0.07);
    pointer-events: none;
  }
  .timing-note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 180, 84, 0.25);
    background: rgba(255, 180, 84, 0.06);
    color: #ffe0b5;
    font-size: 10.5px;
    line-height: 1.7;
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: rgba(5, 9, 15, 0.55);
    color: var(--muted);
    font-size: 11px;
    cursor: pointer;
    align-self: flex-start;
  }
  .toggle .knob {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #6d7484;
    transition: background 160ms ease;
  }
  .toggle.on {
    color: #1b1005;
    background: var(--accent);
    border-color: rgba(255, 224, 170, 0.7);
    font-weight: 700;
  }
  .toggle.on .knob {
    background: #1b1005;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  .rule-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .rule-num {
    width: 19px;
    height: 19px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-size: 10px;
    font-weight: 700;
    color: #1b1005;
    background: var(--accent);
    flex: 0 0 auto;
  }
  .rule-fields {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px;
    align-items: end;
    flex: 1 1 auto;
    min-width: 0;
  }
  .mini-field {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 9px;
    color: var(--muted);
    min-width: 0;
  }
  .mini-field span {
    white-space: nowrap;
  }
  .mini-field .input {
    padding: 3px 5px;
    font-size: 10.5px;
    min-width: 0;
    width: 100%;
  }
  .rule-arrow {
    display: none;
  }
  .rule-preview {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .small-ico {
    width: 24px;
    height: 24px;
    flex: 0 0 auto;
  }
  .sync-card p {
    margin: 0;
    font-size: 11px;
    line-height: 1.9;
    color: var(--muted);
  }
  .sync-card strong {
    color: #ffe0b5;
  }
  .file-list {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    min-width: 0;
  }
  .file-chip {
    padding: 3px 7px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.45);
    color: #d8e2f0;
    font-size: 9.5px;
    max-width: 100%;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
  @media (max-width: 1100px) {
    .two-col {
      grid-template-columns: minmax(0, 1fr);
    }
    .rule-fields {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
