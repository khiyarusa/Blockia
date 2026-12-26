<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type {
    BlockFieldUpdate,
    BlockShape,
    BlockTool,
    ToolTier,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  let creating = $state(false);
  let newNameFa = $state('');
  let newNameEn = $state('');
  let newId = $state('');
  let idInput: HTMLInputElement | undefined = $state();
  let newTextureRef = $state('');
  let newHardness = $state(3);
  let idTouched = $state(false);
  let suggestReason = $state('');
  let suggestTimer: ReturnType<typeof setTimeout> | null = null;
  let suggestSeq = 0;
  let createError = $state<{ field: string; message: string } | null>(null);

  let nameFa = $state('');
  let nameEn = $state('');
  let idDraft = $state('');
  let hardnessDraft = $state(3);
  let lightDraft = $state(0);
  let resistanceDraft = $state(3);
  let soundDraft = $state('stone');
  let mapColorDraft = $state('stone');
  let shapeDraft = $state<BlockShape>('cube');
  let creativeTabDraft = $state('');
  let customTagsDraft = $state('');
  let advancedOpen = $state(false);

  const blocks = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<typeof n, { kind: 'block' }> => n.kind === 'block')
  );
  const textures = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<typeof n, { kind: 'texture' }> => n.kind === 'texture')
  );
  const selectedNode = $derived(app.selectedNode());
  const block = $derived(
    selectedNode && selectedNode.kind === 'block'
      ? (selectedNode as Extract<typeof selectedNode, { kind: 'block' }>)
      : null
  );
  const tex = $derived(block?.textureRef ? app.node(block.textureRef) : null);
  const derivedTags = $derived(block && app.snapshot ? (app.snapshot.blockTags[block.uuid] ?? []) : []);
  const familySiblings = $derived.by(() => {
    if (!block) return [] as Extract<typeof block, object>[] | any[];
    return blocks.filter((b) =>
      FAMILY_SPECS.some((spec) => b.id === `${block.id}_${spec.suffix}`)
    );
  });
  const familyComplete = $derived(familySiblings.length >= 9);
  const lootTables = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<typeof n, { kind: 'loot_table' }> => n.kind === 'loot_table')
  );

  const tools: { id: BlockTool; label: string }[] = [
    { id: 'none', label: 'با دست هم کنده می‌شه' },
    { id: 'pickaxe', label: 'کلنگ' },
    { id: 'axe', label: 'تبر' },
    { id: 'shovel', label: 'بیل' },
    { id: 'hoe', label: 'بیلچه' }
  ];
  const tiers: { id: ToolTier; label: string }[] = [
    { id: 'wood', label: 'چوب' },
    { id: 'stone', label: 'سنگ' },
    { id: 'iron', label: 'آهن' },
    { id: 'diamond', label: 'الماس' },
    { id: 'netherite', label: 'نتریت' }
  ];
  const sounds = ['stone', 'wood', 'grass', 'gravel', 'sand', 'metal', 'glass', 'wool', 'deepslate'];
  const mapColors = ['stone', 'wood', 'grass', 'sand', 'orange', 'red', 'blue', 'purple', 'gray', 'black', 'white'];
  const FAMILY_SPECS = [
    { suffix: 'stairs', label: 'پله' },
    { suffix: 'slab', label: 'نیم‌بلوک' },
    { suffix: 'wall', label: 'دیوار' },
    { suffix: 'fence', label: 'نرده' },
    { suffix: 'fence_gate', label: 'دروازهٔ نرده' },
    { suffix: 'door', label: 'در' },
    { suffix: 'trapdoor', label: 'دریچه' },
    { suffix: 'button', label: 'دکمه' },
    { suffix: 'pressure_plate', label: 'صفحهٔ فشار' }
  ];

  function syncFromBlock(b: Extract<typeof selectedNode, { kind: 'block' }> | null) {
    if (!b) return;
    untrack(() => {
      nameFa = b.nameFa;
      nameEn = b.nameEn;
      idDraft = b.id;
      hardnessDraft = b.hardness;
      lightDraft = b.light;
      resistanceDraft = b.resistance;
      soundDraft = b.soundGroup;
      mapColorDraft = b.mapColor;
      shapeDraft = b.shape;
      creativeTabDraft = b.creativeTab;
      customTagsDraft = b.tags.filter((t) => !t.startsWith('mineable/') && !t.startsWith('needs_')).join(', ');
    });
  }

  $effect(() => {
    const uuid = block?.uuid;
    void uuid;
    if (document.activeElement?.getAttribute('data-field')) return;
    syncFromBlock(block);
  });

  $effect(() => {
    if (!creating) return;
    if (idTouched) return;
    const name = newNameFa || newNameEn;
    if (suggestTimer) clearTimeout(suggestTimer);
    if (!name.trim()) {
      newId = '';
      suggestReason = '';
      return;
    }
    const seq = ++suggestSeq;
    suggestTimer = setTimeout(async () => {
      try {
        const res = await api.suggestId(name, 'block');
        if (!idTouched && creating && seq === suggestSeq && res.suggestion) {
          newId = res.suggestion;
          suggestReason = res.reasonFa;
        }
      } catch {
        // optional suggestion
      }
    }, 220);
    return () => {
      if (suggestTimer) clearTimeout(suggestTimer);
    };
  });

  function fieldErrors(field: string): string[] {
    const out: string[] = [];
    if (app.errorField && app.errorField.field === field && block) out.push(app.errorField.message);
    if (block && app.snapshot) {
      for (const e of app.snapshot.validation.errors.filter(
        (i: ValidationIssue) => i.nodeUuid === block.uuid && i.field === field
      )) {
        if (!out.includes(e.messageFa)) out.push(e.messageFa);
      }
    }
    return out;
  }

  function fieldWarnings(field: string): string[] {
    if (!block || !app.snapshot) return [];
    return app.snapshot.validation.warnings
      .filter((e) => e.nodeUuid === block.uuid && e.field === field)
      .map((e) => e.messageFa);
  }

  function createErrors(field: string): string[] {
    if (createError && createError.field === field) return [createError.message];
    if (app.errorField && app.errorField.field === field) return [app.errorField.message];
    return [];
  }

  function clearCreateError() {
    createError = null;
    app.clearErrorField();
  }

  async function setField(update: BlockFieldUpdate) {
    if (!block) return;
    await app.runCommand({ cmd: 'SetBlockField', uuid: block.uuid, update });
  }

  async function commitNameFa() {
    if (!block) return;
    const v = nameFa.trim();
    if (v !== block.nameFa) await setField({ field: 'nameFa', value: v });
  }

  async function commitNameEn() {
    if (!block) return;
    const v = nameEn.trim();
    if (v !== block.nameEn) await setField({ field: 'nameEn', value: v });
  }

  async function commitId() {
    if (!block) return;
    const v = idDraft.trim();
    if (v !== block.id) await app.runCommand({ cmd: 'RenameRegistryId', uuid: block.uuid, newId: v });
  }

  async function commitHardness() {
    if (!block) return;
    const v = Number(hardnessDraft);
    if (v !== block.hardness) await setField({ field: 'hardness', value: v });
  }

  async function commitLight(e?: Event) {
    if (!block) return;
    const raw = e
      ? Number((e.currentTarget as HTMLInputElement).value)
      : Number(lightDraft);
    const v = Math.max(0, Math.min(15, Math.round(raw)));
    lightDraft = v;
    if (v !== block.light) await setField({ field: 'light', value: v });
  }

  async function commitResistance() {
    if (!block) return;
    const v = Number(resistanceDraft);
    if (v !== block.resistance) await setField({ field: 'resistance', value: v });
  }

  async function commitCustomTags() {
    if (!block) return;
    const custom = customTagsDraft
      .split(',')
      .map((t) => t.trim())
      .filter(Boolean);
    const derived = block.tags.filter((t) => t.startsWith('mineable/') || t.startsWith('needs_'));
    const next = [...new Set([...derived, ...custom])];
    if (next.join(',') !== block.tags.join(',')) {
      await setField({ field: 'tags', value: next });
    }
  }

  async function chooseTexture(uuid: string) {
    if (!block) return;
    await setField({ field: 'textureRef', value: uuid ? uuid : null });
  }

  async function suggestForNew() {
    const name = newNameFa || newNameEn;
    if (!creating || !name.trim()) return;
    suggestSeq += 1;
    const seq = suggestSeq;
    if (suggestTimer) {
      clearTimeout(suggestTimer);
      suggestTimer = null;
    }
    try {
      const res = await api.suggestId(name, 'block');
      if (creating && seq === suggestSeq && res.suggestion) {
        newId = res.suggestion;
        idTouched = true;
        suggestReason = res.reasonFa;
        createError = null;
        app.clearErrorField('id');
      }
    } catch {
      // optional
    }
  }

  function onNewIdInput(e: Event) {
    newId = (e.currentTarget as HTMLInputElement).value;
    idTouched = true;
    suggestSeq += 1;
    if (suggestTimer) {
      clearTimeout(suggestTimer);
      suggestTimer = null;
    }
    createError = null;
    app.clearErrorField('id');
  }

  function startCreating() {
    creating = true;
    suggestSeq += 1;
    if (suggestTimer) {
      clearTimeout(suggestTimer);
      suggestTimer = null;
    }
    createError = null;
    app.clearErrorField();
    newNameFa = '';
    newNameEn = '';
    newId = '';
    newHardness = 3;
    newTextureRef = textures[0]?.uuid ?? '';
    idTouched = false;
    suggestReason = '';
  }

  async function createBlock() {
    const fa = newNameFa.trim();
    const en = newNameEn.trim();
    const id = (idInput?.value ?? newId).trim();
    createError = null;
    app.clearErrorField('id');
    if (!id) {
      app.notify('error', 'اول یه اسم بنویس تا شناسه‌اش رو درست کنیم.');
      return;
    }
    const exists = Object.values(app.snapshot?.project.nodes ?? {}).some(
      (n) => n.kind === 'block' && n.id === id
    );
    if (exists) {
      createError = {
        field: 'id',
        message: 'این شناسه قبلاً برای یه بلوک دیگه استفاده شده. یه اسم دیگه انتخاب کن.'
      };
      return;
    }
    const made = await app.runCommand({
      cmd: 'CreateBlock',
      id,
      nameFa: fa,
      nameEn: en,
      hardness: Number(newHardness) || 3,
      textureRef: newTextureRef || null
    });
    if (!made || made.createdNodes.length === 0) return;
    createError = null;
    creating = false;
    app.select(made.createdNodes[0], 'block');
    app.notify('ok', 'بلوک ساخته شد؛ سختی و ابزارش رو از همین‌جا تنظیم کن.');
  }

  function openBlock(uuid: string) {
    app.select(uuid, 'block');
  }

  function faNum(n: number): string {
    return n.toLocaleString('fa-IR', { maximumFractionDigits: 1 });
  }

  async function generateFamily() {
    if (!block) return;
    const outcome = await app.runCommand({
      cmd: 'GenerateBlockFamily',
      baseUuid: block.uuid,
      variants: null
    });
    if (outcome) {
      app.notify('ok', `خانوادهٔ نه‌تکهٔ «${block.nameFa || block.nameEn}» ساخته شد.`);
    }
  }

  function shapeLabel(value: BlockShape): string {
    const map: Record<string, string> = {
      cube: 'مکعب کامل',
      slab: 'نیم‌بلوک',
      stair: 'پله',
      fence: 'نرده',
      wall: 'دیوار',
      fence_gate: 'دروازهٔ نرده',
      door: 'در',
      trapdoor: 'دریچه',
      button: 'دکمه',
      pressure_plate: 'صفحهٔ فشار',
      pane: 'شیشه',
      custom: 'دلخواه'
    };
    return map[value] ?? value;
  }
</script>

<div class="panel-body">
  <div class="switch-row">
    {#if blocks.length > 0}
      <select
        class="select grow"
        value={block?.uuid ?? ''}
        onchange={(e) => openBlock((e.currentTarget as HTMLSelectElement).value)}
        aria-label="انتخاب بلوک"
        data-testid="block-select"
      >
        {#each blocks as b (b.uuid)}
          <option value={b.uuid}>{b.nameFa || b.nameEn || b.id}</option>
        {/each}
      </select>
    {/if}
    <button class="btn small primary" onclick={startCreating} data-testid="new-block">
      <Icon name="plus" size={14} />
      بلوک جدید
    </button>
  </div>

  {#if creating}
    <div class="create-card" data-testid="block-create-card">
      <div class="row">
        <span class="pill accent"><Icon name="sparkle" size={11} /> یه بلوک تازه</span>
        <span class="grow"></span>
        <button class="icon-btn" onclick={() => (creating = false)} aria-label="بستن">
          <Icon name="close" size={14} />
        </button>
      </div>
      <div class="field" class:has-error={createErrors('nameFa').length > 0}>
        <label for="new-block-fa">اسم فارسی</label>
        <input
          id="new-block-fa"
          class="input"
          placeholder="مثلاً: بلوک یخی"
          bind:value={newNameFa}
          oninput={clearCreateError}
          data-testid="new-block-fa"
        />
        {#each createErrors('nameFa') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
      <div class="field">
        <label for="new-block-en">اسم انگلیسی</label>
        <input
          id="new-block-en"
          class="input ltr"
          placeholder="Ice Block"
          bind:value={newNameEn}
          oninput={clearCreateError}
          data-testid="new-block-en"
        />
      </div>
      <div class="field ltr" class:has-error={createErrors('id').length > 0}>
        <label class="ltr" for="new-block-id">شناسه (id)</label>
        <div class="row ltr">
          <input
            id="new-block-id"
            class="input mono"
            bind:value={newId}
            bind:this={idInput}
            oninput={onNewIdInput}
            data-testid="new-block-id"
          />
          <button
            class="btn small ltr"
            type="button"
            onclick={suggestForNew}
            title="پیشنهاد"
          >
            <Icon name="refresh" size={13} />
          </button>
        </div>
        {#if suggestReason}
          <span class="hint">{suggestReason}</span>
        {/if}
        {#each createErrors('id') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
      <div class="row">
        <div class="field grow">
          <label for="new-block-hardness">سختی</label>
          <input
            id="new-block-hardness"
            class="input ltr"
            type="number"
            min="0"
            max="100"
            step="0.5"
            bind:value={newHardness}
          />
        </div>
        <div class="field grow">
          <label for="new-block-tex">بافت</label>
          <select id="new-block-tex" class="select" bind:value={newTextureRef}>
            <option value="">بدون بافت</option>
            {#each textures as t (t.uuid)}
              <option value={t.uuid}>{t.id}</option>
            {/each}
          </select>
        </div>
      </div>
      <button
        class="btn primary"
        onclick={createBlock}
        disabled={app.busy}
        data-testid="create-block-submit"
      >
        <Icon name="check" size={15} />
        بسازش
      </button>
    </div>
  {:else if block}
    <div class="item-head">
      <div class="item-thumb">
        {#if tex && tex.kind === 'texture'}
          <PixelSwatch pixels={tex.pixels} size={tex.size} display={46} label="بافت بلوک" />
        {:else}
          <Icon name="block" size={24} />
        {/if}
      </div>
      <div class="grow">
        <div class="item-title ellipsis">{block.nameFa || block.nameEn || 'بلوک بی‌اسم'}</div>
        <div class="ltr mono item-id ellipsis">{block.id}</div>
        <div class="row wrap chips">
          <span class="pill">نور {faNum(block.light)}</span>
          <span class="pill">سختی {faNum(block.hardness)}</span>
          {#if block.tool !== 'none'}
            <span class="pill accent">{tools.find((t) => t.id === block.tool)?.label}</span>
          {/if}
        </div>
      </div>
    </div>

    <section class="group">
      <h3><Icon name="block" size={13} /> اسم و شناسه</h3>
      <div class="field" class:has-error={fieldErrors('nameFa').length > 0}>
        <label for="block-name-fa">اسم فارسی</label>
        <input
          id="block-name-fa"
          class="input"
          bind:value={nameFa}
          oninput={() => app.clearErrorField('nameFa')}
          onblur={commitNameFa}
          onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
          data-testid="block-name-fa" data-field="nameFa"
        />
        {#each fieldErrors('nameFa') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
      <div class="field">
        <label for="block-name-en">اسم انگلیسی</label>
        <input
          id="block-name-en"
          class="input ltr"
          bind:value={nameEn} data-field="nameEn"
          oninput={() => app.clearErrorField('nameEn')}
          onblur={commitNameEn}
          onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
        />
      </div>
      <div class="field ltr" class:has-error={fieldErrors('id').length > 0}>
        <label class="ltr" for="block-id">شناسه (id)</label>
        <input
          id="block-id"
          class="input mono"
          bind:value={idDraft}
          oninput={() => app.clearErrorField('id')}
          onblur={commitId}
          onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
          data-testid="block-id" data-field="id"
        />
        {#each fieldErrors('id') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
    </section>

    <div class="divider"></div>

    <section class="group">
      <h3><Icon name="light" size={13} /> ظاهر، سختی و نور</h3>
      <div class="field" class:has-error={fieldErrors('textureRef').length > 0}>
        <label for="block-texture">بافت</label>
        <div class="row">
          {#if tex && tex.kind === 'texture'}
            <PixelSwatch pixels={tex.pixels} size={tex.size} display={34} label="" />
          {/if}
          <select
            id="block-texture"
            class="select grow"
            value={block.textureRef ?? ''}
            onchange={(e) => chooseTexture((e.currentTarget as HTMLSelectElement).value)}
            data-testid="block-texture" data-field="textureRef"
          >
            <option value="">بدون بافت</option>
            {#each textures as t (t.uuid)}
              <option value={t.uuid}>{t.id}</option>
            {/each}
          </select>
          <button
            class="icon-btn"
            onclick={() => app.open('painter')}
            title="رنگش کن"
            aria-label="رفتن به قلم‌مو"
          >
            <Icon name="texture" size={16} />
          </button>
        </div>
        {#each fieldErrors('textureRef') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>

      <div class="field" class:has-error={fieldErrors('hardness').length > 0}>
        <label for="block-hardness">
          سختی بلوک
          <span class="faint">{faNum(hardnessDraft)}</span>
        </label>
        <input
          id="block-hardness"
          class="input ltr"
          type="number"
          min="0"
          max="100"
          step="0.5"
          bind:value={hardnessDraft}
          oninput={() => app.clearErrorField('hardness')}
          onchange={commitHardness}
          data-testid="block-hardness" data-field="hardness"
        />
        <input
          class="range"
          type="range"
          min="0"
          max="15"
          step="0.5"
          value={block.hardness > 15 ? 15 : block.hardness}
          onchange={(e) => {
            hardnessDraft = Number((e.currentTarget as HTMLInputElement).value);
            commitHardness();
          }}
          aria-label="اسلایدر سختی"
        />
        <span class="hint">هرچی سخت‌تر، توی بازی دیرتر کنده می‌شه؛ روی زبری و براقی مدل هم اثر داره.</span>
        {#each fieldErrors('hardness') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
        {#each fieldWarnings('hardness') as warn}
          <div class="field-warn"><Icon name="warning" size={12} /> {warn}</div>
        {/each}
      </div>

      <div class="field">
        <label for="block-light">
          نور بلوک
          <span class="faint">{faNum(lightDraft)} از ۱۵</span>
        </label>
        <div class="row">
          <input
            class="range grow"
            type="range"
            min="0"
            max="15"
            step="1"
            bind:value={lightDraft}
            oninput={(e) => commitLight(e)}
            aria-label="نور بلوک"
            data-testid="block-light" data-field="light"
          />
          <span class="pill accent" class:dim={lightDraft === 0}>
            <Icon name="light" size={12} />
            {faNum(lightDraft)}
          </span>
        </div>
        <span class="hint">اگه بیشتر از صفر باشه، توی بازی مثل فانوس روشنایی می‌ده و اینجا هم می‌درخشه.</span>
      </div>
    </section>

    <div class="divider"></div>

    <section class="group">
      <h3><Icon name="pencil" size={13} /> کنده می‌شه با</h3>
      <div class="two-col">
        <div class="field">
          <label for="block-tool">ابزار</label>
          <select
            id="block-tool"
            class="select"
            value={block.tool}
            onchange={(e) => setField({ field: 'tool', value: (e.currentTarget as HTMLSelectElement).value as BlockTool })}
            data-testid="block-tool" data-field="tool"
          >
            {#each tools as t (t.id)}
              <option value={t.id}>{t.label}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label for="block-tier">جنس ابزار</label>
          <select
            id="block-tier"
            class="select"
            value={block.toolTier}
            disabled={block.tool === 'none'}
            onchange={(e) => setField({ field: 'toolTier', value: (e.currentTarget as HTMLSelectElement).value as ToolTier })}
            data-testid="block-tier" data-field="toolTier"
          >
            {#each tiers as t (t.id)}
              <option value={t.id}>{t.label}</option>
            {/each}
          </select>
        </div>
      </div>
      <div class="tags-row">
        {#each derivedTags as tag}
          <span class="pill ltr mono tag-pill">{tag}</span>
        {/each}
        {#if derivedTags.length === 0}
          <span class="hint">با دست هم کنده می‌شه و تگ مخصوصی نداره.</span>
        {/if}
      </div>
      <span class="hint">تگ‌ها خودکار از روی ابزار و جنسش ساخته می‌شن تا توی بازی با همون ابزار درست کنده بشه.</span>
    </section>

    <section class="family-section" data-testid="family-section">
      <div class="row">
        <span class="f-icon"><Icon name="block" size={14} /></span>
        <div class="grow">
          <h3>خانوادهٔ کامل بلوک</h3>
          <p class="faint">
            با یه کلیک از همین بلوک ۹ تکه ساخته می‌شه: پله، نیم‌بلوک، دیوار، نرده، دروازه، در، دریچه، دکمه و صفحهٔ فشار.
          </p>
        </div>
      </div>
      <div class="family-chips">
        {#each FAMILY_SPECS as spec}
          {@const sibling = familySiblings.find((b) => b.id === `${block.id}_${spec.suffix}`)}
          {#if sibling}
            <button
              class="family-chip done"
              onclick={() => app.select(sibling.uuid)}
              data-testid={`family-variant-${spec.suffix}`}
              title={sibling.id}
            >
              <Icon name="check" size={11} /> {spec.label}
            </button>
          {:else}
            <span class="family-chip">{spec.label}</span>
          {/if}
        {/each}
      </div>
      <button
        class="btn primary family-btn"
        onclick={generateFamily}
        disabled={app.busy || familyComplete}
        data-testid="block-family-generate"
      >
        <Icon name="sparkle" size={14} />
        {familyComplete ? 'هر ۹ تکه ساخته شده' : 'خانوادهٔ ۹ تکه‌ای بساز'}
      </button>
      <span class="hint">
        همهٔ تکه‌ها سختی، ابزار، صدا و بافت این بلوک رو به ارث می‌برن؛ اسم و مدل و جدول لوت‌شون جدا ساخته می‌شه.
      </span>
    </section>

    <button
      class="expander"
      onclick={() => (advancedOpen = !advancedOpen)}
      aria-expanded={advancedOpen}
      data-testid="block-advanced"
    >
      <Icon name="chevron" size={14} />
      تنظیمات بیشتر
      <span class="faint">مقاومت، صدا، شکل</span>
    </button>

    {#if advancedOpen}
      <div class="advanced">
        <div class="two-col">
          <div class="field" class:has-error={fieldErrors('resistance').length > 0}>
            <label for="block-resistance">مقاومت انفجار</label>
            <input
              id="block-resistance"
              class="input ltr"
              type="number"
              min="0"
              max="100"
              step="0.5"
              bind:value={resistanceDraft} data-field="resistance"
              onchange={commitResistance}
            />
            {#each fieldErrors('resistance') as err}
              <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
            {/each}
          </div>
          <div class="field">
            <label for="block-shape">شکل</label>
            <select id="block-shape" class="select" value={shapeDraft} onchange={(e) => setField({ field: 'shape', value: (e.currentTarget as HTMLSelectElement).value as BlockShape })}>
              <option value="cube">مکعب کامل</option>
              <option value="slab">نیم‌بلوک</option>
              <option value="stair">پله</option>
              <option value="fence">نرده</option>
              <option value="wall">دیوار</option>
              <option value="fence_gate">دروازهٔ نرده</option>
              <option value="door">در</option>
              <option value="trapdoor">دریچه</option>
              <option value="button">دکمه</option>
              <option value="pressure_plate">صفحهٔ فشار</option>
              <option value="pane">شیشه</option>
              <option value="custom">دلخواه</option>
            </select>
          </div>
        </div>
        <div class="two-col">
          <div class="field">
            <label for="block-sound">صدای شکستن</label>
            <select id="block-sound" class="select" value={soundDraft} onchange={(e) => setField({ field: 'soundGroup', value: (e.currentTarget as HTMLSelectElement).value })}>
              {#each sounds as snd}
                <option value={snd}>{snd}</option>
              {/each}
            </select>
          </div>
          <div class="field">
            <label for="block-map">رنگ نقشه</label>
            <select id="block-map" class="select" value={mapColorDraft} onchange={(e) => setField({ field: 'mapColor', value: (e.currentTarget as HTMLSelectElement).value })}>
              {#each mapColors as mc}
                <option value={mc}>{mc}</option>
              {/each}
            </select>
          </div>
        </div>
        <div class="field">
          <label for="block-custom-tags">تگ‌های دلخواه <span class="faint">(با ویرگول جدا کن)</span></label>
          <input
            id="block-custom-tags"
            class="input ltr mono"
            placeholder="logs, my_group"
            bind:value={customTagsDraft} data-field="tags"
            onblur={commitCustomTags}
          />
        </div>
        <div class="field">
          <label for="block-loot">جدول لوت این بلوک</label>
          <select
            id="block-loot"
            class="select"
            value={block.lootRef ?? ''}
            onchange={(e) => setField({ field: 'lootRef', value: (e.currentTarget as HTMLSelectElement).value || null })}
            data-testid="block-loot-ref"
            data-field="lootRef"
          >
            <option value="">خودش یه دونه از خودش می‌ریزه</option>
            {#each lootTables as lt (lt.uuid)}
              <option value={lt.uuid}>{lt.nameFa || lt.nameEn || lt.id}</option>
            {/each}
          </select>
          <span class="hint">اگه جدول لوت انتخاب کنی، موقع شکستن این بلوک طبق همون جدول می‌ریزه.</span>
        </div>
        <div class="field">
          <label for="block-tab">تب بخش خلاقیت</label>
          <input
            id="block-tab"
            class="input ltr mono"
            bind:value={creativeTabDraft} data-field="creativeTab"
            onblur={() => {
              if (block && creativeTabDraft.trim() !== block.creativeTab) {
                setField({ field: 'creativeTab', value: creativeTabDraft.trim() });
              }
            }}
          />
        </div>
      </div>
    {/if}
  {:else}
    <div class="empty">
      <div class="art"><Icon name="block" size={26} /></div>
      <h3>هنوز بلوکی نداری</h3>
      <p>با «بلوک جدید» یه مکعب بساز؛ سختی، نور و ابزارش رو بعدش تنظیم می‌کنی.</p>
      <button class="btn primary" onclick={startCreating}>
        <Icon name="plus" size={15} />
        اولین بلوک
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
  .item-head {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 9px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .item-thumb {
    width: 50px;
    height: 50px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    background: radial-gradient(circle at 35% 28%, #253146, #111925);
    border: 1px solid var(--border);
    color: var(--accent);
    overflow: hidden;
    flex: 0 0 auto;
  }
  .item-title {
    font-size: 13px;
    font-weight: 700;
  }
  .item-id {
    font-size: 9.5px;
    color: var(--faint);
  }
  .chips {
    margin-top: 4px;
    gap: 4px;
  }
  .chips .pill {
    font-size: 9.5px;
    padding: 1px 6px;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  h3 {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-soft);
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .range {
    accent-color: var(--accent);
    width: 100%;
    height: 18px;
    cursor: pointer;
  }
  .pill.dim {
    opacity: 0.55;
  }
  .tags-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
  }
  .tag-pill {
    font-size: 9px;
    padding: 1px 6px;
    color: var(--accent-2);
    border-color: rgba(255, 180, 84, 0.25);
    background: var(--accent-soft);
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
  .hint {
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
    padding: 34px 16px;
    color: var(--muted);
  }
  .art {
    width: 56px;
    height: 56px;
    border-radius: 16px;
    display: grid;
    place-items: center;
    background: var(--accent-soft);
    color: var(--accent);
    border: 1px solid rgba(255, 180, 84, 0.28);
  }
  .empty h3 {
    margin: 4px 0 0;
    font-size: 14px;
    color: var(--text);
    display: block;
  }
  .empty p {
    margin: 0;
    font-size: 12px;
    max-width: 230px;
  }
  .field.ltr > label {
    text-align: right;
  }

  .family-section {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 12px;
    border: 1px solid rgba(255, 180, 84, 0.26);
    background: linear-gradient(180deg, rgba(255, 180, 84, 0.065), rgba(255, 180, 84, 0.015));
  }
  .family-section h3 {
    margin: 0;
    font-size: 12px;
  }
  .family-section p {
    margin: 2px 0 0;
    font-size: 10px;
    line-height: 1.55;
  }
  .f-ico {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    color: var(--accent);
    background: rgba(255, 180, 84, 0.13);
    border: 1px solid rgba(255, 180, 84, 0.3);
    flex: 0 0 auto;
  }
  .family-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .family-chip {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.15);
    color: var(--muted);
    border-radius: 99px;
    padding: 2px 7px;
    font-size: 10px;
  }
  .family-chip.done {
    color: var(--ok);
    border-color: rgba(102, 224, 176, 0.35);
    background: rgba(102, 224, 176, 0.08);
    cursor: pointer;
  }
  .family-btn {
    width: 100%;
    justify-content: center;
  }
</style>
