<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    DimensionFieldUpdate,
    DimensionGenerator,
    DimensionNode,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const GENERATORS: { id: DimensionGenerator; label: string; hint: string }[] = [
    {
      id: 'flat',
      label: 'زمین تخت (سریع و سبک)',
      hint: 'لایه‌های سادهٔ سنگ و خاک؛ برای سیستم ضعیف سبک‌تره.'
    },
    {
      id: 'noise',
      label: 'زمین نویزی (شبیه دنیای اصلی)',
      hint: 'تپه و دره می‌سازه؛ بار اول کمی سنگین‌تر لود می‌شه.'
    }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let skylightDraft = $state(true);
  let ceilingDraft = $state(false);
  let fixedTimeDraft = $state(false);
  let scaleDraft = $state('1');
  let minYDraft = $state('0');
  let heightDraft = $state('256');
  let logicalHeightDraft = $state('256');
  let ambientLightDraft = $state('0.2');
  let skyColorDraft = $state('#78a7ff');
  let fogColorDraft = $state('#c0d8ff');
  let ambientColorDraft = $state('#0a0a0a');
  let generatorDraft = $state<DimensionGenerator>('flat');
  let topBlockDraft = $state('minecraft:grass_block');
  let portalBlockDraft = $state('');

  const dimensions = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'dimension' }> => n.kind === 'dimension')
  );
  const dimension = $derived.by<DimensionNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'dimension') return sel;
    return dimensions[0] ?? null;
  });
  const preview = $derived(
    dimension ? app.snapshot?.dimensionPreview?.[dimension.uuid] ?? null : null
  );
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!dimension || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === dimension.uuid);
  });

  const blockOptions = $derived.by(() => {
    const ids: string[] = [
      'minecraft:grass_block',
      'minecraft:stone',
      'minecraft:dirt',
      'minecraft:sand',
      'minecraft:netherrack',
      'minecraft:end_stone'
    ];
    for (const n of app.sortedNodes()) {
      if (n.kind === 'block' || n.kind === 'machine') ids.push(n.id);
    }
    ids.sort();
    return [...new Set(ids)];
  });
  const portalOptions = $derived.by(() => {
    const ids: string[] = [];
    for (const n of app.sortedNodes()) {
      if (n.kind === 'block' || n.kind === 'machine') ids.push(n.id);
    }
    ids.sort();
    return [...new Set(ids)];
  });
  const generatorMeta = $derived(GENERATORS.find((g) => g.id === generatorDraft) ?? GENERATORS[0]);

  function syncFrom(d: DimensionNode | null) {
    if (!d) return;
    untrack(() => {
      nameFaDraft = d.nameFa;
      nameEnDraft = d.nameEn;
      skylightDraft = d.hasSkylight;
      ceilingDraft = d.hasCeiling;
      fixedTimeDraft = d.hasFixedTime;
      scaleDraft = String(d.coordinateScale);
      minYDraft = String(d.minY);
      heightDraft = String(d.height);
      logicalHeightDraft = String(d.logicalHeight);
      ambientLightDraft = String(d.ambientLight);
      skyColorDraft = d.skyColor;
      fogColorDraft = d.fogColor;
      ambientColorDraft = d.ambientColor;
      generatorDraft = d.generator;
      topBlockDraft = d.topBlock;
      portalBlockDraft = d.portalBlock;
    });
  }

  $effect(() => {
    const uuid = dimension?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(dimension);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR');
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !dimension) return null;
    return {
      code: 'dimension.command',
      severity: 'error',
      nodeUuid: dimension.uuid,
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

  async function setField(update: DimensionFieldUpdate) {
    if (!dimension) return;
    const outcome = await app.runCommand({ cmd: 'SetDimensionField', uuid: dimension.uuid, update });
    if (!outcome) syncFrom(dimension);
    return outcome;
  }

  async function commitText(field: 'nameFa' | 'nameEn', value: string) {
    if (!dimension) return;
    const v = value.trim();
    if (v !== dimension[field]) await setField({ field, value: v } as DimensionFieldUpdate);
  }

  async function commitColor(field: 'skyColor' | 'fogColor' | 'ambientColor', value: string) {
    if (!dimension) return;
    const v = value.trim();
    if (v !== dimension[field]) {
      const ok = await setField({ field, value: v } as DimensionFieldUpdate);
      if (!ok) {
        if (field === 'skyColor') skyColorDraft = dimension.skyColor;
        else if (field === 'fogColor') fogColorDraft = dimension.fogColor;
        else ambientColorDraft = dimension.ambientColor;
      }
    }
  }

  async function commitFlag(field: 'hasSkylight' | 'hasCeiling' | 'hasFixedTime', value: boolean) {
    if (!dimension) return;
    if (value !== dimension[field]) await setField({ field, value } as DimensionFieldUpdate);
  }

  async function commitGenerator(value: DimensionGenerator) {
    generatorDraft = value;
    if (dimension && value !== dimension.generator) await setField({ field: 'generator', value });
  }

  function resetNumberDraft(
    field: 'coordinateScale' | 'minY' | 'height' | 'logicalHeight' | 'ambientLight'
  ) {
    if (!dimension) return;
    if (field === 'coordinateScale') scaleDraft = String(dimension.coordinateScale);
    else if (field === 'minY') minYDraft = String(dimension.minY);
    else if (field === 'height') heightDraft = String(dimension.height);
    else if (field === 'logicalHeight') logicalHeightDraft = String(dimension.logicalHeight);
    else ambientLightDraft = String(dimension.ambientLight);
  }

  async function commitNumber(
    field: 'coordinateScale' | 'minY' | 'height' | 'logicalHeight' | 'ambientLight',
    raw: string
  ) {
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) {
      resetNumberDraft(field);
      return;
    }
    if (dimension && parsed !== dimension[field]) {
      const ok = await setField({ field, value: parsed } as DimensionFieldUpdate);
      if (!ok) resetNumberDraft(field);
    }
  }

  async function commitBlock(field: 'topBlock' | 'portalBlock', value: string) {
    if (!dimension) return;
    const v = value.trim();
    if (v !== dimension[field]) {
      const ok = await setField({ field, value: v } as DimensionFieldUpdate);
      if (!ok) {
        if (field === 'topBlock') topBlockDraft = dimension.topBlock;
        else portalBlockDraft = dimension.portalBlock;
      }
    }
  }

  async function createDimension() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:dimension`;
    const outcome = await app.runCommand({
      cmd: 'CreateDimension',
      id,
      nameFa: newFa.trim() || 'بعد تازه',
      nameEn: newEn.trim() || 'New Dimension'
    });
    if (!outcome) {
      const err = app.errorField?.message ?? 'ساختن بعد نشد.';
      createError = err;
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'dimensions');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeDimension() {
    if (!dimension) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: dimension.uuid });
    if (outcome) {
      app.notify('info', 'بعد حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = dimensions.find((d) => d.uuid !== dimension.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const dimPath = $derived((dimension?.id ?? 'dimension').split(':').slice(1).join('/') || 'dimension');
  const swatch = (color: string) => (/^#[0-9a-fA-F]{6}$/.test(color.trim()) ? color.trim() : '#222222');
</script>

{#if !dimension}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="dimension" size={38} /></div>
      <h3>هنوز بعدی نساختی</h3>
      <p>
        بعد بساز تا آسمان، مه، زمان و ارتفاع یه دنیای تازه رو تنظیم کنی. بلوک پورتال هم فقط
        برای ثبت و اتصال با منطق سرور نگه داشته می‌شه.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-dimension">
        <Icon name="plus" size={14} /> بعد تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="dimension-create-card">
          <div class="two-col">
            <div class="field">
              <label for="new-dimension-fa">اسم فارسی</label>
              <input id="new-dimension-fa" class="input" bind:value={newFa} data-testid="new-dimension-fa" placeholder="قلمرو اخگر" />
            </div>
            <div class="field">
              <label for="new-dimension-en">اسم انگلیسی</label>
              <input id="new-dimension-en" class="input ltr" bind:value={newEn} data-testid="new-dimension-en" placeholder="Ember Realm" />
            </div>
          </div>
          <div class="field">
            <label for="new-dimension-id">شناسه</label>
            <input id="new-dimension-id" class="input ltr mono" bind:value={newId} data-testid="new-dimension-id" placeholder="firecraft:ember_realm" />
          </div>
          {#if createError}
            <div class="field-error" data-testid="dimension-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createDimension} disabled={app.busy} data-testid="create-dimension-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="dimension-panel" data-testid="dimension-section">
    <header class="dim-head">
      <div class="row">
        <span class="d-ico"><Icon name="dimension" size={15} /></span>
        <div class="grow">
          <h3>بعد {dimension.nameFa || dimension.nameEn}</h3>
          <div class="ltr mono faint tiny">{dimension.id}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="dimension-new">
          <Icon name="plus" size={13} /> بعد تازه
        </button>
        <button class="icon-btn danger" onclick={removeDimension} aria-label="حذف بعد" data-testid="dimension-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="dim-pills">
        <span class="pill accent">{preview?.generatorLabelFa ?? generatorMeta.label}</span>
        <span class="pill">{preview?.timeLabelFa ?? (dimension.hasFixedTime ? 'زمان ثابت' : 'چرخهٔ روز و شب')}</span>
        <span class="pill">{preview?.portalLabelFa ?? 'بدون بلوک پورتال'}</span>
        <span class="pill">{fa(dimension.height)} بلوک ارتفاع</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="dimension-create-card">
        <div class="two-col">
          <div class="field">
            <label for="new-dimension-fa">اسم فارسی</label>
            <input id="new-dimension-fa" class="input" bind:value={newFa} data-testid="new-dimension-fa" />
          </div>
          <div class="field">
            <label for="new-dimension-en">اسم انگلیسی</label>
            <input id="new-dimension-en" class="input ltr" bind:value={newEn} data-testid="new-dimension-en" />
          </div>
        </div>
        <div class="field">
          <label for="new-dimension-id">شناسه</label>
          <input id="new-dimension-id" class="input ltr mono" bind:value={newId} data-testid="new-dimension-id" />
        </div>
        {#if createError}
          <div class="field-error" data-testid="dimension-create-error"><Icon name="warning" size={12} /> {createError}</div>
        {/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createDimension} disabled={app.busy} data-testid="create-dimension-submit">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    {#if localIssue()}
      <div class="field-error" data-testid="dimension-command-error"><Icon name="warning" size={12} /> {localIssue()?.messageFa}</div>
    {/if}

    <section class="card preview-card" data-testid="dimension-preview-section">
      <div class="preview-top">
        <div class="sky-tile" style={`background: linear-gradient(150deg, ${swatch(dimension.skyColor)}, ${swatch(dimension.fogColor)})`}>
          <span class="sun-dot" style={`background:${swatch(dimension.ambientColor)}`}></span>
        </div>
        <div class="grow">
          <div class="pv-title">{nameFaDraft || nameEnDraft || dimension.id}</div>
          <div class="pv-ids ltr mono faint tiny">{preview?.dimensionId} • {preview?.typeId}</div>
        </div>
        <span class="gen-badge">{preview?.generatorLabelFa ?? generatorMeta.label}</span>
      </div>
      <div class="pv-rows">
        <div><span class="pv-k">آسمان و نور:</span> {preview?.flagsLabelFa}</div>
        <div><span class="pv-k">زمان:</span> {preview?.timeLabelFa}</div>
        <div><span class="pv-k">پورتال:</span> {preview?.portalLabelFa}</div>
        <div><span class="pv-k">مقیاس مختصات:</span> {fa(dimension.coordinateScale)}</div>
      </div>
      {#if preview?.warningsFa?.length}
        <ul class="warning-list" data-testid="dimension-warnings">
          {#each preview.warningsFa as w (w)}
            <li class="warn-row"><Icon name="warning" size={12} /> {w}</li>
          {/each}
        </ul>
      {/if}
      <p class="advanced-note" data-testid="dimension-advanced-note">{preview?.advancedNoteFa}</p>
      <details class="json-details" open>
        <summary>پیش‌نمایش فایل بعد (LevelStem)</summary>
        <pre class="json-preview ltr mono" data-testid="dimension-json-preview">{preview?.dimensionJsonPreview}</pre>
      </details>
      <details class="json-details" open>
        <summary>پیش‌نمایش نوع بعد (DimensionType)</summary>
        <pre class="json-preview ltr mono" data-testid="dimension-type-json-preview">{preview?.typeJsonPreview}</pre>
      </details>
    </section>

    <section class="card" data-testid="dimension-sky-section">
      <div class="section-title">آسمان، زمان و ارتفاع</div>
      <div class="sky-row">
        <div class="swatch-box">
          <span class="swatch" style={`background:${swatch(skyColorDraft)}`}></span>
          <span class="swatch-label">آسمان</span>
        </div>
        <div class="swatch-box">
          <span class="swatch" style={`background:${swatch(fogColorDraft)}`}></span>
          <span class="swatch-label">مه</span>
        </div>
        <div class="swatch-box">
          <span class="swatch" style={`background:${swatch(ambientColorDraft)}`}></span>
          <span class="swatch-label">نور محیطی</span>
        </div>
      </div>
      <div class="three-col">
        <div class="field">
          <label for="dimension-sky-color">رنگ آسمان</label>
          <input
            id="dimension-sky-color"
            class="input ltr mono"
            bind:value={skyColorDraft}
            onchange={() => commitColor('skyColor', skyColorDraft)}
            data-testid="dimension-sky-color"
            placeholder="#78a7ff"
          />
          {#each issuesFor('skyColor') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-sky-color-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="dimension-fog-color">رنگ مه</label>
          <input
            id="dimension-fog-color"
            class="input ltr mono"
            bind:value={fogColorDraft}
            onchange={() => commitColor('fogColor', fogColorDraft)}
            data-testid="dimension-fog-color"
            placeholder="#c0d8ff"
          />
          {#each issuesFor('fogColor') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-fog-color-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="dimension-ambient-color">رنگ نور محیطی</label>
          <input
            id="dimension-ambient-color"
            class="input ltr mono"
            bind:value={ambientColorDraft}
            onchange={() => commitColor('ambientColor', ambientColorDraft)}
            data-testid="dimension-ambient-color"
            placeholder="#0a0a0a"
          />
          {#each issuesFor('ambientColor') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-ambient-color-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="three-col">
        <div class="field">
          <label for="dimension-ambient-light">نور محیطی (۰ تا ۱)</label>
          <input
            id="dimension-ambient-light"
            class="input"
            type="number"
            step="0.05"
            min="0"
            max="1"
            value={ambientLightDraft}
            onchange={(e) => commitNumber('ambientLight', (e.currentTarget as HTMLInputElement).value)}
            data-testid="dimension-ambient-light"
          />
          <span class="hint">۰ تاریک مثل غار، ۱ کاملاً روشن.</span>
          {#each issuesFor('ambientLight') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-ambient-light-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field checkbox-field">
          <label class="check-label">
            <input
              type="checkbox"
              checked={skylightDraft}
              onchange={(e) => commitFlag('hasSkylight', (e.currentTarget as HTMLInputElement).checked)}
              data-testid="dimension-skylight"
            />
            <span>آسمان باز و نور خورشید</span>
          </label>
          <span class="hint">اگه خاموش باشه بعد تاریک‌تر می‌شه؛ مثل دوزخ.</span>
        </div>
        <div class="field checkbox-field">
          <label class="check-label">
            <input
              type="checkbox"
              checked={ceilingDraft}
              onchange={(e) => commitFlag('hasCeiling', (e.currentTarget as HTMLInputElement).checked)}
              data-testid="dimension-ceiling"
            />
            <span>سقف سنگی داره</span>
          </label>
          <span class="hint">با سقف، تخت خواب و لنگر احیا کار نمی‌کنن.</span>
        </div>
      </div>
      <label class="check-label wide-check">
        <input
          type="checkbox"
          checked={fixedTimeDraft}
          onchange={(e) => commitFlag('hasFixedTime', (e.currentTarget as HTMLInputElement).checked)}
          data-testid="dimension-fixed-time"
        />
        <span>زمان ثابت باشه (خورشید حرکت نکنه)</span>
      </label>
      {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
        <div class="field-error" data-testid="dimension-name-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
    </section>

    <section class="card" data-testid="dimension-shape-section">
      <div class="section-title">اندازه و تولید زمین</div>
      <div class="three-col">
        <div class="field">
          <label for="dimension-min-y">کمترین ارتفاع</label>
          <input
            id="dimension-min-y"
            class="input"
            type="number"
            min="-64"
            max="0"
            value={minYDraft}
            onchange={(e) => commitNumber('minY', (e.currentTarget as HTMLInputElement).value)}
            data-testid="dimension-min-y"
          />
          <span class="hint">بین ۱-۶۴ تا ۰.</span>
          {#each issuesFor('minY') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-min-y-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="dimension-height">ارتفاع کل</label>
          <input
            id="dimension-height"
            class="input"
            type="number"
            step="16"
            min="16"
            max="384"
            value={heightDraft}
            onchange={(e) => commitNumber('height', (e.currentTarget as HTMLInputElement).value)}
            data-testid="dimension-height"
          />
          <span class="hint">مضرب ۱۶ و بین ۱۶ تا ۳۸۴.</span>
          {#each issuesFor('height') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-height-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="dimension-logical-height">ارتفاع منطقی</label>
          <input
            id="dimension-logical-height"
            class="input"
            type="number"
            min="1"
            value={logicalHeightDraft}
            onchange={(e) => commitNumber('logicalHeight', (e.currentTarget as HTMLInputElement).value)}
            data-testid="dimension-logical-height"
          />
          <span class="hint">از صفر بیشتر و از ارتفاع کل کمتر یا مساوی.</span>
          {#each issuesFor('logicalHeight') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-logical-height-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="dimension-coordinate-scale">مقیاس مختصات</label>
          <input
            id="dimension-coordinate-scale"
            class="input"
            type="number"
            step="0.1"
            min="0.1"
            max="16"
            value={scaleDraft}
            onchange={(e) => commitNumber('coordinateScale', (e.currentTarget as HTMLInputElement).value)}
            data-testid="dimension-coordinate-scale"
          />
          <span class="hint">دنیای معمولی ۱، دوزخ ۸؛ بین ۰.۱ تا ۱۶.</span>
          {#each issuesFor('coordinateScale') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-coordinate-scale-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="dimension-generator">نوع تولید زمین</label>
          <select
            id="dimension-generator"
            class="select"
            value={generatorDraft}
            onchange={(e) => commitGenerator((e.currentTarget as HTMLSelectElement).value as DimensionGenerator)}
            data-testid="dimension-generator"
          >
            {#each GENERATORS as g (g.id)}<option value={g.id}>{g.label}</option>{/each}
          </select>
          <span class="hint">{generatorMeta.hint}</span>
          {#each issuesFor('generator') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-generator-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="dimension-blocks-section">
      <div class="section-title">تولید زمین و بلوک پورتال</div>
      <div class="two-col">
        <div class="field">
          <label for="dimension-top-block">بلوک رویی زمین</label>
          <input
            id="dimension-top-block"
            class="input ltr mono"
            list="dimension-top-block-options"
            bind:value={topBlockDraft}
            onchange={() => commitBlock('topBlock', topBlockDraft)}
            data-testid="dimension-top-block"
          />
          <datalist id="dimension-top-block-options">
            {#each blockOptions as opt (opt)}<option value={opt}></option>{/each}
          </datalist>
          <span class="hint">برای زمین تخت، سطح رویی از این بلوک ساخته می‌شه.</span>
          {#each issuesFor('topBlock') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-top-block-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="dimension-portal-block">بلوک پورتال</label>
          <select
            id="dimension-portal-block"
            class="select ltr mono"
            value={portalBlockDraft}
            onchange={(e) => {
              portalBlockDraft = (e.currentTarget as HTMLSelectElement).value;
              commitBlock('portalBlock', portalBlockDraft);
            }}
            data-testid="dimension-portal"
          >
            <option value="">بدون پورتال</option>
            {#each portalOptions as opt (opt)}<option value={opt}>{opt}</option>{/each}
            {#if portalBlockDraft && !portalOptions.includes(portalBlockDraft)}
              <option value={portalBlockDraft}>{portalBlockDraft}</option>
            {/if}
          </select>
          <span class="hint">خالی بذاری یعنی پورتال نساخته؛ فقط با دستور به بعد می‌رسی.</span>
          {#each issuesFor('portalBlock') as e (e.code + e.messageFa)}
            <div class="field-error" data-testid="dimension-portal-issue"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="dimension-names-section">
      <div class="section-title">عنوان بعد</div>
      <div class="two-col">
        <div class="field">
          <label for="dimension-name-fa">اسم فارسی</label>
          <input
            id="dimension-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => commitText('nameFa', nameFaDraft)}
            data-testid="dimension-name-fa"
          />
        </div>
        <div class="field">
          <label for="dimension-name-en">اسم انگلیسی</label>
          <input
            id="dimension-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => commitText('nameEn', nameEnDraft)}
            data-testid="dimension-name-en"
          />
        </div>
      </div>
    </section>

    <section class="card sync-card" data-testid="dimension-sync-note">
      <div class="section-title">نکته‌های مهم و محدودیت‌ها</div>
      <p>
        <strong>سرور</strong> فایل‌های بعد و <span class="ltr mono">dimension_type</span> رو از
        داخل دیتاپک می‌خونه و بازی می‌تونه با دستور <span class="ltr mono">execute in</span>
        توش اجرا کنه. <strong>بازیکن</strong> آسمان، مه و رنگ‌ها رو از همین JSON می‌بینه.
        ساخت پورتال خودکار، تله‌پورت و قانون خواب از JSON ساخته نمی‌شن؛ بلوک پورتال فقط
        به‌عنوان اتصال داده‌ای ذخیره می‌شه و باید با دستور یا منطق سرور وصلش کنی.
      </p>
    </section>

    <section class="card" data-testid="dimension-export-section">
      <div class="section-title">فایل‌های خروجی این بعد</div>
      <div class="file-list">
        <code class="file-chip ltr mono">data/{modId}/dimension/{dimPath}.json</code>
        <code class="file-chip ltr mono">data/{modId}/dimension_type/{dimPath}_type.json</code>
        <code class="file-chip ltr mono">data/{modId}/dimension_portal/{dimPath}.json</code>
        <code class="file-chip ltr mono">src/main/java/com/blockia/{modId}/registry/ModDimensions.java</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .dimension-panel {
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
  .dim-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: linear-gradient(145deg, rgba(92, 160, 255, 0.14), rgba(156, 123, 255, 0.06));
    text-align: right;
  }
  .dim-head h3 {
    margin: 0;
    font-size: 14px;
  }
  .d-ico {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 10px;
    background: rgba(92, 160, 255, 0.18);
    color: #9cc6ff;
  }
  .dim-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .pill {
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.04);
    font-size: 11px;
  }
  .pill.accent {
    border-color: rgba(92, 160, 255, 0.5);
    color: #b7d6ff;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.025);
    text-align: right;
  }
  .section-title {
    font-size: 12.5px;
    font-weight: 700;
  }
  .hint {
    font-size: 11px;
    color: var(--muted);
    line-height: 1.7;
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .three-col {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .field label {
    font-size: 11px;
    color: var(--muted);
  }
  .field-error {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    color: #ff8e8e;
    line-height: 1.6;
  }
  .sky-row {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .swatch-box {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.03);
  }
  .swatch {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    border: 1px solid rgba(255, 255, 255, 0.25);
  }
  .swatch-label {
    font-size: 11px;
    color: var(--muted);
  }
  .checkbox-field {
    justify-content: center;
  }
  .check-label {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    padding: 5px 6px;
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.03);
    cursor: pointer;
  }
  .wide-check {
    align-self: flex-start;
  }
  .preview-card {
    background: linear-gradient(160deg, rgba(28, 44, 72, 0.65), rgba(20, 18, 32, 0.55));
  }
  .preview-top {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .sky-tile {
    position: relative;
    width: 54px;
    height: 54px;
    border-radius: 14px;
    border: 1px solid rgba(255, 255, 255, 0.25);
    overflow: hidden;
    flex: 0 0 auto;
  }
  .sun-dot {
    position: absolute;
    inset-inline-start: 8px;
    top: 8px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    opacity: 0.85;
  }
  .pv-title {
    font-size: 14px;
    font-weight: 700;
  }
  .pv-ids {
    margin-top: 3px;
    overflow-wrap: anywhere;
    word-break: break-all;
    direction: ltr;
    text-align: right;
  }
  .gen-badge {
    align-self: flex-start;
    padding: 3px 8px;
    border-radius: 999px;
    font-size: 10.5px;
    border: 1px solid rgba(92, 160, 255, 0.45);
    color: #cfe2ff;
    white-space: nowrap;
  }
  .pv-rows {
    display: grid;
    gap: 4px;
    font-size: 11.5px;
    line-height: 1.7;
  }
  .pv-k {
    color: var(--muted);
  }
  .warning-list {
    display: grid;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .warn-row {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    font-size: 11px;
    line-height: 1.7;
    color: #ffc66d;
  }
  .advanced-note {
    margin: 0;
    padding: 7px 8px;
    border-radius: 10px;
    border: 1px dashed rgba(156, 123, 255, 0.35);
    background: rgba(156, 123, 255, 0.08);
    font-size: 11px;
    line-height: 1.8;
    color: #d8c8ff;
  }
  .json-details summary {
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
  }
  .json-preview {
    margin: 6px 0 0;
    padding: 8px;
    max-height: 190px;
    overflow: auto;
    border-radius: 10px;
    background: rgba(8, 6, 14, 0.6);
    border: 1px solid var(--border);
    font-size: 10.5px;
    line-height: 1.55;
    text-align: left;
    direction: ltr;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    word-break: break-word;
    max-width: 100%;
  }
  .sync-card p {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.8;
    color: var(--muted);
  }
  .file-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .file-chip {
    padding: 5px 7px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid var(--border);
    font-size: 10.5px;
    white-space: normal;
    overflow-wrap: anywhere;
    word-break: break-all;
    text-align: left;
    direction: ltr;
    max-width: 100%;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .grow {
    flex: 1 1 auto;
    min-width: 0;
  }
  .row.wrap {
    flex-wrap: wrap;
  }
  .btn.small {
    padding: 5px 9px;
    font-size: 11px;
  }
  @media (max-width: 720px) {
    .two-col,
    .three-col {
      grid-template-columns: 1fr;
    }
  }
</style>
