<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    CropDrop,
    CropFieldUpdate,
    CropNode,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const DROP_SUGGESTIONS: { item: string; min: number; max: number }[] = [
    { item: 'firecraft:ember_shard', min: 1, max: 2 },
    { item: 'minecraft:wheat', min: 1, max: 3 },
    { item: 'minecraft:wheat_seeds', min: 1, max: 5 },
    { item: 'minecraft:carrot', min: 1, max: 4 }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newStages = $state(5);
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let stagesDraft = $state(4);
  let growthDraft = $state(6);
  let lightDraft = $state(9);
  let farmlandRequiredDraft = $state(true);
  let farmlandBlockDraft = $state('minecraft:farmland');
  let bonemealDraft = $state(true);
  let bonemealStagesDraft = $state(2);
  let seedItemDraft = $state('');
  let leafColorDraft = $state('#4c9a53');
  let fruitColorDraft = $state('#ff8a3c');
  let dropsDraft = $state<CropDrop[]>([]);

  const crops = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'crop' }> => n.kind === 'crop')
  );
  const crop = $derived.by<CropNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'crop') return sel;
    return crops[0] ?? null;
  });
  const preview = $derived(crop ? app.snapshot?.cropPreview?.[crop.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!crop || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === crop.uuid);
  });

  function syncFrom(c: CropNode | null) {
    if (!c) return;
    untrack(() => {
      nameFaDraft = c.nameFa;
      nameEnDraft = c.nameEn;
      stagesDraft = c.stages;
      growthDraft = c.growthSpeed;
      lightDraft = c.lightNeed;
      farmlandRequiredDraft = c.farmlandRequired;
      farmlandBlockDraft = c.farmlandBlock;
      bonemealDraft = c.bonemeal;
      bonemealStagesDraft = c.bonemealStages;
      seedItemDraft = c.seedItem;
      leafColorDraft = c.leafColor;
      fruitColorDraft = c.fruitColor;
      dropsDraft = c.drops.map((d) => ({ ...d }));
    });
  }

  $effect(() => {
    const uuid = crop?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(crop);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !crop) return null;
    return {
      code: 'command.crop',
      severity: 'error',
      nodeUuid: crop.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }

  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter(
      (i) => i.field === field || i.field.startsWith(field + '[') || i.field.startsWith(field + '.')
    );
    const local = localIssue();
    if (
      local &&
      (local.field === field || local.field.startsWith(field + '[') || local.field.startsWith(field + '.')) &&
      !out.some((i) => i.messageFa === local.messageFa)
    ) {
      out.push(local);
    }
    return out;
  }

  async function setField(update: CropFieldUpdate) {
    if (!crop) return;
    await app.runCommand({ cmd: 'SetCropField', uuid: crop.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn' | 'farmlandBlock' | 'seedItem' | 'leafColor' | 'fruitColor', value: string) {
    if (!crop) return;
    const v = value.trim();
    if (v !== crop[field]) await setField({ field, value: v } as CropFieldUpdate);
  }

  async function commitNumber(
    field: 'stages' | 'growthSpeed' | 'lightNeed' | 'bonemealStages',
    raw: string
  ) {
    if (!crop) return;
    const parsed = Math.round(Number(raw));
    if (!Number.isFinite(parsed)) return;
    if (field === 'stages') stagesDraft = parsed;
    else if (field === 'growthSpeed') growthDraft = parsed;
    else if (field === 'lightNeed') lightDraft = parsed;
    else bonemealStagesDraft = parsed;
    if (parsed === crop[field]) return;
    await setField({ field, value: parsed } as CropFieldUpdate);
  }

  async function commitFarmlandRequired(value: boolean) {
    farmlandRequiredDraft = value;
    if (crop && value !== crop.farmlandRequired) {
      await setField({ field: 'farmlandRequired', value });
    }
  }

  async function commitBonemeal(value: boolean) {
    bonemealDraft = value;
    if (crop && value !== crop.bonemeal) {
      await setField({ field: 'bonemeal', value });
    }
  }

  async function commitDrops(next: CropDrop[]) {
    if (!crop) return;
    dropsDraft = next.map((d) => ({ ...d }));
    await setField({ field: 'drops', value: next });
  }

  async function updateDrop(index: number, key: keyof CropDrop, raw: string) {
    const next = dropsDraft.map((d) => ({ ...d }));
    if (key === 'item') {
      const v = raw.trim();
      if (next[index].item === v) return;
      next[index].item = v;
    } else {
      const v = key === 'chance' ? Number(raw) : Math.round(Number(raw));
      if (!Number.isFinite(v) || next[index][key] === v) return;
      next[index][key] = v;
    }
    await commitDrops(next);
  }

  async function addDrop() {
    const used = new Set(dropsDraft.map((d) => d.item));
    const pick = DROP_SUGGESTIONS.find((s) => !used.has(s.item)) ?? {
      item: 'minecraft:wheat',
      min: 1,
      max: 1
    };
    await commitDrops([
      ...dropsDraft,
      {
        stage: Math.max(0, stagesDraft - 1),
        item: pick.item,
        min: pick.min,
        max: pick.max,
        chance: 1.0
      }
    ]);
  }

  async function removeDrop(index: number) {
    await commitDrops(dropsDraft.filter((_, i) => i !== index));
  }

  async function createCrop() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:crop`;
    const outcome = await app.runCommand({
      cmd: 'CreateCrop',
      id,
      nameFa: newFa.trim() || 'گیاه تازه',
      nameEn: newEn.trim() || 'New Crop',
      stages: Math.round(Number(newStages)) || null
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن گیاه نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'crops');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeCrop() {
    if (!crop) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: crop.uuid });
    if (outcome) {
      app.notify('info', 'گیاه حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = crops.find((c) => c.uuid !== crop.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const cropPath = $derived(crop ? crop.id.split(':')[1] ?? crop.id : 'crop');
  const pascal = $derived(cropPath.split(/[/_]/).map((s) => s.charAt(0).toUpperCase() + s.slice(1)).join(''));
  const seedPath = $derived(
    crop ? crop.seedItem.split(':')[1] ?? crop.seedItem : 'crop_seeds'
  );
  const maxAge = $derived(Math.max(0, stagesDraft - 1));
</script>

{#if !crop}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="crop" size={38} /></div>
      <h3>هنوز گیاهی نساختی</h3>
      <p>
        گیاه با مرحله‌های رشد، حداقل نور، کود استخوانی، بلوک farmland و جایزهٔ هر مرحله بساز. گیاه روی سرور واقعاً
        با تیک‌های دنیا رشد می‌کنه و وقتی کامل شد میوه و دانه می‌ده.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-crop">
        <Icon name="plus" size={14} /> گیاه تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="crop-create-card">
          <div class="two-col">
            <div class="field">
              <label for="new-crop-fa">اسم فارسی</label>
              <input id="new-crop-fa" class="input" bind:value={newFa} data-testid="new-crop-fa" placeholder="گیاه اخگر" />
            </div>
            <div class="field">
              <label for="new-crop-en">اسم انگلیسی</label>
              <input id="new-crop-en" class="input ltr" bind:value={newEn} data-testid="new-crop-en" placeholder="Ember Crop" />
            </div>
          </div>
          <div class="two-col">
            <div class="field">
              <label for="new-crop-id">شناسه</label>
              <input id="new-crop-id" class="input ltr mono" bind:value={newId} data-testid="new-crop-id" placeholder="firecraft:ember_crop" />
            </div>
            <div class="field">
              <label for="new-crop-stages">تعداد مراحل (۲ تا ۸)</label>
              <input id="new-crop-stages" class="input" type="number" min="2" max="8" bind:value={newStages} data-testid="new-crop-stages" />
            </div>
          </div>
          {#if createError}
            <div class="field-error" data-testid="crop-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createCrop} disabled={app.busy} data-testid="create-crop-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="crop-panel" data-testid="crop-section">
    <header class="crop-head">
      <div class="row">
        <span class="c-ico"><Icon name="crop" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ گیاه {crop.nameFa || crop.nameEn}</h3>
          <div class="ltr mono faint tiny">{crop.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="crop-new">
          <Icon name="plus" size={13} /> گیاه تازه
        </button>
        <button class="icon-btn danger" onclick={removeCrop} aria-label="حذف گیاه" data-testid="crop-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="crop-pills">
        <span class="pill accent">{fa(stagesDraft)} مرحله رشد</span>
        <span class="pill">{preview?.lightLabelFa ?? `حداقل نور ${fa(lightDraft)}`}</span>
        <span class="pill">{dropsDraft.length ? `${fa(dropsDraft.length)} جایزه` : 'بدون جایزه'}</span>
        <span class="pill ltr mono">{seedItemDraft}</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="crop-create-card">
        <div class="two-col">
          <div class="field">
            <label for="new-crop-fa">اسم فارسی</label>
            <input id="new-crop-fa" class="input" bind:value={newFa} data-testid="new-crop-fa" />
          </div>
          <div class="field">
            <label for="new-crop-en">اسم انگلیسی</label>
            <input id="new-crop-en" class="input ltr" bind:value={newEn} data-testid="new-crop-en" />
          </div>
        </div>
        <div class="two-col">
          <div class="field">
            <label for="new-crop-id">شناسه</label>
            <input id="new-crop-id" class="input ltr mono" bind:value={newId} data-testid="new-crop-id" />
          </div>
          <div class="field">
            <label for="new-crop-stages">تعداد مراحل (۲ تا ۸)</label>
            <input id="new-crop-stages" class="input" type="number" min="2" max="8" bind:value={newStages} data-testid="new-crop-stages" />
          </div>
        </div>
        {#if createError}
          <div class="field-error" data-testid="crop-create-error"><Icon name="warning" size={12} /> {createError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createCrop} disabled={app.busy} data-testid="create-crop-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}
      <div class="field-error" data-testid="crop-command-error"><Icon name="warning" size={12} /> {localIssue()?.messageFa}</div>
    {/if}

    <section class="card" data-testid="crop-preview-section">
      <div class="section-title">مرحله‌های رشد و بافت‌ها</div>
      <div class="preview-box">
        {#if preview}
          <div class="seed-box">
            <PixelSwatch pixels={preview.seedPixels} size={16} display={44} radius={10} label="بافت دانه" />
            <span class="seed-cap">دانه</span>
          </div>
        {/if}
        <div class="grow">
          <div class="stage-strip">
            {#each preview?.stageStrip ?? [] as stage (stage.age)}
              <div
                class="stage-chip"
                class:mature={stage.mature}
                data-testid="crop-stage-chip"
                data-age={stage.age}
                data-mature={stage.mature ? 'true' : 'false'}
              >
                <PixelSwatch pixels={stage.pixels} size={16} display={42} radius={8} label={stage.labelFa} />
                <strong>مرحلهٔ {fa(stage.age)}</strong>
                <small>{stage.labelFa}</small>
              </div>
            {/each}
          </div>
          <div class="pill-row">
            <span class="pill">{preview?.lightLabelFa}</span>
            <span class="pill">{preview?.growthLabelFa}</span>
            <span class="pill">{preview?.farmlandLabelFa}</span>
            <span class="pill">{preview?.bonemealLabelFa}</span>
            <span class="pill">{preview?.seedLabelFa}</span>
          </div>
        </div>
      </div>
      {#if (preview?.dropLabelsFa ?? []).length > 0}
        <div class="drop-preview" data-testid="crop-drop-preview">
          {#each preview?.dropLabelsFa ?? [] as label (label)}
            <span class="pill">{label}</span>
          {/each}
        </div>
      {/if}
      <div class="timing-note" data-testid="crop-growth-note">
        <Icon name="info" size={13} />
        گیاه فقط وقتی روی {farmlandRequiredDraft ? farmlandBlockDraft : 'هر بلوک مجاز'} و با نور کافی باشه سبز می‌شه؛
        هر بار که تیک تصادفی دنیا بهش بخوره یک مرحله جلو می‌ره.
      </div>
    </section>

    <section class="card" data-testid="crop-title-section">
      <div class="section-title">عنوان گیاه</div>
      <div class="two-col">
        <div class="field">
          <label for="crop-name-fa">اسم فارسی</label>
          <input
            id="crop-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="crop-name-fa"
          />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="crop-name-en">اسم انگلیسی</label>
          <input
            id="crop-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="crop-name-en"
          />
        </div>
      </div>
    </section>

    <section class="card" data-testid="crop-growth-section">
      <div class="section-title">رشد، نور و خاک</div>
      <div class="two-col">
        <div class="field">
          <label for="crop-stages">تعداد مراحل رشد (۲ تا ۸)</label>
          <input
            id="crop-stages"
            class="input"
            type="number"
            min="2"
            max="8"
            bind:value={stagesDraft}
            onchange={(e) => commitNumber('stages', (e.currentTarget as HTMLInputElement).value)}
            data-testid="crop-stages"
          />
          {#each issuesFor('stages') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="crop-stages-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="crop-growth">سرعت رشد (۱ تا ۱۰)</label>
          <input
            id="crop-growth"
            class="input"
            type="number"
            min="1"
            max="10"
            bind:value={growthDraft}
            onchange={(e) => commitNumber('growthSpeed', (e.currentTarget as HTMLInputElement).value)}
            data-testid="crop-growth"
          />
          {#each issuesFor('growthSpeed') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="crop-growth-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="crop-light">حداقل نور (۰ تا ۱۵)</label>
          <input
            id="crop-light"
            class="input"
            type="number"
            min="0"
            max="15"
            bind:value={lightDraft}
            onchange={(e) => commitNumber('lightNeed', (e.currentTarget as HTMLInputElement).value)}
            data-testid="crop-light"
          />
          {#each issuesFor('lightNeed') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="crop-light-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label>قانون خاک (farmland)</label>
          <button
            class="toggle"
            class:on={farmlandRequiredDraft}
            role="switch"
            aria-checked={farmlandRequiredDraft}
            onclick={() => commitFarmlandRequired(!farmlandRequiredDraft)}
            data-testid="crop-farmland-required"
          >
            <span class="knob"></span>
            {farmlandRequiredDraft ? 'فقط روی farmland می‌شینه' : 'نیاز به farmland نداره'}
          </button>
          <span class="hint">اگر خاموش باشه گیاه روی هر بلوکی می‌تونه کاشته بشه.</span>
        </div>
      </div>
      {#if farmlandRequiredDraft}
        <div class="field">
          <label for="crop-farmland-block">بلوک farmland</label>
          <input
            id="crop-farmland-block"
            class="input ltr mono"
            bind:value={farmlandBlockDraft}
            onchange={() => commitText('farmlandBlock', farmlandBlockDraft)}
            data-testid="crop-farmland-block"
          />
          {#each issuesFor('farmlandBlock') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="crop-farmland-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card" data-testid="crop-bonemeal-section">
      <div class="section-title">کود استخوانی و دانه</div>
      <div class="two-col">
        <div class="field">
          <label>کود استخوانی</label>
          <button
            class="toggle"
            class:on={bonemealDraft}
            role="switch"
            aria-checked={bonemealDraft}
            onclick={() => commitBonemeal(!bonemealDraft)}
            data-testid="crop-bonemeal"
          >
            <span class="knob"></span>
            {bonemealDraft ? 'کود استخوانی روشن' : 'کود استخوانی خاموش'}
          </button>
          <span class="hint">با روشن بودن، استفاده از کود استخوانی گیاه رو چند مرحله جلو می‌بره.</span>
        </div>
        <div class="field">
          <label for="crop-bonemeal-stages">مرحله‌های جهش با کود (۱ تا ۴)</label>
          <input
            id="crop-bonemeal-stages"
            class="input"
            type="number"
            min="1"
            max="4"
            bind:value={bonemealStagesDraft}
            disabled={!bonemealDraft}
            onchange={(e) => commitNumber('bonemealStages', (e.currentTarget as HTMLInputElement).value)}
            data-testid="crop-bonemeal-stages"
          />
          {#each issuesFor('bonemealStages') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="crop-bonemeal-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="field">
        <label for="crop-seed-item">آیتم دانه</label>
        <input
          id="crop-seed-item"
          class="input ltr mono"
          bind:value={seedItemDraft}
          onchange={() => commitText('seedItem', seedItemDraft)}
          data-testid="crop-seed-item"
        />
        <span class="hint">دانه خودکار ساخته می‌شه و شناسه‌اش باید با اسم مود تو شروع بشه و تکراری نباشه.</span>
        {#each issuesFor('seedItem') as e (e.code + e.messageFa)}
          <div class="field-error" data-testid="crop-seed-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="crop-color-section">
      <div class="section-title">رنگ برگ و میوه</div>
      <div class="two-col">
        <div class="field">
          <label for="crop-leaf-color">رنگ برگ</label>
          <div class="color-row">
            <span class="color-dot" style:background={/^#[0-9a-fA-F]{6}$/.test(leafColorDraft) ? leafColorDraft : '#4c9a53'}></span>
            <input
              id="crop-leaf-color"
              class="input ltr mono"
              bind:value={leafColorDraft}
              onchange={() => commitText('leafColor', leafColorDraft)}
              data-testid="crop-leaf-color"
            />
          </div>
          {#each issuesFor('leafColor') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="crop-leaf-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="crop-fruit-color">رنگ میوه/محصول</label>
          <div class="color-row">
            <span class="color-dot" style:background={/^#[0-9a-fA-F]{6}$/.test(fruitColorDraft) ? fruitColorDraft : '#ff8a3c'}></span>
            <input
              id="crop-fruit-color"
              class="input ltr mono"
              bind:value={fruitColorDraft}
              onchange={() => commitText('fruitColor', fruitColorDraft)}
              data-testid="crop-fruit-color"
            />
          </div>
          {#each issuesFor('fruitColor') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="crop-fruit-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <span class="hint">بافت هر مرحله از همین دو رنگ ساخته می‌شه؛ برگ سبز می‌مونه و میوه فقط نزدیک مرحلهٔ آخر ظاهر می‌شه.</span>
    </section>

    <section class="card" data-testid="crop-drops-section">
      <div class="section-row">
        <div>
          <div class="section-title">جایزهٔ هر مرحله</div>
          <span class="hint">هر ردیف می‌گه وقتی گیاه در اون مرحله شکسته بشه چه آیتمی و با چه شانسی بریزه.</span>
        </div>
        <button class="btn small" onclick={addDrop} data-testid="crop-drop-add">
          <Icon name="plus" size={12} /> جایزه
        </button>
      </div>
      {#if dropsDraft.length === 0}
        <div class="timing-note" data-testid="crop-drop-empty">
          <Icon name="info" size={13} />
          هنوز جایزه‌ای نداری؛ گیاه رشد می‌کنه ولی وقت شکستن چیزی نمی‌ده.
        </div>
      {/if}
      {#each dropsDraft as d, i (i)}
        <div class="drop-row" data-testid="crop-drop-row">
          <span class="rule-num">{fa(i + 1)}</span>
          <div class="drop-fields">
            <label class="mini-field">
              <span>مرحله</span>
              <input
                class="input"
                type="number"
                min="0"
                max={maxAge}
                value={d.stage}
                onchange={(e) => updateDrop(i, 'stage', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`crop-drop-${i}-stage`}
              />
            </label>
            <label class="mini-field wide">
              <span>آیتم جایزه</span>
              <input
                class="input ltr mono"
                value={d.item}
                onchange={(e) => updateDrop(i, 'item', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`crop-drop-${i}-item`}
              />
            </label>
            <label class="mini-field">
              <span>کمترین</span>
              <input
                class="input"
                type="number"
                min="1"
                max="64"
                value={d.min}
                onchange={(e) => updateDrop(i, 'min', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`crop-drop-${i}-min`}
              />
            </label>
            <label class="mini-field">
              <span>بیشترین</span>
              <input
                class="input"
                type="number"
                min="1"
                max="64"
                value={d.max}
                onchange={(e) => updateDrop(i, 'max', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`crop-drop-${i}-max`}
              />
            </label>
            <label class="mini-field">
              <span>شانس</span>
              <input
                class="input"
                type="number"
                min="0.05"
                max="1"
                step="0.05"
                value={d.chance}
                onchange={(e) => updateDrop(i, 'chance', (e.currentTarget as HTMLInputElement).value)}
                data-testid={`crop-drop-${i}-chance`}
              />
            </label>
          </div>
          <button class="icon-btn danger small-ico" onclick={() => removeDrop(i)} aria-label="حذف جایزه" data-testid={`crop-drop-remove-${i}`}>
            <Icon name="trash" size={12} />
          </button>
        </div>
      {/each}
      {#each issuesFor('drops') as e (e.code + e.field + e.messageFa)}
        <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="crop-drop-issue">
          <Icon name="warning" size={12} /> {e.messageFa}
        </div>
      {/each}
    </section>

    <section class="card sync-card" data-testid="crop-sync-note">
      <div class="section-title">رشد سمت سرور، نمایش سمت بازیکن</div>
      <p>
        <strong>سرور</strong> تیک‌های تصادفی، نور، farmland، کود استخوانی، مرحلهٔ رشد و جایزهٔ لوت رو حساب می‌کنه.
        <strong>بازیکن</strong> فقط مدل و بافت همون مرحله رو می‌بینه. مدل هر مرحله از روی عدد age در blockstate انتخاب
        می‌شه و جدول لوت با match_block مرحلهٔ گیاه رو چک می‌کنه.
      </p>
    </section>

    <section class="card" data-testid="crop-export-section">
      <div class="section-title">فایل‌های خروجی این گیاه</div>
      <div class="file-list">
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/block/{pascal}Block.java</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModCrops.java</code>
        <code class="file-chip ltr mono">src/main/resources/assets/{modId}/blockstates/{cropPath}.json</code>
        <code class="file-chip ltr mono">assets/{modId}/models/block/{cropPath}_stage0…{maxAge}.json</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/block/{cropPath}_stage0…{maxAge}.png</code>
        <code class="file-chip ltr mono">assets/{modId}/textures/item/{seedPath}.png</code>
        <code class="file-chip ltr mono">data/{modId}/loot_table/blocks/{cropPath}.json</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .crop-panel {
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
  .crop-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(142, 208, 122, 0.34);
    background: linear-gradient(180deg, rgba(122, 196, 128, 0.12), rgba(122, 196, 128, 0.02));
  }
  .crop-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .c-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(122, 196, 128, 0.15);
    border: 1px solid rgba(142, 208, 122, 0.4);
    flex: 0 0 auto;
  }
  .crop-pills,
  .pill-row {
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
  .preview-box {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(142, 208, 122, 0.26);
    background: radial-gradient(circle at 15% 40%, rgba(122, 196, 128, 0.14), rgba(3, 7, 12, 0.62));
  }
  .seed-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    flex: 0 0 auto;
  }
  .seed-cap {
    font-size: 9.5px;
    color: var(--muted);
    white-space: nowrap;
  }
  .stage-strip {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 8px;
  }
  .stage-chip {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    min-width: 70px;
    padding: 6px 6px 5px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: rgba(5, 9, 15, 0.5);
    text-align: center;
  }
  .stage-chip strong {
    font-size: 10.5px;
    color: #e8eef8;
    white-space: nowrap;
  }
  .stage-chip small {
    font-size: 8.8px;
    color: var(--muted);
    line-height: 1.4;
  }
  .stage-chip.mature {
    border-color: rgba(255, 180, 84, 0.8);
    background: rgba(255, 180, 84, 0.12);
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
  .drop-preview {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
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
  }
  .toggle.on {
    color: #0c1a0d;
    background: #9bd68f;
    border-color: rgba(210, 245, 200, 0.7);
    font-weight: 700;
  }
  .toggle.on .knob {
    background: #0c1a0d;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
  }
  .color-row {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .color-dot {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    border: 1px solid var(--border-strong);
    flex: 0 0 auto;
  }
  .drop-row {
    display: flex;
    align-items: flex-start;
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
    color: #0c1a0d;
    background: #9bd68f;
    flex: 0 0 auto;
    margin-top: 2px;
  }
  .drop-fields {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 4px;
    align-items: end;
    flex: 1 1 auto;
    min-width: 0;
  }
  .mini-field.wide {
    grid-column: span 2;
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
    color: #cfeec8;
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
    .drop-fields {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
</style>
