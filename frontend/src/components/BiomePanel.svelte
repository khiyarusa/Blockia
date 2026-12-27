<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    BiomeFeature,
    BiomeFeatureStep,
    BiomeFieldUpdate,
    BiomeNode,
    BiomeSpawnEntry,
    Node,
    SpawnDimension,
    SpawnGroup,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const DIMENSIONS: { id: SpawnDimension; label: string; hint: string }[] = [
    {
      id: 'overworld',
      label: 'دنیای معمولی (Overworld)',
      hint: 'ثبت توی داده‌ها انجام می‌شه، ولی Fabric API برای جا انداختن بایوم تازه توی نقشهٔ Overworld API پایدار نداره.'
    },
    {
      id: 'nether',
      label: 'دوزخ (Nether)',
      hint: 'با NetherBiomes طبق دما و بارش همین فرم توی نقشهٔ دوزخ جای‌گذاری می‌شه.'
    },
    {
      id: 'end',
      label: 'پایان (End)',
      hint: 'با TheEndBiomes به‌عنوان بایوم مرتفع پایان با وزن جای‌گذاری ثبت می‌شه.'
    }
  ];
  const GROUPS: { id: SpawnGroup; label: string }[] = [
    { id: 'monster', label: 'هیولا' },
    { id: 'creature', label: 'جانور' },
    { id: 'ambient', label: 'محیطی' }
  ];
  const FEATURE_STEPS: { id: BiomeFeatureStep; label: string }[] = [
    { id: 'raw_generation', label: 'تولید خام' },
    { id: 'lakes', label: 'دریاچه‌ها' },
    { id: 'local_modifications', label: 'تغییرات محلی' },
    { id: 'underground_structures', label: 'سازه‌های زیرزمینی' },
    { id: 'surface_structures', label: 'سازه‌های سطحی' },
    { id: 'strongholds', label: 'قلعه‌ها' },
    { id: 'underground_ores', label: 'سنگ‌ها و فلزها' },
    { id: 'underground_decoration', label: 'تزئین زیرزمین' },
    { id: 'fluid_springs', label: 'چشمه‌ها' },
    { id: 'vegetal_decoration', label: 'گیاه‌ها و درخت‌ها' },
    { id: 'top_layer_modification', label: 'لایهٔ رویی' }
  ];
  const COLORS: {
    field: 'skyColor' | 'fogColor' | 'waterColor' | 'grassColor' | 'foliageColor';
    draft: 'sky' | 'fog' | 'water' | 'grass' | 'foliage';
    label: string;
    hint: string;
  }[] = [
    { field: 'skyColor', draft: 'sky', label: 'رنگ آسمان', hint: 'پس‌زمینهٔ آسمان بایوم رو رنگی می‌کنه.' },
    { field: 'fogColor', draft: 'fog', label: 'رنگ مه', hint: 'مهٔ دوردست و افق رو می‌سازه.' },
    { field: 'waterColor', draft: 'water', label: 'رنگ آب', hint: 'رنگ آب و بارون توی این بایوم.' },
    { field: 'grassColor', draft: 'grass', label: 'رنگ چمن', hint: 'رنگ چمن و گیاه‌های کوتاه.' },
    { field: 'foliageColor', draft: 'foliage', label: 'رنگ برگ', hint: 'رنگ برگ درخت‌ها و بوته‌ها.' }
  ];

  let advancedOpen = $state(false);
  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newDimension = $state<SpawnDimension>('end');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let dimensionDraft = $state<SpawnDimension>('end');
  let temperatureDraft = $state(0.8);
  let downfallDraft = $state(0.4);
  let precipDraft = $state(true);
  let skyDraft = $state('#78a7ff');
  let fogDraft = $state('#c0d8ff');
  let waterDraft = $state('#3f76e4');
  let grassDraft = $state('#79c05a');
  let foliageDraft = $state('#59ae30');
  let musicSoundDraft = $state('');
  let musicMinDraft = $state(12000);
  let musicMaxDraft = $state(24000);
  let ambientDraft = $state('');
  let placementWeightDraft = $state(1);
  let spawnsDraft = $state<BiomeSpawnEntry[]>([]);
  let featuresDraft = $state<BiomeFeature[]>([]);
  let newSpawnMob = $state('minecraft:bat');
  let newSpawnGroup = $state<SpawnGroup>('ambient');
  let newSpawnWeight = $state(10);
  let newSpawnMin = $state(1);
  let newSpawnMax = $state(3);
  let newFeatureStep = $state<BiomeFeatureStep>('vegetal_decoration');
  let newFeatureId = $state('minecraft:patch_grass_plain');

  const biomes = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'biome' }> => n.kind === 'biome')
  );
  const biome = $derived.by<BiomeNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'biome') return sel;
    return biomes[0] ?? null;
  });
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!biome || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === biome.uuid);
  });
  const biomeJson = $derived(biome ? app.snapshot?.biomeJson?.[biome.uuid] ?? '' : '');
  const dimensionInfo = $derived(DIMENSIONS.find((d) => d.id === dimensionDraft) ?? DIMENSIONS[0]);

  function syncFrom(b: BiomeNode | null) {
    if (!b) return;
    untrack(() => {
      nameFaDraft = b.nameFa;
      nameEnDraft = b.nameEn;
      dimensionDraft = b.dimension;
      temperatureDraft = b.temperature;
      downfallDraft = b.downfall;
      precipDraft = b.hasPrecipitation;
      skyDraft = b.skyColor;
      fogDraft = b.fogColor;
      waterDraft = b.waterColor;
      grassDraft = b.grassColor;
      foliageDraft = b.foliageColor;
      musicSoundDraft = b.musicSound;
      musicMinDraft = b.musicMinDelay;
      musicMaxDraft = b.musicMaxDelay;
      ambientDraft = b.ambientSound;
      placementWeightDraft = b.placementWeight;
      spawnsDraft = b.spawns.map((s) => ({ ...s }));
      featuresDraft = b.features.map((f) => ({ ...f }));
    });
  }

  $effect(() => {
    const uuid = biome?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(biome);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function safeColor(value: string, fallback: string): string {
    return /^#[0-9a-fA-F]{6}$/.test(value.trim()) ? value.trim() : fallback;
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !biome) return null;
    return {
      code: 'command.biome',
      severity: 'error',
      nodeUuid: biome.uuid,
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
    if (local && local.field === field && !out.some((i) => i.messageFa === local.messageFa)) {
      out.push(local);
    }
    return out;
  }

  function issuesForPrefix(prefix: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field.startsWith(prefix));
    const local = localIssue();
    if (local && local.field.startsWith(prefix) && !out.some((i) => i.messageFa === local.messageFa)) {
      out.push(local);
    }
    return out;
  }

  async function setField(update: BiomeFieldUpdate) {
    if (!biome) return;
    await app.runCommand({ cmd: 'SetBiomeField', uuid: biome.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn', draft: string) {
    if (!biome) return;
    const v = draft.trim();
    if (v !== biome[field]) await setField({ field, value: v } as BiomeFieldUpdate);
  }

  async function commitNumber(
    field: 'temperature' | 'downfall' | 'placementWeight',
    raw: string
  ) {
    if (!biome) return;
    const v = Number(raw);
    if (!Number.isFinite(v)) return;
    if (v === biome[field]) return;
    await setField({ field, value: v } as BiomeFieldUpdate);
  }

  async function commitInt(
    field: 'musicMinDelay' | 'musicMaxDelay',
    raw: string
  ) {
    if (!biome) return;
    const v = Math.round(Number(raw));
    if (!Number.isFinite(v)) return;
    if (v === biome[field]) return;
    await setField({ field, value: v } as BiomeFieldUpdate);
  }

  async function commitColor(field: (typeof COLORS)[number]['field'], draft: 'sky' | 'fog' | 'water' | 'grass' | 'foliage', value: string) {
    const v = value.trim();
    if (draft === 'sky') skyDraft = v;
    else if (draft === 'fog') fogDraft = v;
    else if (draft === 'water') waterDraft = v;
    else if (draft === 'grass') grassDraft = v;
    else foliageDraft = v;
    if (!biome || v === biome[field]) return;
    await setField({ field, value: v } as BiomeFieldUpdate);
  }

  async function commitSound(field: 'musicSound' | 'ambientSound', value: string) {
    if (!biome) return;
    const v = value.trim();
    if (v !== biome[field]) await setField({ field, value: v } as BiomeFieldUpdate);
  }

  async function commitDimension(value: SpawnDimension) {
    dimensionDraft = value;
    if (biome && value !== biome.dimension) await setField({ field: 'dimension', value });
  }

  async function commitPrecip(value: boolean) {
    precipDraft = value;
    if (biome && value !== biome.hasPrecipitation) await setField({ field: 'hasPrecipitation', value });
  }

  async function commitSpawns(next: BiomeSpawnEntry[]) {
    spawnsDraft = next.map((s) => ({ ...s }));
    await setField({ field: 'spawns', value: spawnsDraft });
  }

  async function addSpawn() {
    if (!biome) return;
    const entry: BiomeSpawnEntry = {
      mob: newSpawnMob.trim(),
      group: newSpawnGroup,
      weight: Math.round(Number(newSpawnWeight) || 0),
      minCount: Math.round(Number(newSpawnMin) || 0),
      maxCount: Math.round(Number(newSpawnMax) || 0)
    };
    await commitSpawns([...spawnsDraft, entry]);
  }

  async function updateSpawn(index: number, patch: Partial<BiomeSpawnEntry>) {
    await commitSpawns(spawnsDraft.map((s, i) => (i === index ? { ...s, ...patch } : s)));
  }

  async function removeSpawn(index: number) {
    await commitSpawns(spawnsDraft.filter((_, i) => i !== index));
  }

  async function commitFeatures(next: BiomeFeature[]) {
    featuresDraft = next.map((f) => ({ ...f }));
    await setField({ field: 'features', value: featuresDraft });
  }

  async function addFeature() {
    if (!biome) return;
    await commitFeatures([...featuresDraft, { step: newFeatureStep, id: newFeatureId.trim() }]);
  }

  async function removeFeature(index: number) {
    await commitFeatures(featuresDraft.filter((_, i) => i !== index));
  }

  async function createBiome() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:biome`;
    const outcome = await app.runCommand({
      cmd: 'CreateBiome',
      id,
      nameFa: newFa.trim() || 'بایوم تازه',
      nameEn: newEn.trim() || 'New Biome',
      dimension: newDimension
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن بایوم نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'biomes');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeBiome() {
    if (!biome) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: biome.uuid });
    if (outcome) {
      app.notify('info', 'بایوم حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = biomes.find((b) => b.uuid !== biome.uuid);
      app.select(next?.uuid ?? null);
    }
  }
</script>

{#if !biome}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="biome" size={38} /></div>
      <h3>هنوز بایومی نساختی</h3>
      <p>یه بایوم تازه با آب‌وهوا، رنگ آسمان و آب، اسپاون موجودها و موسیقی بساز.</p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-biome">
        <Icon name="plus" size={14} /> بایوم تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="biome-create-card">
          <div class="field">
            <label for="biome-new-fa">اسم فارسی بایوم</label>
            <input id="biome-new-fa" class="input" bind:value={newFa} data-testid="new-biome-fa" placeholder="بیشهٔ اخگر" />
          </div>
          <div class="field">
            <label for="biome-new-en">اسم انگلیسی بایوم</label>
            <input id="biome-new-en" class="input ltr" bind:value={newEn} data-testid="new-biome-en" placeholder="Ember Grove" />
          </div>
          <div class="field">
            <label for="biome-new-id">شناسهٔ بایوم</label>
            <input id="biome-new-id" class="input ltr mono" bind:value={newId} data-testid="new-biome-id" placeholder="firecraft:ember_grove" />
          </div>
          <div class="field">
            <label for="biome-new-dimension">بُعد جای‌گذاری</label>
            <select id="biome-new-dimension" class="select" bind:value={newDimension} data-testid="new-biome-dimension">
              {#each DIMENSIONS as d (d.id)}<option value={d.id}>{d.label}</option>{/each}
            </select>
          </div>
          {#if createError}
            <div class="field-error" data-testid="biome-create-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createBiome} disabled={app.busy} data-testid="create-biome-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="biome-panel" data-testid="biome-section">
    <header class="biome-head">
      <div class="row">
        <span class="b-ico"><Icon name="biome" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ بایوم {biome.nameFa || biome.nameEn}</h3>
          <div class="ltr mono faint tiny">{biome.id}</div>
        </div>
        <button class="icon-btn danger" onclick={removeBiome} aria-label="حذف بایوم" title="حذف بایوم" data-testid="biome-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="biome-pills">
        <span class="pill accent">{dimensionInfo.label}</span>
        <span class="pill">دما {fa(temperatureDraft)}</span>
        <span class="pill">بارش {fa(downfallDraft)}</span>
        <span class="pill">{fa(spawnsDraft.length)} اسپاون · {fa(featuresDraft.length)} فیچر</span>
      </div>
    </header>

    <section class="card" data-testid="biome-preview-section">
      <div class="section-title">پیش‌نمایش زندهٔ رنگ‌ها</div>
      <span class="hint">این پنج رنگ مستقیم توی بازی استفاده می‌شن؛ آسمان و مه پشت صحنه‌ان و آب، چمن و برگ روی زمین.</span>
      <div
        class="biome-swatches"
        data-testid="biome-swatches"
        style={`background: linear-gradient(180deg, ${safeColor(skyDraft, '#78a7ff')} 0%, ${safeColor(fogDraft, '#c0d8ff')} 62%, ${safeColor(waterDraft, '#3f76e4')} 100%);`}
      >
        <div class="swatch-scene" aria-hidden="true">
          <span class="swatch-sun" style={`background:${safeColor(skyDraft, '#78a7ff')}`}></span>
          <span class="swatch-hill" style={`background:${safeColor(grassDraft, '#79c05a')}`}></span>
          <span class="swatch-tree" style={`background:${safeColor(foliageDraft, '#59ae30')}`}></span>
          <span class="swatch-water" style={`background:${safeColor(waterDraft, '#3f76e4')}`}></span>
        </div>
        <div class="swatch-labels">
          <span class="swatch-chip" data-testid="biome-swatch-sky">
            <i style={`background:${safeColor(skyDraft, '#78a7ff')}`}></i> آسمان <b class="ltr mono">{skyDraft}</b>
          </span>
          <span class="swatch-chip" data-testid="biome-swatch-fog">
            <i style={`background:${safeColor(fogDraft, '#c0d8ff')}`}></i> مه <b class="ltr mono">{fogDraft}</b>
          </span>
          <span class="swatch-chip" data-testid="biome-swatch-water">
            <i style={`background:${safeColor(waterDraft, '#3f76e4')}`}></i> آب <b class="ltr mono">{waterDraft}</b>
          </span>
          <span class="swatch-chip" data-testid="biome-swatch-grass">
            <i style={`background:${safeColor(grassDraft, '#79c05a')}`}></i> چمن <b class="ltr mono">{grassDraft}</b>
          </span>
          <span class="swatch-chip" data-testid="biome-swatch-foliage">
            <i style={`background:${safeColor(foliageDraft, '#59ae30')}`}></i> برگ <b class="ltr mono">{foliageDraft}</b>
          </span>
        </div>
      </div>
    </section>

    <section class="card" data-testid="biome-climate-section">
      <div class="section-title">آب‌وهوا و بُعد</div>
      <div class="two-col">
        <div class="field">
          <label for="biome-name-fa">اسم فارسی بایوم</label>
          <input id="biome-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="biome-name-fa" />
          {#each issuesFor('nameFa') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="biome-name-en">اسم انگلیسی بایوم</label>
          <input id="biome-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="biome-name-en" />
        </div>
      </div>
      <div class="three-col">
        <div class="field">
          <label for="biome-dimension">بُعد جای‌گذاری</label>
          <select
            id="biome-dimension"
            class="select"
            value={dimensionDraft}
            onchange={(e) => commitDimension((e.currentTarget as HTMLSelectElement).value as SpawnDimension)}
            data-testid="biome-dimension"
          >
            {#each DIMENSIONS as d (d.id)}<option value={d.id}>{d.label}</option>{/each}
          </select>
        </div>
        <div class="field">
          <label for="biome-temperature">دما (۲- تا ۲)</label>
          <input
            id="biome-temperature"
            class="input"
            type="number"
            step="0.05"
            bind:value={temperatureDraft}
            onchange={(e) => commitNumber('temperature', (e.currentTarget as HTMLInputElement).value)}
            data-testid="biome-temperature"
          />
          {#each issuesFor('temperature') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="biome-downfall">میزان بارش (۰ تا ۱)</label>
          <input
            id="biome-downfall"
            class="input"
            type="number"
            step="0.05"
            bind:value={downfallDraft}
            onchange={(e) => commitNumber('downfall', (e.currentTarget as HTMLInputElement).value)}
            data-testid="biome-downfall"
          />
          {#each issuesFor('downfall') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="row wrap">
        <label class="check-line">
          <input
            type="checkbox"
            checked={precipDraft}
            onchange={(e) => commitPrecip((e.currentTarget as HTMLInputElement).checked)}
            data-testid="biome-precipitation"
          />
          توی این بایوم بارون/برف میاد
        </label>
      </div>
      <div class="limit-note" data-testid="biome-limit-note">
        <Icon name="info" size={13} />
        <span>{dimensionInfo.hint}</span>
        {#if dimensionDraft === 'overworld'}
          <span>برای دیدن طبیعی توی دنیای معمولی باید بعداً با دیتاپک multi-noise یا بُعد سفارشی (مرحلهٔ ۳۷) وصلش کنی؛ ابزار چیزی رو الکی قول نمی‌ده.</span>
        {/if}
      </div>
      {#each issuesFor('dimension') as e (e.code + e.messageFa)}
        <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="biome-dimension-note">
          <Icon name="warning" size={12} /> {e.messageFa}
        </div>
      {/each}
      {#if dimensionDraft === 'end'}
        <div class="field">
          <label for="biome-placement-weight">وزن جای‌گذاری توی پایان</label>
          <input
            id="biome-placement-weight"
            class="input"
            type="number"
            step="0.1"
            bind:value={placementWeightDraft}
            onchange={(e) => commitNumber('placementWeight', (e.currentTarget as HTMLInputElement).value)}
            data-testid="biome-placement-weight"
          />
          <span class="hint">۰٫۰۱ تا ۱۰۰؛ عدد بیشتر یعنی احتمال بیشتر دیده‌شدن این بایوم توی جزیره‌های مرتفع پایان.</span>
          {#each issuesFor('placementWeight') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card" data-testid="biome-colors-section">
      <div class="section-title">رنگ‌های بایوم</div>
      <div class="color-grid">
        {#each COLORS as c (c.field)}
          <div class="color-field">
            <label for={`biome-color-${c.draft}`}>{c.label}</label>
            <div class="color-row">
              <input
                type="color"
                class="color-pick"
                value={safeColor(c.draft === 'sky' ? skyDraft : c.draft === 'fog' ? fogDraft : c.draft === 'water' ? waterDraft : c.draft === 'grass' ? grassDraft : foliageDraft, '#78a7ff')}
                onchange={(e) => commitColor(c.field, c.draft, (e.currentTarget as HTMLInputElement).value)}
                aria-label={`انتخاب ${c.label}`}
                data-testid={`biome-pick-${c.draft}`}
              />
              <input
                id={`biome-color-${c.draft}`}
                class="input ltr mono"
                value={c.draft === 'sky' ? skyDraft : c.draft === 'fog' ? fogDraft : c.draft === 'water' ? waterDraft : c.draft === 'grass' ? grassDraft : foliageDraft}
                oninput={(e) => {
                  const v = (e.currentTarget as HTMLInputElement).value;
                  if (c.draft === 'sky') skyDraft = v;
                  else if (c.draft === 'fog') fogDraft = v;
                  else if (c.draft === 'water') waterDraft = v;
                  else if (c.draft === 'grass') grassDraft = v;
                  else foliageDraft = v;
                }}
                onchange={(e) => commitColor(c.field, c.draft, (e.currentTarget as HTMLInputElement).value)}
                data-testid={`biome-color-${c.draft}`}
              />
            </div>
            <span class="hint">{c.hint}</span>
            {#each issuesFor(c.field) as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="biome-spawns-section">
      <div class="section-title">اسپاون موجودها توی این بایوم</div>
      <span class="hint">هر ردیف می‌گه چه موجودی با چه وزنی و چه تعداد گروهی توی این بایوم پیداش می‌شه؛ وزن مثل شانس نسبی بین موجودهای هم‌گروهه.</span>
      {#if spawnsDraft.length === 0}
        <div class="empty-members"><Icon name="info" size={13} /> هنوز موجودی برای اسپاون این بایوم انتخاب نکردی.</div>
      {:else}
        <div class="spawn-list">
          {#each spawnsDraft as s, i (i)}
            <div class="spawn-row" data-testid={`biome-spawn-${i}`}>
              <input
                class="input ltr mono spawn-mob"
                value={s.mob}
                onchange={(e) => updateSpawn(i, { mob: (e.currentTarget as HTMLInputElement).value.trim() })}
                data-testid={`biome-spawn-mob-${i}`}
                aria-label="شناسهٔ موجود"
              />
              <select
                class="select"
                value={s.group}
                onchange={(e) => updateSpawn(i, { group: (e.currentTarget as HTMLSelectElement).value as SpawnGroup })}
                data-testid={`biome-spawn-group-${i}`}
                aria-label="گروه اسپاون"
              >
                {#each GROUPS as g (g.id)}<option value={g.id}>{g.label}</option>{/each}
              </select>
              <input
                class="input num"
                type="number"
                value={s.weight}
                onchange={(e) => updateSpawn(i, { weight: Math.round(Number((e.currentTarget as HTMLInputElement).value)) })}
                data-testid={`biome-spawn-weight-${i}`}
                aria-label="وزن"
              />
              <div class="pair">
                <input
                  class="input num"
                  type="number"
                  value={s.minCount}
                  onchange={(e) => updateSpawn(i, { minCount: Math.round(Number((e.currentTarget as HTMLInputElement).value)) })}
                  data-testid={`biome-spawn-min-${i}`}
                  aria-label="حداقل تعداد"
                />
                <input
                  class="input num"
                  type="number"
                  value={s.maxCount}
                  onchange={(e) => updateSpawn(i, { maxCount: Math.round(Number((e.currentTarget as HTMLInputElement).value)) })}
                  data-testid={`biome-spawn-max-${i}`}
                  aria-label="حداکثر تعداد"
                />
              </div>
              <button class="icon-btn danger small" onclick={() => removeSpawn(i)} aria-label="حذف اسپاون" data-testid={`biome-spawn-remove-${i}`}>
                <Icon name="close" size={12} />
              </button>
            </div>
            {#each issuesForPrefix(`spawns[${i}]`) as e (e.code + e.field + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          {/each}
        </div>
      {/if}
      <div class="add-row">
        <input class="input ltr mono add-mob" bind:value={newSpawnMob} placeholder="minecraft:bat" data-testid="biome-spawn-add-mob" aria-label="موجود تازه" />
        <select class="select" bind:value={newSpawnGroup} data-testid="biome-spawn-add-group" aria-label="گروه تازه">
          {#each GROUPS as g (g.id)}<option value={g.id}>{g.label}</option>{/each}
        </select>
        <input class="input num" type="number" bind:value={newSpawnWeight} data-testid="biome-spawn-add-weight" aria-label="وزن تازه" />
        <input class="input num" type="number" bind:value={newSpawnMin} data-testid="biome-spawn-add-min" aria-label="حداقل تعداد تازه" />
        <input class="input num" type="number" bind:value={newSpawnMax} data-testid="biome-spawn-add-max" aria-label="حداکثر تعداد تازه" />
        <button class="btn small primary" onclick={addSpawn} disabled={app.busy} data-testid="biome-spawn-add">
          <Icon name="plus" size={12} /> اضافه
        </button>
      </div>
    </section>

    <section class="card" data-testid="biome-features-section">
      <div class="section-title">فیچرها و تزئین‌ها</div>
      <span class="hint">هر فیچر یه چیز آمادهٔ بازیه (درخت، گل، سنگ، چشمه) که توی مرحلهٔ مشخصی از ساخت بایوم کاشته می‌شه. توی مرحلهٔ بعد ابزار ساخت فیچرهای خودت هم اضافه می‌شه.</span>
      {#if featuresDraft.length === 0}
        <div class="empty-members"><Icon name="info" size={13} /> هنوز فیچری اضافه نکردی؛ بایوم خالیه ولی سالم ثبت می‌شه.</div>
      {:else}
        <div class="spawn-list">
          {#each featuresDraft as f, i (i)}
            <div class="spawn-row feature-row" data-testid={`biome-feature-${i}`}>
              <span class="pill">{FEATURE_STEPS.find((s) => s.id === f.step)?.label ?? f.step}</span>
              <span class="ltr mono grow tiny">{f.id}</span>
              <button class="icon-btn danger small" onclick={() => removeFeature(i)} aria-label="حذف فیچر" data-testid={`biome-feature-remove-${i}`}>
                <Icon name="close" size={12} />
              </button>
            </div>
            {#each issuesForPrefix(`features[${i}]`) as e (e.code + e.field + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          {/each}
        </div>
      {/if}
      <div class="add-row">
        <select class="select" bind:value={newFeatureStep} data-testid="biome-feature-add-step" aria-label="مرحلهٔ فیچر تازه">
          {#each FEATURE_STEPS as s (s.id)}<option value={s.id}>{s.label}</option>{/each}
        </select>
        <input class="input ltr mono grow" bind:value={newFeatureId} placeholder="minecraft:patch_grass_plain" data-testid="biome-feature-add-id" aria-label="شناسهٔ فیچر تازه" />
        <button class="btn small primary" onclick={addFeature} disabled={app.busy} data-testid="biome-feature-add">
          <Icon name="plus" size={12} /> اضافه
        </button>
      </div>
      {#each issuesForPrefix('spawns[') as e (e.code + e.field + e.messageFa)}
        <div class="field-error" data-testid="biome-spawn-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
      {#each issuesForPrefix('features[') as e (e.code + e.field + e.messageFa)}
        <div class="field-error" data-testid="biome-feature-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
    </section>

    <button class="more-toggle" onclick={() => (advancedOpen = !advancedOpen)} data-testid="biome-advanced">
      <Icon name="chevron" size={13} /> {advancedOpen ? 'بستن تنظیمات بیشتر' : 'تنظیمات بیشتر: موسیقی و صدا'}
    </button>
    {#if advancedOpen}
      <section class="card advanced-box" data-testid="biome-music-section">
        <div class="section-title">موسیقی و صدای محیطی</div>
        <span class="hint">صدای موسیقی و صدای پس‌زمینهٔ بایوم؛ شناسه‌ها از صداهای خود بازیه. فاصله‌ها به تیک‌هستن (۲۰ تیک = یک ثانیه).</span>
        <div class="field">
          <label for="biome-music-sound">صدای موسیقی</label>
          <input
            id="biome-music-sound"
            class="input ltr mono"
            bind:value={musicSoundDraft}
            onchange={(e) => commitSound('musicSound', (e.currentTarget as HTMLInputElement).value)}
            placeholder="minecraft:music.overworld.grove"
            data-testid="biome-music-sound"
          />
          {#each issuesFor('musicSound') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="two-col">
          <div class="field">
            <label for="biome-music-min">کمترین فاصلهٔ موسیقی (تیک)</label>
            <input
              id="biome-music-min"
              class="input"
              type="number"
              bind:value={musicMinDraft}
              onchange={(e) => commitInt('musicMinDelay', (e.currentTarget as HTMLInputElement).value)}
              data-testid="biome-music-min"
            />
            {#each issuesFor('musicMinDelay') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
          <div class="field">
            <label for="biome-music-max">بیشترین فاصلهٔ موسیقی (تیک)</label>
            <input
              id="biome-music-max"
              class="input"
              type="number"
              bind:value={musicMaxDraft}
              onchange={(e) => commitInt('musicMaxDelay', (e.currentTarget as HTMLInputElement).value)}
              data-testid="biome-music-max"
            />
            {#each issuesFor('musicMaxDelay') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        </div>
        <div class="field">
          <label for="biome-ambient-sound">صدای محیطی (حلقه)</label>
          <input
            id="biome-ambient-sound"
            class="input ltr mono"
            bind:value={ambientDraft}
            onchange={(e) => commitSound('ambientSound', (e.currentTarget as HTMLInputElement).value)}
            placeholder="minecraft:ambient.cave"
            data-testid="biome-ambient-sound"
          />
          {#each issuesFor('ambientSound') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </section>
    {/if}

    <section class="card" data-testid="biome-json-section">
      <div class="section-title">JSON دادهٔ بایوم (۲۶٫۴٫۱)</div>
      <span class="hint">همین فایل مستقیم توی jar می‌ره؛ ساختارش با فرمت دادهٔ نسخهٔ ۲۶٫۴٫۱ هماهنگه.</span>
      <pre class="json-preview ltr mono" data-testid="biome-json-preview">{biomeJson}</pre>
    </section>
  </div>
{/if}

<style>
  .biome-panel {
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
  .biome-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(126, 201, 132, 0.28);
    background: linear-gradient(180deg, rgba(126, 201, 132, 0.1), rgba(126, 201, 132, 0.02));
  }
  .b-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    color: #8ed996;
    background: rgba(126, 201, 132, 0.14);
    border: 1px solid rgba(126, 201, 132, 0.34);
    flex: 0 0 auto;
  }
  .biome-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .biome-pills {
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
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px;
  }
  .biome-swatches {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    overflow: hidden;
  }
  .swatch-scene {
    position: relative;
    height: 92px;
    border-radius: 9px;
    overflow: hidden;
    background: rgba(4, 9, 14, 0.18);
  }
  .swatch-sun {
    position: absolute;
    top: 12px;
    left: 18px;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    box-shadow: 0 0 22px 6px rgba(255, 244, 200, 0.45);
    outline: 2px solid rgba(255, 255, 255, 0.7);
  }
  .swatch-hill {
    position: absolute;
    bottom: -26px;
    right: -16px;
    width: 78%;
    height: 76px;
    border-radius: 50% 50% 0 0;
    opacity: 0.92;
  }
  .swatch-tree {
    position: absolute;
    bottom: 14px;
    left: 22%;
    width: 22px;
    height: 38px;
    border-radius: 12px 12px 8px 8px;
    opacity: 0.95;
  }
  .swatch-water {
    position: absolute;
    bottom: 8px;
    left: 10px;
    width: 42%;
    height: 14px;
    border-radius: 999px;
    opacity: 0.92;
  }
  .swatch-labels {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .swatch-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 6px;
    border-radius: 999px;
    background: rgba(4, 8, 13, 0.58);
    border: 1px solid rgba(255, 255, 255, 0.12);
    font-size: 10px;
  }
  .swatch-chip i {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    border: 1px solid rgba(255, 255, 255, 0.4);
    display: inline-block;
  }
  .swatch-chip b {
    font-size: 9px;
    font-weight: 500;
    opacity: 0.85;
  }
  .color-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .color-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .color-field label {
    font-size: 11px;
    color: var(--muted);
  }
  .color-row {
    display: flex;
    gap: 5px;
    align-items: center;
  }
  .color-pick {
    width: 30px;
    height: 30px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: transparent;
    padding: 2px;
    flex: 0 0 auto;
    cursor: pointer;
  }
  .limit-note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 180, 84, 0.28);
    background: rgba(255, 180, 84, 0.06);
    color: #ffe0b5;
    font-size: 10.5px;
    line-height: 1.7;
  }
  .limit-note span {
    display: inline;
  }
  .field-warning {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    color: #ffd38a;
    font-size: 11px;
    line-height: 1.6;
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
  .spawn-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .spawn-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 46px 82px auto;
    gap: 4px;
    align-items: center;
    padding: 5px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.38);
  }
  .spawn-row .spawn-mob {
    grid-column: 1 / -1;
  }
  .spawn-row.feature-row {
    grid-template-columns: auto minmax(0, 1fr) auto;
  }
  .spawn-row.feature-row .pill {
    grid-column: auto;
  }
  .spawn-row .input,
  .spawn-row .select {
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
  .add-row .input,
  .add-row .select {
    padding: 4px 6px;
    font-size: 10.5px;
    width: auto;
    flex: 1 1 68px;
    min-width: 60px;
  }
  .add-row .input.num {
    flex: 0 0 50px;
  }
  .add-row .add-mob {
    flex: 1 1 100%;
  }
  .more-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px dashed var(--border-strong);
    background: rgba(255, 255, 255, 0.02);
    color: var(--text);
    font-size: 11.5px;
  }
  .more-toggle:hover {
    border-color: rgba(126, 201, 132, 0.45);
    background: rgba(126, 201, 132, 0.08);
  }
  .advanced-box {
    border: 1px solid rgba(126, 201, 132, 0.22);
    background: rgba(126, 201, 132, 0.04);
  }
  .check-line {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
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
