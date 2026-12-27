<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    Node,
    SpawnDimension,
    StructureBlock,
    StructureFieldUpdate,
    StructureNode,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const DIMENSIONS: { id: SpawnDimension; label: string }[] = [
    { id: 'overworld', label: 'دنیای معمولی (Overworld)' },
    { id: 'nether', label: 'دوزخ (Nether)' },
    { id: 'end', label: 'پایان (End)' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newDimension = $state<SpawnDimension>('overworld');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let dimensionDraft = $state<SpawnDimension>('overworld');
  let biomesDraft = $state('');
  let spacingDraft = $state(32);
  let separationDraft = $state(8);
  let saltDraft = $state(1234567);
  let sizeDraft = $state(1);
  let lootDraft = $state('');
  let blocksDraft = $state<StructureBlock[]>([]);
  let addBlock = $state('firecraft:ember_block');
  let addX = $state(0);
  let addY = $state(0);
  let addZ = $state(0);

  const structures = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'structure' }> => n.kind === 'structure')
  );
  const structure = $derived.by<StructureNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'structure') return sel;
    return structures[0] ?? null;
  });
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!structure || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === structure.uuid);
  });
  const structureJson = $derived(structure ? app.snapshot?.structureJson?.[structure.uuid] ?? '' : '');
  const templateDims = $derived([
    Math.max(0, ...blocksDraft.map((b) => b.x)) + 1,
    Math.max(0, ...blocksDraft.map((b) => b.y)) + 1,
    Math.max(0, ...blocksDraft.map((b) => b.z)) + 1
  ]);

  function syncFrom(s: StructureNode | null) {
    if (!s) return;
    untrack(() => {
      nameFaDraft = s.nameFa;
      nameEnDraft = s.nameEn;
      dimensionDraft = s.dimension;
      biomesDraft = s.biomes.join(', ');
      spacingDraft = s.spacing;
      separationDraft = s.separation;
      saltDraft = s.salt;
      sizeDraft = s.size;
      lootDraft = s.lootTable;
      blocksDraft = s.blocks.map((b) => ({ ...b }));
    });
  }

  $effect(() => {
    const uuid = structure?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(structure);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !structure) return null;
    return {
      code: 'command.structure',
      severity: 'error',
      nodeUuid: structure.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field);
    const local = localIssue();
    if (local && local.field === field && !out.some((i) => i.messageFa === local.messageFa)) out.push(local);
    return out;
  }

  function issuesForPrefix(prefix: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field.startsWith(prefix));
    const local = localIssue();
    if (local && local.field.startsWith(prefix) && !out.some((i) => i.messageFa === local.messageFa)) out.push(local);
    return out;
  }

  async function setField(update: StructureFieldUpdate) {
    if (!structure) return;
    await app.runCommand({ cmd: 'SetStructureField', uuid: structure.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn', value: string) {
    if (!structure) return;
    const v = value.trim();
    if (v !== structure[field]) await setField({ field, value: v } as StructureFieldUpdate);
  }

  async function commitNumber(field: 'spacing' | 'separation' | 'salt' | 'size', raw: string) {
    if (!structure) return;
    const v = Math.round(Number(raw));
    if (!Number.isFinite(v) || v === structure[field]) return;
    if (field === 'spacing') spacingDraft = v;
    else if (field === 'separation') separationDraft = v;
    else if (field === 'salt') saltDraft = v;
    else sizeDraft = v;
    await setField({ field, value: v } as StructureFieldUpdate);
  }

  async function commitString(field: 'dimension' | 'lootTable', value: string) {
    if (!structure) return;
    if (field === 'dimension') {
      const v = value as SpawnDimension;
      dimensionDraft = v;
      if (v !== structure.dimension) await setField({ field: 'dimension', value: v });
    } else {
      const v = value.trim();
      lootDraft = v;
      if (v !== structure.lootTable) await setField({ field: 'lootTable', value: v });
    }
  }

  async function commitBiomes() {
    if (!structure) return;
    const biomes = biomesDraft.split(/[,\n،]/).map((b) => b.trim()).filter(Boolean);
    if (biomes.join('\n') === structure.biomes.join('\n')) return;
    await setField({ field: 'biomes', value: biomes });
  }

  async function commitBlocks(next: StructureBlock[]) {
    blocksDraft = next.map((b) => ({ ...b }));
    await setField({ field: 'blocks', value: blocksDraft });
  }

  async function addTemplateBlock() {
    if (!structure) return;
    await commitBlocks([
      ...blocksDraft,
      {
        block: addBlock.trim(),
        x: Math.max(0, Math.min(15, Math.round(Number(addX) || 0))),
        y: Math.max(0, Math.min(15, Math.round(Number(addY) || 0))),
        z: Math.max(0, Math.min(15, Math.round(Number(addZ) || 0)))
      }
    ]);
  }

  async function updateBlock(index: number, patch: Partial<StructureBlock>) {
    await commitBlocks(blocksDraft.map((b, i) => (i === index ? { ...b, ...patch } : b)));
  }

  async function removeBlock(index: number) {
    await commitBlocks(blocksDraft.filter((_, i) => i !== index));
  }

  async function createStructure() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:structure`;
    const outcome = await app.runCommand({
      cmd: 'CreateStructure',
      id,
      nameFa: newFa.trim() || 'سازهٔ تازه',
      nameEn: newEn.trim() || 'New Structure',
      dimension: newDimension
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن سازه نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'structures');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeStructure() {
    if (!structure) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: structure.uuid });
    if (outcome) {
      app.notify('info', 'سازه حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = structures.find((s) => s.uuid !== structure.uuid);
      app.select(next?.uuid ?? null);
    }
  }
</script>

{#if !structure}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="structure" size={38} /></div>
      <h3>هنوز سازه‌ای نساختی</h3>
      <p>قالب یه سازهٔ کوچک بساز، بلوکهاش رو بچین و بگو کجاها و با چه فاصله‌ای ظاهر بشه.</p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-structure">
        <Icon name="plus" size={14} /> سازهٔ تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="structure-create-card">
          <div class="field">
            <label for="structure-new-fa">اسم فارسی</label>
            <input id="structure-new-fa" class="input" bind:value={newFa} data-testid="new-structure-fa" placeholder="ویرانهٔ اخگر" />
          </div>
          <div class="field">
            <label for="structure-new-en">اسم انگلیسی</label>
            <input id="structure-new-en" class="input ltr" bind:value={newEn} data-testid="new-structure-en" placeholder="Ember Ruin" />
          </div>
          <div class="field">
            <label for="structure-new-id">شناسه</label>
            <input id="structure-new-id" class="input ltr mono" bind:value={newId} data-testid="new-structure-id" placeholder="firecraft:ember_ruin" />
          </div>
          <div class="field">
            <label for="structure-new-dimension">بُعد</label>
            <select id="structure-new-dimension" class="select" bind:value={newDimension} data-testid="new-structure-dimension">
              {#each DIMENSIONS as d (d.id)}<option value={d.id}>{d.label}</option>{/each}
            </select>
          </div>
          {#if createError}
            <div class="field-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createStructure} disabled={app.busy} data-testid="create-structure-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="structure-panel" data-testid="structure-section">
    <header class="structure-head">
      <div class="row">
        <span class="s-ico"><Icon name="structure" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ سازه {structure.nameFa || structure.nameEn}</h3>
          <div class="ltr mono faint tiny">{structure.id}</div>
        </div>
        <button class="icon-btn danger" onclick={removeStructure} aria-label="حذف سازه" data-testid="structure-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="structure-pills">
        <span class="pill accent">{DIMENSIONS.find((d) => d.id === dimensionDraft)?.label}</span>
        <span class="pill">فاصله {fa(spacingDraft)} چانک · جداکننده {fa(separationDraft)}</span>
        <span class="pill">قالب {templateDims[0]}×{templateDims[1]}×{templateDims[2]} · {fa(blocksDraft.length)} بلوک</span>
      </div>
    </header>

    <section class="card">
      <div class="section-title">مشخصات سازه و جای‌گذاری</div>
      <span class="hint">فاصله یعنی معمولاً هر چند چانک یه سازه پیدا می‌شه؛ جداکننده فاصلهٔ امن بین دو سازه‌ست و باید کمتر از فاصله باشه.</span>
      <div class="two-col">
        <div class="field">
          <label for="structure-name-fa">اسم فارسی</label>
          <input id="structure-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="structure-name-fa" />
        </div>
        <div class="field">
          <label for="structure-name-en">اسم انگلیسی</label>
          <input id="structure-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="structure-name-en" />
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="structure-dimension">بُعد</label>
          <select
            id="structure-dimension"
            class="select"
            value={dimensionDraft}
            onchange={(e) => commitString('dimension', (e.currentTarget as HTMLSelectElement).value)}
            data-testid="structure-dimension"
          >
            {#each DIMENSIONS as d (d.id)}<option value={d.id}>{d.label}</option>{/each}
          </select>
        </div>
        <div class="field">
          <label for="structure-biomes">بایوم‌ها <span class="faint">(با ویرگول)</span></label>
          <input
            id="structure-biomes"
            class="input ltr mono"
            bind:value={biomesDraft}
            onchange={commitBiomes}
            data-testid="structure-biomes"
          />
          {#each issuesFor('biomes').concat(issues.filter((i) => i.field.startsWith('biomes['))) as e (e.code + e.field + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="three-col">
        <div class="field">
          <label for="structure-spacing">فاصلهٔ سازه‌ها (چانک)</label>
          <input
            id="structure-spacing"
            class="input"
            type="number"
            bind:value={spacingDraft}
            onchange={(e) => commitNumber('spacing', (e.currentTarget as HTMLInputElement).value)}
            data-testid="structure-spacing"
          />
          {#each issuesFor('spacing') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="structure-separation">فاصلهٔ جداکننده</label>
          <input
            id="structure-separation"
            class="input"
            type="number"
            bind:value={separationDraft}
            onchange={(e) => commitNumber('separation', (e.currentTarget as HTMLInputElement).value)}
            data-testid="structure-separation"
          />
          {#each issuesFor('separation') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="structure-salt">نمک تصادفی</label>
          <input
            id="structure-salt"
            class="input"
            type="number"
            bind:value={saltDraft}
            onchange={(e) => commitNumber('salt', (e.currentTarget as HTMLInputElement).value)}
            data-testid="structure-salt"
          />
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="structure-size">عمق جیگسا (۱ تا ۷)</label>
          <input
            id="structure-size"
            class="input"
            type="number"
            bind:value={sizeDraft}
            onchange={(e) => commitNumber('size', (e.currentTarget as HTMLInputElement).value)}
            data-testid="structure-size"
          />
          <span class="hint">برای یه سازهٔ ساده ۱ کافیه؛ عدد بیشتر یعنی قطعه‌های زنجیره‌ای بیشتر.</span>
          {#each issuesFor('size') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="structure-loot">جدول لوت صندوق‌ها</label>
          <input
            id="structure-loot"
            class="input ltr mono"
            bind:value={lootDraft}
            onchange={(e) => commitString('lootTable', (e.currentTarget as HTMLInputElement).value)}
            data-testid="structure-loot"
            placeholder="minecraft:chests/simple_dungeon"
          />
          <span class="hint">اگه قالب صندوق داره، همین جدول لوت توی صندوق گذاشته می‌شه.</span>
          {#each issuesFor('lootTable') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="structure-template-section">
      <div class="section-title">قالب سازه (تا ۱۶×۱۶×۱۶)</div>
      <span class="hint">بلوک‌ها با مختصات نسبی از گوشهٔ قالب (۰ تا ۱۵) چیده می‌شن؛ پیش‌نمایش سه‌بعدی سمت چپ زنده به‌روز می‌شه.</span>
      {#if blocksDraft.length === 0}
        <div class="empty-members"><Icon name="info" size={13} /> قالب خالیه؛ از پایین بلوک اضافه کن.</div>
      {:else}
        <div class="block-list">
          {#each blocksDraft as b, i (i)}
            <div class="block-row" data-testid={`structure-block-${i}`}>
              <input
                class="input ltr mono grow"
                value={b.block}
                onchange={(e) => updateBlock(i, { block: (e.currentTarget as HTMLInputElement).value.trim() })}
                data-testid={`structure-block-id-${i}`}
                aria-label="بلوک"
              />
              <input class="input num" type="number" min="0" max="15" value={b.x} onchange={(e) => updateBlock(i, { x: Math.max(0, Math.min(15, Math.round(Number((e.currentTarget as HTMLInputElement).value) || 0))) })} data-testid={`structure-block-x-${i}`} aria-label="X" />
              <input class="input num" type="number" min="0" max="15" value={b.y} onchange={(e) => updateBlock(i, { y: Math.max(0, Math.min(15, Math.round(Number((e.currentTarget as HTMLInputElement).value) || 0))) })} data-testid={`structure-block-y-${i}`} aria-label="Y" />
              <input class="input num" type="number" min="0" max="15" value={b.z} onchange={(e) => updateBlock(i, { z: Math.max(0, Math.min(15, Math.round(Number((e.currentTarget as HTMLInputElement).value) || 0))) })} data-testid={`structure-block-z-${i}`} aria-label="Z" />
              <button class="icon-btn danger small" onclick={() => removeBlock(i)} aria-label="حذف بلوک" data-testid={`structure-block-remove-${i}`}>
                <Icon name="close" size={12} />
              </button>
            </div>
            {#each issuesForPrefix(`blocks[${i}]`) as e (e.code + e.field + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          {/each}
        </div>
      {/if}
      <div class="add-row">
        <input class="input ltr mono add-block" bind:value={addBlock} data-testid="structure-block-add-block" aria-label="بلوک تازه" />
        <input class="input num" type="number" bind:value={addX} data-testid="structure-block-add-x" aria-label="X تازه" />
        <input class="input num" type="number" bind:value={addY} data-testid="structure-block-add-y" aria-label="Y تازه" />
        <input class="input num" type="number" bind:value={addZ} data-testid="structure-block-add-z" aria-label="Z تازه" />
        <button class="btn small primary" onclick={addTemplateBlock} disabled={app.busy} data-testid="structure-block-add">
          <Icon name="plus" size={12} /> اضافه
        </button>
      </div>
      {#each issuesFor('blocks') as e (e.code + e.messageFa)}
        <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
      {#each issuesForPrefix('blocks[') as e (e.code + e.field + e.messageFa)}
        <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
    </section>

    {#if issuesFor('biomes').some((x) => x.severity === 'warning') || issuesFor('lootTable').some((x) => x.severity === 'warning')}
      <div class="field-warning">
        <Icon name="warning" size={12} />
        <span>{issuesFor('biomes').find((x) => x.severity === 'warning')?.messageFa ?? issuesFor('lootTable').find((x) => x.severity === 'warning')?.messageFa}</span>
      </div>
    {/if}

    <section class="card" data-testid="structure-json-section">
      <div class="section-title">JSON سازه و جای‌گذاری (۲۶٫۴٫۱)</div>
      <span class="hint">فایل‌های structure، structure_set، template_pool و تگ بایوم همگی از روی همین فرم ساخته می‌شن؛ قالب NBT هم جداگانه توی jar می‌ره.</span>
      <pre class="json-preview ltr mono" data-testid="structure-json-preview">{structureJson}</pre>
    </section>
  </div>
{/if}

<style>
  .structure-panel {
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
  .structure-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(156, 195, 255, 0.28);
    background: linear-gradient(180deg, rgba(156, 195, 255, 0.1), rgba(156, 195, 255, 0.02));
  }
  .s-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    color: #9cc3ff;
    background: rgba(156, 195, 255, 0.14);
    border: 1px solid rgba(156, 195, 255, 0.34);
    flex: 0 0 auto;
  }
  .structure-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .structure-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.35);
  }
  .two-col {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .three-col {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .block-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .block-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 40px 40px 40px auto;
    gap: 4px;
    align-items: center;
    padding: 5px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.38);
  }
  .block-row .input {
    padding: 4px 6px;
    font-size: 10.5px;
    min-width: 0;
  }
  .num {
    text-align: center;
  }
  .add-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
  }
  .add-row .input {
    padding: 4px 6px;
    font-size: 10.5px;
    flex: 1 1 62px;
    min-width: 56px;
  }
  .add-row .input.num {
    flex: 0 0 48px;
  }
  .add-row .add-block {
    flex: 1 1 100%;
  }
  .empty-members {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px;
    border-radius: 9px;
    border: 1px dashed var(--border);
    color: var(--muted);
    font-size: 11px;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  .json-preview {
    width: 100%;
    max-width: 100%;
    min-width: 0;
    box-sizing: border-box;
    margin: 0;
    padding: 8px;
    max-height: 220px;
    overflow: auto;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(3, 7, 12, 0.6);
    font-size: 9.5px;
    line-height: 1.55;
    color: #cfe3ff;
    text-align: left;
    direction: ltr;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  @media (max-width: 1100px) {
    .three-col {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
