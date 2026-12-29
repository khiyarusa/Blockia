<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { t } from '../lib/i18n.svelte';
  import { api } from '../lib/bridge';
  import type { ItemFieldUpdate, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';
  import FoodPanel from './FoodPanel.svelte';
  import ToolPanel from './ToolPanel.svelte';


  let creating = $state(false);
  let newNameFa = $state('');
  let newNameEn = $state('');
  let newId = $state('');
  let idInput: HTMLInputElement | undefined = $state();
  let newTextureRef = $state<string>('');
  let idTouched = $state(false);
  let autoId = $state('');
  let suggestReason = $state('');
  let suggestTimer: ReturnType<typeof setTimeout> | null = null;
  let suggestSeq = 0;
  let createError = $state<{ field: string; message: string } | null>(null);

  let nameFa = $state('');
  let nameEn = $state('');
  let idDraft = $state('');
  let stackDraft = $state(64);
  let loreDraft = $state('');
  let colorDraft = $state('');
  let creativeTabDraft = $state('');
  let advancedOpen = $state(false);

  const items = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<typeof n, { kind: 'item' }> => n.kind === 'item')
  );
  const textures = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<typeof n, { kind: 'texture' }> => n.kind === 'texture')
  );
  const selectedNode = $derived(app.selectedNode());
  const item = $derived(selectedNode && selectedNode.kind === 'item' ? (selectedNode as Extract<typeof selectedNode, { kind: 'item' }>) : null);
  const tex = $derived(item?.textureRef ? app.node(item.textureRef) : null);

  function syncFromItem(it: Extract<typeof selectedNode, { kind: 'item' }> | null) {
    if (!it) return;
    untrack(() => {
      nameFa = it.nameFa;
      nameEn = it.nameEn;
      idDraft = it.id;
      stackDraft = it.maxStack;
      loreDraft = it.lore.join('\n');
      colorDraft = it.tooltipColor ?? '';
      creativeTabDraft = it.creativeTab;
    });
  }

  $effect(() => {
    const uuid = item?.uuid;
    void uuid;
    if (document.activeElement?.getAttribute('data-field')) return;
    syncFromItem(item);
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
        const res = await api.suggestId(name, 'item');
        if (!idTouched && creating && seq === suggestSeq && res.suggestion && (newId === '' || newId === autoId)) {
          newId = res.suggestion;
          autoId = res.suggestion;
          suggestReason = res.reasonFa;
        }
      } catch {
        // suggestion is optional; the user can type an id manually
      }
    }, 220);
    return () => {
      if (suggestTimer) clearTimeout(suggestTimer);
    };
  });

  function fieldErrors(field: string): string[] {
    const out: string[] = [];
    const local = app.errorField;
    if (local && local.field === field && item) {
      out.push(local.message);
    }
    if (item && app.snapshot) {
      const issues = app.snapshot.validation.errors.filter(
        (e: ValidationIssue) => e.nodeUuid === item.uuid && e.field === field
      );
      for (const issue of issues) {
        if (!out.includes(issue.messageFa)) out.push(issue.messageFa);
      }
    }
    return out;
  }

  function fieldWarnings(field: string): string[] {
    if (!item || !app.snapshot) return [];
    return app.snapshot.validation.warnings
      .filter((e) => e.nodeUuid === item.uuid && e.field === field)
      .map((e) => e.messageFa);
  }

  function createFieldErrors(field: string): string[] {
    const out: string[] = [];
    if (createError && createError.field === field) {
      out.push(createError.message);
    } else if (app.errorField && app.errorField.field === field) {
      out.push(app.errorField.message);
    }
    return out;
  }

  function clearCreateError() {
    createError = null;
    app.clearErrorField();
  }

  async function setField(update: ItemFieldUpdate) {
    if (!item) return;
    await app.runCommand({ cmd: 'SetItemField', uuid: item.uuid, update });
  }

  async function commitNameFa() {
    if (!item) return;
    const v = nameFa.trim();
    if (v !== item.nameFa) await setField({ field: 'nameFa', value: v });
  }

  async function commitNameEn() {
    if (!item) return;
    const v = nameEn.trim();
    if (v !== item.nameEn) await setField({ field: 'nameEn', value: v });
  }

  async function commitId() {
    if (!item) return;
    const v = idDraft.trim();
    if (v !== item.id) {
      await app.runCommand({ cmd: 'RenameRegistryId', uuid: item.uuid, newId: v });
    }
  }

  async function commitStack() {
    if (!item) return;
    const v = Number(stackDraft);
    if (v !== item.maxStack) await setField({ field: 'maxStack', value: v });
  }

  async function commitLore() {
    if (!item) return;
    const lines = loreDraft
      .split('\n')
      .map((l) => l.trim())
      .filter(Boolean);
    if (lines.join('\n') !== item.lore.join('\n')) await setField({ field: 'lore', value: lines });
  }

  async function commitColor() {
    if (!item) return;
    const v = colorDraft.trim();
    const value = v ? v : null;
    if (value !== item.tooltipColor) await setField({ field: 'tooltipColor', value });
  }

  async function commitCreativeTab() {
    if (!item) return;
    const v = creativeTabDraft.trim();
    if (v !== item.creativeTab) await setField({ field: 'creativeTab', value: v });
  }

  async function chooseTexture(uuid: string) {
    if (!item) return;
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
      const res = await api.suggestId(name, 'item');
      if (creating && seq === suggestSeq && res.suggestion && (newId === '' || newId === autoId)) {
        newId = res.suggestion;
        autoId = res.suggestion;
        idTouched = true;
        suggestReason = res.reasonFa;
        createError = null;
        app.clearErrorField('id');
      }
    } catch {
      // ignore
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
    newTextureRef = textures[0]?.uuid ?? '';
    idTouched = false;
    autoId = '';
    suggestReason = '';
  }

  async function createItem() {
    const fa = newNameFa.trim();
    const en = newNameEn.trim();
    const id = newId.trim();
    createError = null;
    app.clearErrorField('id');
    if (!id) {
      app.notify('error', 'اول یه اسم بنویس تا شناسه‌اش رو درست کنیم.');
      return;
    }
    const exists = Object.values(app.snapshot?.project.nodes ?? {}).some(
      (n) => n.kind === 'item' && n.id === id
    );
    if (exists) {
      createError = {
        field: 'id',
        message: 'این شناسه قبلاً برای یه آیتم دیگه استفاده شده. یه اسم دیگه انتخاب کن.'
      };
      return;
    }
    const made = await app.runCommand({
      cmd: 'CreateItem',
      id,
      nameFa: fa,
      nameEn: en,
      maxStack: 64
    });
    if (!made || made.createdNodes.length === 0) return;
    const uuid = made.createdNodes[0];
    if (newTextureRef) {
      await app.runCommand({
        cmd: 'SetItemField',
        uuid,
        update: { field: 'textureRef', value: newTextureRef }
      });
    }
    createError = null;
    creating = false;
    app.select(uuid, 'item');
    app.notify('ok', 'آیتم ساخته شد؛ حالا می‌تونی بافت و بقیه چیزهاش رو عوض کنی.');
  }

  function faNum(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  function openPainter() {
    app.open('painter');
  }

  function openItem(uuid: string) {
    app.select(uuid, 'item');
  }
</script>

<div class="panel-body">
  <div class="switch-row">
    {#if items.length > 0}
      <select
        class="select grow"
        value={item?.uuid ?? ''}
        onchange={(e) => openItem((e.currentTarget as HTMLSelectElement).value)}
        aria-label="انتخاب آیتم"
        data-testid="item-select"
      >
        {#each items as it (it.uuid)}
          <option value={it.uuid}>{it.nameFa || it.nameEn || it.id}</option>
        {/each}
      </select>
    {/if}
    <button class="btn small primary" onclick={startCreating} data-testid="new-item">
      <Icon name="plus" size={14} />
      {t('آیتم جدید')}
    </button>
  </div>

  {#if creating}
    <div class="create-card" data-testid="item-create-card">
      <div class="row">
        <span class="pill accent"><Icon name="sparkle" size={11} /> یکی بسازیم</span>
        <span class="grow"></span>
        <button class="icon-btn" onclick={() => (creating = false)} aria-label="بستن">
          <Icon name="close" size={14} />
        </button>
      </div>
      <div class="field" class:has-error={createFieldErrors('nameFa').length > 0}>
        <label for="new-item-fa">{t('اسم فارسی')} <span class="faint">(in-game name)</span></label>
        <input
          id="new-item-fa"
          class="input"
          placeholder="مثلاً: شمشیر آتشین"
          bind:value={newNameFa}
          oninput={clearCreateError}
          data-testid="new-item-fa"
        />
        {#each createFieldErrors('nameFa') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
      <div class="field">
        <label for="new-item-en">{t('اسم انگلیسی')}</label>
        <input
          id="new-item-en"
          class="input ltr"
          placeholder="Fire Sword"
          bind:value={newNameEn}
          oninput={clearCreateError}
          data-testid="new-item-en"
        />
      </div>
      <div class="field ltr" class:has-error={createFieldErrors('id').length > 0}>
        <label class="ltr" for="new-item-id">{t('شناسه (id)')}</label>
        <div class="row ltr">
          <input
            id="new-item-id"
            class="input mono"
            placeholder="firecraft:fire_sword"
            bind:value={newId}
            bind:this={idInput}
            oninput={onNewIdInput}
            data-testid="new-item-id"
          />
          <button class="btn small ltr" type="button" onclick={suggestForNew} title="پیشنهاد از روی اسم">
            <Icon name="refresh" size={13} />
          </button>
        </div>
        {#if suggestReason}
          <span class="hint">{suggestReason}</span>
        {/if}
        {#each createFieldErrors('id') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
      <div class="field">
        <label for="new-item-tex">{t('بافت')}</label>
        <div class="row">
          {#if newTextureRef}
            {@const t = app.node(newTextureRef)}
            {#if t && t.kind === 'texture'}
              <PixelSwatch pixels={t.pixels} size={t.size} display={30} label="" />
            {/if}
          {/if}
          <select
            id="new-item-tex"
            class="select grow"
            bind:value={newTextureRef}
            data-testid="new-item-texture"
          >
            <option value="">{t('بدون بافت (بعداً اضافه کن)')}</option>
            {#each textures as t (t.uuid)}
              <option value={t.uuid}>{t.id}</option>
            {/each}
          </select>
        </div>
        {#if textures.length === 0}
          <span class="hint">بافتی نداری؛ بعد از ساختن آیتم از قلم‌مو یه بافت درست کن.</span>
        {/if}
      </div>
      <button
        class="btn primary"
        onclick={createItem}
        disabled={app.busy}
        data-testid="create-item-submit"
      >
        <Icon name="check" size={15} />
        {t('بسازش')}
      </button>
    </div>
  {:else if item}
    <div class="item-head">
      <div class="item-thumb">
        {#if tex && tex.kind === 'texture'}
          <PixelSwatch pixels={tex.pixels} size={tex.size} display={46} label="بافت آیتم" />
        {:else}
          <Icon name="item" size={24} />
        {/if}
      </div>
      <div class="grow">
        <div class="item-title ellipsis">{item.nameFa || item.nameEn || 'آیتم بی‌اسم'}</div>
        <div class="ltr mono item-id ellipsis">{item.id}</div>
        <div class="row wrap chips">
          <span class="pill">{faNum(item.maxStack)} توی هر دسته</span>
          {#if item.glint}
            <span class="pill accent">درخشش</span>
          {/if}
          {#if item.fireResistant}
            <span class="pill">مقاوم به آتش</span>
          {/if}
        </div>
      </div>
    </div>

    <section class="group">
      <h3><Icon name="item" size={13} /> {t('اسم و شناسه')}</h3>
      <div class="field" class:has-error={fieldErrors('nameFa').length > 0}>
        <label for="item-name-fa">{t('اسم فارسی')}</label>
        <input
          id="item-name-fa"
          class="input"
          bind:value={nameFa}
          oninput={() => app.clearErrorField('nameFa')}
          onblur={commitNameFa}
          onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
          data-testid="item-name-fa" data-field="nameFa"
        />
        {#each fieldErrors('nameFa') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
      <div class="field" class:has-error={fieldErrors('nameEn').length > 0}>
        <label for="item-name-en">{t('اسم انگلیسی')}</label>
        <input
          id="item-name-en"
          class="input ltr"
          bind:value={nameEn}
          oninput={() => app.clearErrorField('nameEn')}
          onblur={commitNameEn}
          onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
          data-testid="item-name-en" data-field="nameEn"
        />
        {#each fieldErrors('nameEn') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
      <div class="field ltr" class:has-error={fieldErrors('id').length > 0}>
        <label class="ltr" for="item-id">{t('شناسه (id)')}</label>
        <input
          id="item-id"
          class="input mono"
          bind:value={idDraft}
          oninput={() => app.clearErrorField('id')}
          onblur={commitId}
          onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
          data-testid="item-id" data-field="id"
        />
        <span class="hint ltr">
          شناسه توی دستورها و کد استفاده می‌شه؛ حروف کوچیک انگلیسی، عدد و _.
        </span>
        {#each fieldErrors('id') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>
    </section>

    <div class="divider"></div>

    <section class="group">
      <h3><Icon name="texture" size={13} /> {t('ظاهر و بافت')}</h3>
      <div class="field">
        <label for="item-texture">{t('بافت')}</label>
        <div class="row">
          {#if tex && tex.kind === 'texture'}
            <PixelSwatch pixels={tex.pixels} size={tex.size} display={36} label="" />
          {/if}
          <select
            id="item-texture"
            class="select grow"
            value={item.textureRef ?? ''}
            onchange={(e) => chooseTexture((e.currentTarget as HTMLSelectElement).value)}
            data-testid="item-texture" data-field="textureRef"
          >
            <option value="">بدون بافت</option>
            {#each textures as t (t.uuid)}
              <option value={t.uuid}>{t.id}</option>
            {/each}
          </select>
          <button class="icon-btn" onclick={openPainter} title="بکشش و رنگش کن" aria-label="رفتن به قلم‌مو">
            <Icon name="texture" size={16} />
          </button>
        </div>
        {#each fieldErrors('textureRef') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
        {/each}
      </div>

      <div class="two-col">
        <div class="field" class:has-error={fieldErrors('maxStack').length > 0}>
          <label for="item-stack">تعداد در هر دسته</label>
          <input
            id="item-stack"
            class="input ltr"
            type="number"
            min="1"
            max="99"
            bind:value={stackDraft}
            oninput={() => app.clearErrorField('maxStack')}
            onchange={commitStack}
            data-testid="item-stack" data-field="maxStack"
          />
          {#each fieldErrors('maxStack') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
          {/each}
        </div>
        <div class="field">
          <label for="item-rarity">کمیابی</label>
          <select
            id="item-rarity"
            class="select"
            value={item.rarity}
            onchange={(e) => setField({ field: 'rarity', value: (e.currentTarget as HTMLSelectElement).value as never })}
            data-testid="item-rarity" data-field="rarity"
          >
            <option value="common">معمولی (سفید)</option>
            <option value="uncommon">کمیاب (زرد)</option>
            <option value="rare">نادر (آبی)</option>
            <option value="epic">افسانه‌ای (بنفش)</option>
          </select>
        </div>
      </div>

      <div class="setting-row">
        <div class="grow">
          <div class="title">درخشش بنفش</div>
          <div class="desc">مثل آیتم‌های جادویی یه برق ملایم روش می‌افته.</div>
        </div>
        <button
          class="switch"
          role="switch"
          aria-checked={item.glint}
          aria-label="درخشش"
          onclick={() => setField({ field: 'glint', value: !item.glint })}
          data-testid="item-glint" data-field="glint"
        ></button>
      </div>

      <div class="row wrap">
        <button
          class="btn small"
          class:active={app.itemViewMode === 'inventory'}
          onclick={() => (app.itemViewMode = 'inventory')}
        >
          <Icon name="cube" size={13} /> توی کیف
        </button>
        <button
          class="btn small"
          class:active={app.itemViewMode === 'handheld'}
          onclick={() => (app.itemViewMode = 'handheld')}
        >
          <Icon name="item" size={13} /> توی دست
        </button>
      </div>
    </section>

    <FoodPanel itemUuid={item.uuid} />
    <ToolPanel itemUuid={item.uuid} />

    <button
      class="expander"
      onclick={() => (advancedOpen = !advancedOpen)}
      aria-expanded={advancedOpen}
      data-testid="item-advanced"
    >
      <Icon name="chevron" size={14} />
      تنظیمات بیشتر
      <span class="faint">توضیح، رنگ اسم، تب</span>
    </button>

    {#if advancedOpen}
      <div class="advanced">
        <div class="field" class:has-error={fieldErrors('tooltipColor').length > 0}>
          <label for="item-color">رنگ اسم <span class="faint">(اختیاری)</span></label>
          <div class="row">
            <input
              id="item-color"
              class="input ltr mono grow"
              placeholder="#ffb454"
              bind:value={colorDraft} data-field="tooltipColor"
              oninput={() => app.clearErrorField('tooltipColor')}
              onblur={commitColor}
            />
            <input
              type="color"
              class="color-pick"
              value={item.tooltipColor ?? '#ffb454'}
              onchange={(e) => {
                colorDraft = (e.currentTarget as HTMLInputElement).value;
                commitColor();
              }}
              aria-label="انتخاب رنگ اسم"
            />
            {#if item.tooltipColor}
              <button
                class="icon-btn"
                onclick={() => {
                  colorDraft = '';
                  commitColor();
                }}
                aria-label="پاک کردن رنگ"
                title="بی‌رنگ"
              >
                <Icon name="close" size={13} />
              </button>
            {/if}
          </div>
          {#each fieldErrors('tooltipColor') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
          {/each}
        </div>
        <div class="field">
          <label for="item-lore">توضیح آیتم <span class="faint">(هر خط جدا)</span></label>
          <textarea
            id="item-lore"
            class="textarea"
            rows="3"
            bind:value={loreDraft} data-field="lore"
            onblur={commitLore}
          ></textarea>
        </div>
        <div class="setting-row">
          <div class="grow">
            <div class="title">مقاوم به آتش</div>
            <div class="desc">توی آتش و گدازه از بین نمی‌ره.</div>
          </div>
          <button
            class="switch"
            role="switch"
            aria-checked={item.fireResistant}
            aria-label="مقاوم به آتش"
            onclick={() => setField({ field: 'fireResistant', value: !item.fireResistant })}
          ></button>
        </div>
        <div class="field" class:has-error={fieldErrors('creativeTab').length > 0}>
          <label for="item-tab">تب بخش خلاقیت</label>
          <input
            id="item-tab"
            class="input ltr mono"
            bind:value={creativeTabDraft} data-field="creativeTab"
            oninput={() => app.clearErrorField('creativeTab')}
            onblur={commitCreativeTab}
          />
          {#each fieldErrors('creativeTab') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
          {/each}
        </div>
        <p class="hint">
          بافت این آیتم توی پیش‌نمایش سه‌بعدی با «خوشگلش کن» و قلم‌مو هم‌زمان عوض می‌شه.
        </p>
      </div>
    {/if}
  {:else}
    <div class="empty">
      <div class="art"><Icon name="item" size={26} /></div>
      <h3>هنوز آیتمی نداری</h3>
      <p>با دکمهٔ «آیتم جدید» یه آیتم بساز؛ اسمش رو فارسی بنویس، شناسه رو خودم درست می‌کنم.</p>
      <button class="btn primary" onclick={startCreating}>
        <Icon name="plus" size={15} />
        اولین آیتم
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
  .setting-row {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .title {
    font-size: 12px;
  }
  .desc {
    font-size: 10.5px;
    color: var(--muted);
    line-height: 1.55;
  }
  .btn.small.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.45);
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
  .color-pick {
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 7px;
    background: transparent;
    flex: 0 0 auto;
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
</style>
