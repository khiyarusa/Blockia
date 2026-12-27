<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    FeatureFieldUpdate,
    FeatureKind,
    FeatureNode,
    Node,
    SpawnDimension,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const KINDS: { id: FeatureKind; label: string; hint: string }[] = [
    { id: 'ore', label: 'سنگ معدن (رگه‌ای)', hint: 'توی سنگ‌ها رگه می‌سازه؛ عمق و تعدادش رو با نمودار پایین تنظیم کن.' },
    { id: 'tree', label: 'درخت', hint: 'روی سطح زمین درخت می‌سازه؛ تنه و برگش رو انتخاب کن.' },
    { id: 'flower', label: 'گل و گیاه کوتاه', hint: 'روی سطح زمین گل یا گیاه کوتاه می‌کاره.' }
  ];
  const DIMENSIONS: { id: SpawnDimension; label: string }[] = [
    { id: 'overworld', label: 'دنیای معمولی (Overworld)' },
    { id: 'nether', label: 'دوزخ (Nether)' },
    { id: 'end', label: 'پایان (End)' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newKind = $state<FeatureKind>('ore');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let kindDraft = $state<FeatureKind>('ore');
  let blockDraft = $state('');
  let replaceDraft = $state('');
  let leafDraft = $state('');
  let minYDraft = $state(0);
  let maxYDraft = $state(48);
  let veinsDraft = $state(3);
  let sizeDraft = $state(5);
  let discardDraft = $state(0);
  let treeHeightDraft = $state(4);
  let biomesDraft = $state('');
  let dimensionDraft = $state<SpawnDimension>('overworld');

  const features = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'feature' }> => n.kind === 'feature')
  );
  const feature = $derived.by<FeatureNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'feature') return sel;
    return features[0] ?? null;
  });
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!feature || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === feature.uuid);
  });
  const featureJson = $derived(feature ? app.snapshot?.featureJson?.[feature.uuid] ?? '' : '');

  function syncFrom(f: FeatureNode | null) {
    if (!f) return;
    untrack(() => {
      nameFaDraft = f.nameFa;
      nameEnDraft = f.nameEn;
      kindDraft = f.featureKind;
      blockDraft = f.block;
      replaceDraft = f.replace;
      leafDraft = f.leafBlock;
      minYDraft = f.minY;
      maxYDraft = f.maxY;
      veinsDraft = f.veinsPerChunk;
      sizeDraft = f.veinSize;
      discardDraft = f.discardChance;
      treeHeightDraft = f.treeHeight;
      biomesDraft = f.targetBiomes.join(', ');
      dimensionDraft = f.dimension;
    });
  }

  $effect(() => {
    const uuid = feature?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(feature);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !feature) return null;
    return {
      code: 'command.feature',
      severity: 'error',
      nodeUuid: feature.uuid,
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

  async function setField(update: FeatureFieldUpdate) {
    if (!feature) return;
    await app.runCommand({ cmd: 'SetFeatureField', uuid: feature.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn', value: string) {
    if (!feature) return;
    const v = value.trim();
    if (v !== feature[field]) await setField({ field, value: v } as FeatureFieldUpdate);
  }

  async function commitString(field: 'block' | 'replace' | 'leafBlock', value: string) {
    if (!feature) return;
    const v = value.trim();
    if (v === feature[field]) return;
    if (field === 'block') blockDraft = v;
    else if (field === 'replace') replaceDraft = v;
    else leafDraft = v;
    await setField({ field, value: v } as FeatureFieldUpdate);
  }

  async function commitNumber(
    field: 'minY' | 'maxY' | 'veinsPerChunk' | 'veinSize' | 'discardChance' | 'treeHeight',
    raw: string
  ) {
    if (!feature) return;
    const v = field === 'minY' || field === 'maxY' || field === 'veinsPerChunk' || field === 'veinSize' || field === 'treeHeight'
      ? Math.round(Number(raw))
      : Number(raw);
    if (!Number.isFinite(v) || v === feature[field]) return;
    if (field === 'minY') minYDraft = v;
    else if (field === 'maxY') maxYDraft = v;
    else if (field === 'veinsPerChunk') veinsDraft = v;
    else if (field === 'veinSize') sizeDraft = v;
    else if (field === 'discardChance') discardDraft = v;
    else treeHeightDraft = v;
    await setField({ field, value: v } as FeatureFieldUpdate);
  }

  async function commitKind(kind: FeatureKind) {
    kindDraft = kind;
    if (feature && kind !== feature.featureKind) await setField({ field: 'kind', value: kind });
  }

  async function commitBiomes() {
    if (!feature) return;
    const biomes = biomesDraft.split(/[,\n،]/).map((b) => b.trim()).filter(Boolean);
    if (biomes.join('\n') === feature.targetBiomes.join('\n')) return;
    await setField({ field: 'targetBiomes', value: biomes });
  }

  async function commitDimension(value: SpawnDimension) {
    dimensionDraft = value;
    if (feature && value !== feature.dimension) await setField({ field: 'dimension', value });
  }

  function depthStyle(y: number): string {
    // World range -64..320 mapped 0%..100% from bottom.
    const pct = Math.max(0, Math.min(100, ((y + 64) / 384) * 100));
    return `${pct}%`;
  }
  const bandBottom = $derived(depthStyle(Math.min(minYDraft, maxYDraft)));
  const bandHeight = $derived(
    `${Math.max(2, Math.min(100, ((Math.abs(maxYDraft - minYDraft)) / 384) * 100))}%`
  );

  async function createFeature() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:feature`;
    const outcome = await app.runCommand({
      cmd: 'CreateFeature',
      id,
      nameFa: newFa.trim() || 'فیچر تازه',
      nameEn: newEn.trim() || 'New Feature',
      kind: newKind
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن فیچر نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'features');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeFeature() {
    if (!feature) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: feature.uuid });
    if (outcome) {
      app.notify('info', 'فیچر حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = features.find((f) => f.uuid !== feature.uuid);
      app.select(next?.uuid ?? null);
    }
  }
</script>

{#if !feature}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="feature" size={38} /></div>
      <h3>هنوز فیچر دنیایی نساختی</h3>
      <p>سنگ معدن، درخت یا گل بساز تا توی دنیای بازی تولید بشه.</p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-feature">
        <Icon name="plus" size={14} /> فیچر تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="feature-create-card">
          <div class="field">
            <label for="feature-new-kind">نوع فیچر</label>
            <select id="feature-new-kind" class="select" bind:value={newKind} data-testid="new-feature-kind">
              {#each KINDS as k (k.id)}<option value={k.id}>{k.label}</option>{/each}
            </select>
          </div>
          <div class="field">
            <label for="feature-new-fa">اسم فارسی</label>
            <input id="feature-new-fa" class="input" bind:value={newFa} data-testid="new-feature-fa" placeholder="سنگ اخگر" />
          </div>
          <div class="field">
            <label for="feature-new-en">اسم انگلیسی</label>
            <input id="feature-new-en" class="input ltr" bind:value={newEn} data-testid="new-feature-en" placeholder="Ember Ore" />
          </div>
          <div class="field">
            <label for="feature-new-id">شناسه</label>
            <input id="feature-new-id" class="input ltr mono" bind:value={newId} data-testid="new-feature-id" placeholder="firecraft:ember_ore" />
          </div>
          {#if createError}
            <div class="field-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createFeature} disabled={app.busy} data-testid="create-feature-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="feature-panel" data-testid="feature-section">
    <header class="feature-head">
      <div class="row">
        <span class="f-ico"><Icon name="feature" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ فیچر {feature.nameFa || feature.nameEn}</h3>
          <div class="ltr mono faint tiny">{feature.id}</div>
        </div>
        <button class="icon-btn danger" onclick={removeFeature} aria-label="حذف فیچر" data-testid="feature-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="feature-pills">
        <span class="pill accent">{KINDS.find((k) => k.id === kindDraft)?.label}</span>
        <span class="pill">بُعد: {DIMENSIONS.find((d) => d.id === dimensionDraft)?.label}</span>
        <span class="pill">{fa(veinsDraft)} در هر چانک</span>
      </div>
    </header>

    <section class="card">
      <div class="section-title">مشخصات فیچر</div>
      <div class="two-col">
        <div class="field">
          <label for="feature-name-fa">اسم فارسی</label>
          <input id="feature-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="feature-name-fa" />
        </div>
        <div class="field">
          <label for="feature-name-en">اسم انگلیسی</label>
          <input id="feature-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="feature-name-en" />
        </div>
      </div>
      <div class="field">
        <label for="feature-kind">نوع فیچر</label>
        <select
          id="feature-kind"
          class="select"
          value={kindDraft}
          onchange={(e) => commitKind((e.currentTarget as HTMLSelectElement).value as FeatureKind)}
          data-testid="feature-kind"
        >
          {#each KINDS as k (k.id)}<option value={k.id}>{k.label}</option>{/each}
        </select>
        <span class="hint">{KINDS.find((k) => k.id === kindDraft)?.hint}</span>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="feature-block">{kindDraft === 'ore' ? 'بلوک سنگ معدن' : kindDraft === 'tree' ? 'بلوک تنهٔ درخت' : 'بلوک گل/گیاه'}</label>
          <input
            id="feature-block"
            class="input ltr mono"
            bind:value={blockDraft}
            onchange={(e) => commitString('block', (e.currentTarget as HTMLInputElement).value)}
            data-testid="feature-block"
          />
          {#each issuesFor('block') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        {#if kindDraft === 'ore'}
          <div class="field">
            <label for="feature-replace">توی چه بلوکی جای بگیره؟</label>
            <input
              id="feature-replace"
              class="input ltr mono"
              bind:value={replaceDraft}
              onchange={(e) => commitString('replace', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-replace"
            />
            <span class="hint">مثلاً minecraft:stone یا minecraft:deepslate؛ سنگ معدن جای این بلوک‌ها می‌نشینه.</span>
            {#each issuesFor('replace') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        {:else if kindDraft === 'tree'}
          <div class="field">
            <label for="feature-leaf-block">بلوک برگ</label>
            <input
              id="feature-leaf-block"
              class="input ltr mono"
              bind:value={leafDraft}
              onchange={(e) => commitString('leafBlock', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-leaf-block"
            />
            {#each issuesFor('leafBlock') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        {/if}
      </div>
    </section>

    {#if kindDraft === 'ore'}
      <section class="card" data-testid="feature-depth-section">
        <div class="section-title">نمودار عمق سنگ معدن</div>
        <span class="hint">این نمودار دقیقاً از همون عددهایی ساخته می‌شه که توی فایل JSON می‌رن؛ جایی که نوار رنگیه سنگ معدن پیدا می‌شه.</span>
        <div class="depth-wrap">
          <div class="depth-chart" data-testid="ore-depth-chart" data-min-y={feature.minY} data-max-y={feature.maxY} data-veins={feature.veinsPerChunk} data-size={feature.veinSize}>
            <div class="depth-axis">
              <span>۳۲۰</span>
              <span>۶۴</span>
              <span>۰</span>
              <span>۶۴-</span>
            </div>
            <div class="depth-track">
              <div class="depth-band" style={`bottom:${bandBottom}; height:${bandHeight};`}>
                <span class="depth-label">سنگ معدن: {fa(minYDraft)} تا {fa(maxYDraft)}</span>
              </div>
              <div class="depth-surface" style={`bottom:${depthStyle(64)};`}><span>سطح دریا</span></div>
            </div>
          </div>
          <div class="depth-stats">
            <div class="stat"><strong>{fa(veinsDraft)}</strong><span>رگه در هر چانک</span></div>
            <div class="stat"><strong>{fa(sizeDraft)}</strong><span>بلوک در هر رگه</span></div>
            <div class="stat"><strong>{fa(discardDraft)}</strong><span>احتمال حذف در هوا</span></div>
          </div>
        </div>
        <div class="two-col">
          <div class="field">
            <label for="feature-min-y">کمترین عمق (Y)</label>
            <input
              id="feature-min-y"
              class="input"
              type="number"
              bind:value={minYDraft}
              onchange={(e) => commitNumber('minY', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-min-y"
            />
            {#each issuesFor('minY') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
          <div class="field">
            <label for="feature-max-y">بیشترین عمق (Y)</label>
            <input
              id="feature-max-y"
              class="input"
              type="number"
              bind:value={maxYDraft}
              onchange={(e) => commitNumber('maxY', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-max-y"
            />
            {#each issuesFor('maxY') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        </div>
        <div class="three-col">
          <div class="field">
            <label for="feature-veins">رگه در هر چانک</label>
            <input
              id="feature-veins"
              class="input"
              type="number"
              bind:value={veinsDraft}
              onchange={(e) => commitNumber('veinsPerChunk', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-veins"
            />
            <span class="hint">۱ تا ۶۴؛ عدد کم = کمیاب.</span>
            {#each issuesFor('veinsPerChunk') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
          <div class="field">
            <label for="feature-size">اندازهٔ هر رگه</label>
            <input
              id="feature-size"
              class="input"
              type="number"
              bind:value={sizeDraft}
              onchange={(e) => commitNumber('veinSize', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-size"
            />
            <span class="hint">۱ تا ۶۴ بلوک.</span>
            {#each issuesFor('veinSize') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
          <div class="field">
            <label for="feature-discard">حذف در هوا (۰ تا ۱)</label>
            <input
              id="feature-discard"
              class="input"
              type="number"
              step="0.05"
              bind:value={discardDraft}
              onchange={(e) => commitNumber('discardChance', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-discard"
            />
            {#each issuesFor('discardChance') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        </div>
      </section>
    {:else if kindDraft === 'tree'}
      <section class="card" data-testid="feature-tree-section">
        <div class="section-title">تنظیم درخت</div>
        <span class="hint">درخت روی سطح زمین ساخته می‌شه؛ ارتفاع تنه و تعدادش توی هر چانک رو تنظیم کن.</span>
        <div class="two-col">
          <div class="field">
            <label for="feature-tree-height">ارتفاع تنهٔ درخت</label>
            <input
              id="feature-tree-height"
              class="input"
              type="number"
              bind:value={treeHeightDraft}
              onchange={(e) => commitNumber('treeHeight', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-tree-height"
            />
            <span class="hint">۲ تا ۱۶ بلوک؛ برگ‌ها خودکار بالاش می‌شینن.</span>
            {#each issuesFor('treeHeight') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
          <div class="field">
            <label for="feature-veins">تعداد درخت در هر چانک</label>
            <input
              id="feature-veins"
              class="input"
              type="number"
              bind:value={veinsDraft}
              onchange={(e) => commitNumber('veinsPerChunk', (e.currentTarget as HTMLInputElement).value)}
              data-testid="feature-veins"
            />
            <span class="hint">۱ تا ۱۶؛ بیشتر از این جنگل خیلی شلوغ می‌شه.</span>
            {#each issuesFor('veinsPerChunk') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        </div>
      </section>
    {:else}
      <section class="card" data-testid="feature-flower-section">
        <div class="section-title">تنظیم گل و گیاه</div>
        <span class="hint">گل‌ها روی سطح زمین می‌کارن؛ تعداد در هر چانک رو با احتیاط زیاد کن تا زمین پر از گل نشه.</span>
        <div class="field">
          <label for="feature-veins">تعداد گل در هر چانک</label>
          <input
            id="feature-veins"
            class="input"
            type="number"
            bind:value={veinsDraft}
            onchange={(e) => commitNumber('veinsPerChunk', (e.currentTarget as HTMLInputElement).value)}
            data-testid="feature-veins"
          />
          <span class="hint">۱ تا ۶۴؛ عدد کم = کمیاب.</span>
          {#each issuesFor('veinsPerChunk') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </section>
    {/if}

    <section class="card">
      <div class="section-title">کجاها پیدا بشه؟</div>
      <div class="two-col">
        <div class="field">
          <label for="feature-dimension">بُعد</label>
          <select
            id="feature-dimension"
            class="select"
            value={dimensionDraft}
            onchange={(e) => commitDimension((e.currentTarget as HTMLSelectElement).value as SpawnDimension)}
            data-testid="feature-dimension"
          >
            {#each DIMENSIONS as d (d.id)}<option value={d.id}>{d.label}</option>{/each}
          </select>
        </div>
        <div class="field">
          <label for="feature-biomes">بایوم‌های هدف <span class="faint">(با ویرگول)</span></label>
          <input
            id="feature-biomes"
            class="input ltr mono"
            bind:value={biomesDraft}
            onchange={commitBiomes}
            data-testid="feature-biomes"
          />
          <span class="hint">مثل #minecraft:is_overworld یا minecraft:plains</span>
          {#each issuesFor('targetBiomes').concat(issues.filter((i) => i.field.startsWith('targetBiomes['))) as e (e.code + e.field + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="feature-json-section">
      <div class="section-title">JSON فیچر (۲۶٫۴٫۱)</div>
      <span class="hint">این همون فایل‌هایی‌ست که توی jar می‌رن: feature برای نوع و اندازه‌ها، placed_feature برای عمق و تعداد.</span>
      <pre class="json-preview ltr mono" data-testid="feature-json-preview">{featureJson}</pre>
    </section>
  </div>
{/if}

<style>
  .feature-panel {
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
  .feature-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 138, 60, 0.28);
    background: linear-gradient(180deg, rgba(255, 138, 60, 0.1), rgba(255, 138, 60, 0.02));
  }
  .f-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    color: #ffab73;
    background: rgba(255, 138, 60, 0.14);
    border: 1px solid rgba(255, 138, 60, 0.34);
    flex: 0 0 auto;
  }
  .feature-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .feature-pills {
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
  .depth-wrap {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 128px;
    gap: 10px;
    align-items: stretch;
  }
  .depth-chart {
    display: flex;
    gap: 6px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(3, 7, 12, 0.55);
    min-height: 150px;
  }
  .depth-axis {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    font-size: 9px;
    color: var(--muted);
    padding: 2px 0;
    flex: 0 0 auto;
  }
  .depth-track {
    position: relative;
    flex: 1;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: repeating-linear-gradient(
      to top,
      rgba(255, 255, 255, 0.025) 0,
      rgba(255, 255, 255, 0.025) 1px,
      transparent 1px,
      transparent 25%
    );
    overflow: hidden;
  }
  .depth-band {
    position: absolute;
    left: 18%;
    right: 18%;
    border-radius: 8px;
    background: linear-gradient(180deg, #ffb36b, #b34a18);
    border: 1px solid rgba(255, 224, 180, 0.65);
    box-shadow: 0 0 16px rgba(255, 138, 60, 0.28);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 2px;
    min-height: 6px;
  }
  .depth-label {
    font-size: 9.5px;
    font-weight: 600;
    color: #1a0d06;
    white-space: nowrap;
  }
  .depth-surface {
    position: absolute;
    left: 0;
    right: 0;
    border-top: 1px dashed rgba(120, 167, 255, 0.75);
  }
  .depth-surface span {
    position: absolute;
    left: 4px;
    top: -14px;
    font-size: 8.5px;
    color: #9cc3ff;
  }
  .depth-stats {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.4);
  }
  .stat strong {
    font-size: 14px;
    color: var(--accent);
  }
  .stat span {
    font-size: 9.5px;
    color: var(--muted);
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
