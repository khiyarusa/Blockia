<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    EffectAttribute,
    EffectCategory,
    EffectFieldUpdate,
    EffectModifierOperation,
    EffectNode,
    EffectTickAction,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const CATEGORIES: { id: EffectCategory; label: string }[] = [
    { id: 'beneficial', label: 'مفید (سبز/آبی)' },
    { id: 'harmful', label: 'مضر (قرمز)' },
    { id: 'neutral', label: 'خنثی (خاکستری)' }
  ];
  const ATTRIBUTES: { id: EffectAttribute; label: string }[] = [
    { id: 'max_health', label: 'جان بیشتر (max_health)' },
    { id: 'movement_speed', label: 'سرعت راه رفتن (movement_speed)' },
    { id: 'attack_damage', label: 'قدرت حمله (attack_damage)' },
    { id: 'attack_speed', label: 'سرعت حمله (attack_speed)' },
    { id: 'armor', label: 'زره (armor)' },
    { id: 'armor_toughness', label: 'سختی زره (armor_toughness)' },
    { id: 'mining_efficiency', label: 'سرعت کندن (mining_efficiency)' },
    { id: 'knockback_resistance', label: 'مقاومت به پرتاب (knockback_resistance)' },
    { id: 'jump_strength', label: 'قدرت پرش (jump_strength)' },
    { id: 'safe_fall_distance', label: 'ارتفاع سقوط امن (safe_fall_distance)' }
  ];
  const OPERATIONS: { id: EffectModifierOperation; label: string; hint: string }[] = [
    {
      id: 'add_value',
      label: 'اضافه/کم کردن عدد ثابت (add_value)',
      hint: 'مثلاً ۴ یعنی ۴ واحد مستقیم به مقدار اضافه می‌شه (چهار قلب بیشتر برای جان).'
    },
    {
      id: 'add_multiplied_base',
      label: 'درصدی از مقدار پایه (add_multiplied_base)',
      hint: 'عدد رو به‌صورت ضریب روی مقدار پایهٔ بازی اعمال می‌کنه؛ ۰٫۲ یعنی ۲۰٪ بیشتر از پایه.'
    },
    {
      id: 'add_multiplied_total',
      label: 'درصدی از مقدار نهایی (add_multiplied_total)',
      hint: 'عدد رو روی مقدار نهایی (بعد از بقیهٔ تغییرها) اعمال می‌کنه؛ ۰٫۲ یعنی ۲۰٪ بیشتر از کل.'
    }
  ];
  const TICK_ACTIONS: { id: EffectTickAction; label: string }[] = [
    { id: 'none', label: 'بدون کار دوره‌ای' },
    { id: 'heal', label: 'ترمیم جان (مثل بازسازی)' },
    { id: 'harm', label: 'آسیب دوره‌ای (مثل مسمومیت)' }
  ];
  const BASE_POTIONS = ['minecraft:awkward', 'minecraft:water', 'minecraft:mundane', 'minecraft:thick'];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newCategory = $state<EffectCategory>('beneficial');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let categoryDraft = $state<EffectCategory>('beneficial');
  let colorDraft = $state('#ff8a3c');
  let attributeDraft = $state<EffectAttribute>('max_health');
  let amountDraft = $state(4);
  let operationDraft = $state<EffectModifierOperation>('add_value');
  let tickActionDraft = $state<EffectTickAction>('none');
  let tickAmountDraft = $state(1);
  let tickIntervalDraft = $state(20);
  let durationDraft = $state(30);
  let iconRefDraft = $state<string | null>(null);
  let brewBaseDraft = $state('');
  let brewReagentDraft = $state('');

  const effects = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'effect' }> => n.kind === 'effect')
  );
  const fx = $derived.by<EffectNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'effect') return sel;
    return effects[0] ?? null;
  });
  const textures = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'texture' }> => n.kind === 'texture')
  );
  const iconTexture = $derived(
    iconRefDraft ? textures.find((t) => t.uuid === iconRefDraft) ?? null : null
  );
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!fx || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === fx.uuid);
  });

  function syncFrom(e: EffectNode | null) {
    if (!e) return;
    untrack(() => {
      nameFaDraft = e.nameFa;
      nameEnDraft = e.nameEn;
      categoryDraft = e.category;
      colorDraft = e.color;
      attributeDraft = e.attribute;
      amountDraft = Number(e.modifierAmount.toFixed(4));
      operationDraft = e.modifierOperation;
      tickActionDraft = e.tickAction;
      tickAmountDraft = Number(e.tickAmount.toFixed(4));
      tickIntervalDraft = e.tickIntervalTicks;
      durationDraft = e.durationSeconds;
      iconRefDraft = e.iconTextureRef;
      brewBaseDraft = e.brewBasePotion;
      brewReagentDraft = e.brewReagent;
    });
  }

  $effect(() => {
    const uuid = fx?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(fx);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function safeColor(value: string): string {
    return /^#[0-9a-fA-F]{6}$/.test(value.trim()) ? value.trim() : '#ff8a3c';
  }

  function hexToRgba(hex: string): [number, number, number, number] {
    const c = safeColor(hex).slice(1);
    return [parseInt(c.slice(0, 2), 16), parseInt(c.slice(2, 4), 16), parseInt(c.slice(4, 6), 16), 255];
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !fx) return null;
    return {
      code: 'command.effect',
      severity: 'error',
      nodeUuid: fx.uuid,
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

  async function setField(update: EffectFieldUpdate) {
    if (!fx) return;
    await app.runCommand({ cmd: 'SetEffectField', uuid: fx.uuid, update });
  }

  async function commitText(
    field: 'nameFa' | 'nameEn' | 'brewBasePotion' | 'brewReagent',
    draft: string
  ) {
    if (!fx) return;
    const v = draft.trim();
    if (v !== fx[field]) await setField({ field, value: v } as EffectFieldUpdate);
  }

  async function commitNumber(
    field:
      | 'modifierAmount'
      | 'tickAmount'
      | 'tickIntervalTicks'
      | 'durationSeconds',
    draft: number,
    raw: string
  ) {
    if (!fx) return;
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) return;
    const v = field === 'tickIntervalTicks' || field === 'durationSeconds' ? Math.round(parsed) : parsed;
    if (v === fx[field]) return;
    if (field === 'modifierAmount') amountDraft = v;
    else if (field === 'tickAmount') tickAmountDraft = v;
    else if (field === 'tickIntervalTicks') tickIntervalDraft = v;
    else durationDraft = v;
    void draft;
    await setField({ field, value: v } as EffectFieldUpdate);
  }

  async function commitColor(value: string) {
    colorDraft = value;
    if (fx && value.trim() !== fx.color) await setField({ field: 'color', value: value.trim() });
  }

  async function commitEnum(
    field: 'category' | 'attribute' | 'modifierOperation' | 'tickAction',
    value: string
  ) {
    if (!fx) return;
    if (field === 'category') {
      categoryDraft = value as EffectCategory;
      if (value !== fx.category) await setField({ field: 'category', value: value as EffectCategory });
    } else if (field === 'attribute') {
      attributeDraft = value as EffectAttribute;
      if (value !== fx.attribute) await setField({ field: 'attribute', value: value as EffectAttribute });
    } else if (field === 'modifierOperation') {
      operationDraft = value as EffectModifierOperation;
      if (value !== fx.modifierOperation) await setField({ field: 'modifierOperation', value: value as EffectModifierOperation });
    } else {
      tickActionDraft = value as EffectTickAction;
      if (value !== fx.tickAction) await setField({ field: 'tickAction', value: value as EffectTickAction });
    }
  }

  async function commitIcon(uuid: string | null) {
    iconRefDraft = uuid;
    if (fx && uuid !== fx.iconTextureRef) await setField({ field: 'iconTextureRef', value: uuid });
  }

  async function createIconTexture() {
    if (!fx) return;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const path = fx.id.split(':').slice(1).join(':') || 'effect';
    const base = `${modId}:effect_${path.replace(/[^a-z0-9_]/g, '_')}_icon`;
    let id = base;
    let n = 2;
    const existing = new Set(
      app.sortedNodes().filter((x) => x.kind === 'texture').map((x) => x.id)
    );
    while (existing.has(id)) {
      id = `${base}_${n}`;
      n += 1;
    }
    const outcome = await app.runCommand({
      cmd: 'CreateTexture',
      id,
      size: 16,
      fillRgba: hexToRgba(colorDraft),
      provenance: null
    });
    const texUuid = outcome?.createdNodes?.[0];
    if (texUuid) {
      await commitIcon(texUuid);
      app.notify('ok', 'بافت آیکون ساخته و به افکت وصل شد؛ با «قلم‌مو» می‌تونی رنگش کنی.');
    }
  }

  function openIconPainter() {
    if (iconTexture) app.select(iconTexture.uuid, 'painter');
  }

  const tickSentence = $derived.by(() => {
    if (tickActionDraft === 'none') return 'این افکت کار دوره‌ای نداره؛ فقط تغییر ویژگی رو اعمال می‌کنه.';
    const seconds = Math.max(0.05, tickIntervalDraft / 20);
    const every = seconds === 1 ? 'هر ثانیه' : `هر ${fa(seconds)} ثانیه`;
    return tickActionDraft === 'heal'
      ? `${every}، ${fa(tickAmountDraft)} جان ترمیم می‌شه.`
      : `${every}، ${fa(tickAmountDraft)} آسیب جادویی به موجود وارد می‌شه.`;
  });
  const operationHint = $derived(OPERATIONS.find((o) => o.id === operationDraft)?.hint ?? '');

  async function createEffect() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:effect`;
    const outcome = await app.runCommand({
      cmd: 'CreateEffect',
      id,
      nameFa: newFa.trim() || 'افکت تازه',
      nameEn: newEn.trim() || 'New Effect',
      category: newCategory
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن افکت نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'effects');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeEffect() {
    if (!fx) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: fx.uuid });
    if (outcome) {
      app.notify('info', 'افکت حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = effects.find((e) => e.uuid !== fx.uuid);
      app.select(next?.uuid ?? null);
    }
  }
</script>

{#if !fx}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="fx" size={38} /></div>
      <h3>هنوز افکتی نساختی</h3>
      <p>یه افکت با ویژگی، رنگ، آیکون و کار دوره‌ای بساز؛ اگه بخوای معجونش هم خودکار ساخته می‌شه.</p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-effect">
        <Icon name="plus" size={14} /> افکت تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="effect-create-card">
          <div class="field">
            <label for="effect-new-category">دستهٔ افکت</label>
            <select id="effect-new-category" class="select" bind:value={newCategory} data-testid="new-effect-category">
              {#each CATEGORIES as c (c.id)}<option value={c.id}>{c.label}</option>{/each}
            </select>
          </div>
          <div class="field">
            <label for="effect-new-fa">اسم فارسی</label>
            <input id="effect-new-fa" class="input" bind:value={newFa} data-testid="new-effect-fa" placeholder="گرمای اخگر" />
          </div>
          <div class="field">
            <label for="effect-new-en">اسم انگلیسی</label>
            <input id="effect-new-en" class="input ltr" bind:value={newEn} data-testid="new-effect-en" placeholder="Ember Warmth" />
          </div>
          <div class="field">
            <label for="effect-new-id">شناسه</label>
            <input id="effect-new-id" class="input ltr mono" bind:value={newId} data-testid="new-effect-id" placeholder="firecraft:ember_warmth" />
          </div>
          {#if createError}
            <div class="field-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createEffect} disabled={app.busy} data-testid="create-effect-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="effect-panel" data-testid="effect-section">
    <header class="effect-head">
      <div class="row">
        <span class="e-ico" style={`color:${safeColor(colorDraft)}`}><Icon name="fx" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ افکت {fx.nameFa || fx.nameEn}</h3>
          <div class="ltr mono faint tiny">{fx.id}</div>
        </div>
        <button class="icon-btn danger" onclick={removeEffect} aria-label="حذف افکت" data-testid="effect-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="effect-pills">
        <span class="pill accent">{CATEGORIES.find((c) => c.id === categoryDraft)?.label}</span>
        <span class="pill">اثر روی {ATTRIBUTES.find((a) => a.id === attributeDraft)?.label}</span>
        <span class="pill">{fa(durationDraft)} ثانیه معجون</span>
      </div>
    </header>

    <section class="card">
      <div class="section-title">مشخصات و دستهٔ افکت</div>
      <div class="two-col">
        <div class="field">
          <label for="effect-name-fa">اسم فارسی</label>
          <input id="effect-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="effect-name-fa" />
        </div>
        <div class="field">
          <label for="effect-name-en">اسم انگلیسی</label>
          <input id="effect-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="effect-name-en" />
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="effect-category">دستهٔ افکت</label>
          <select
            id="effect-category"
            class="select"
            value={categoryDraft}
            onchange={(e) => commitEnum('category', (e.currentTarget as HTMLSelectElement).value)}
            data-testid="effect-category"
          >
            {#each CATEGORIES as c (c.id)}<option value={c.id}>{c.label}</option>{/each}
          </select>
          <span class="hint">دسته مشخص می‌کنه بازی افکت رو مفید نشون بده یا مضر (رنگ نوشته و رفتار معجون).</span>
        </div>
        <div class="field">
          <label for="effect-color">رنگ افکت و ذرات</label>
          <div class="color-row">
            <input
              type="color"
              class="color-pick"
              value={safeColor(colorDraft)}
              onchange={(e) => commitColor((e.currentTarget as HTMLInputElement).value)}
              data-testid="effect-color-pick"
              aria-label="انتخاب رنگ افکت"
            />
            <input
              id="effect-color"
              class="input ltr mono"
              value={colorDraft}
              oninput={(e) => (colorDraft = (e.currentTarget as HTMLInputElement).value)}
              onchange={(e) => commitColor((e.currentTarget as HTMLInputElement).value)}
              data-testid="effect-color"
            />
            <span class="color-swatch" style={`background:${safeColor(colorDraft)}`}></span>
          </div>
          {#each issuesFor('color') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="effect-modifier-section">
      <div class="section-title">ویژگی و روش اعمال تغییر</div>
      <span class="hint">افکت یه ویژگی بازی (مثل جان یا سرعت) رو عوض می‌کنه. اول ویژگی رو انتخاب کن، بعد روش حساب کردن تغییر رو.</span>
      <div class="two-col">
        <div class="field">
          <label for="effect-attribute">ویژگی متأثر</label>
          <select
            id="effect-attribute"
            class="select"
            value={attributeDraft}
            onchange={(e) => commitEnum('attribute', (e.currentTarget as HTMLSelectElement).value)}
            data-testid="effect-attribute"
          >
            {#each ATTRIBUTES as a (a.id)}<option value={a.id}>{a.label}</option>{/each}
          </select>
        </div>
        <div class="field">
          <label for="effect-operation">روش اعمال تغییر</label>
          <select
            id="effect-operation"
            class="select"
            value={operationDraft}
            onchange={(e) => commitEnum('modifierOperation', (e.currentTarget as HTMLSelectElement).value)}
            data-testid="effect-operation"
          >
            {#each OPERATIONS as o (o.id)}<option value={o.id}>{o.label}</option>{/each}
          </select>
        </div>
      </div>
      <div class="operation-note" data-testid="effect-operation-hint">
        <Icon name="info" size={13} />
        <span>{operationHint}</span>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="effect-amount">مقدار تغییر</label>
          <input
            id="effect-amount"
            class="input"
            type="number"
            step="0.05"
            bind:value={amountDraft}
            onchange={(e) => commitNumber('modifierAmount', amountDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="effect-amount"
          />
          <span class="hint">مثبت یعنی بیشتر/قوی‌تر، منفی یعنی کمتر/ضعیف‌تر.</span>
          {#each issuesFor('modifierAmount') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="effect-duration">مدت معجون (ثانیه)</label>
          <input
            id="effect-duration"
            class="input"
            type="number"
            bind:value={durationDraft}
            onchange={(e) => commitNumber('durationSeconds', durationDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="effect-duration"
          />
          <span class="hint">۱ تا ۳۶۰۰ ثانیه؛ موقع نوشیدن معجون این مدت افکت می‌مونه.</span>
          {#each issuesFor('durationSeconds') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="effect-tick-section">
      <div class="section-title">جملهٔ دوره‌ای افکت</div>
      <span class="hint">اگه افکت باید هر چند وقت یه بار کاری کنه (مثل ترمیم یا آسیب)، اینجا با یه جملهٔ ساده بگو. کارهای دوره‌ای هر تیک حافظه نمی‌گیرن و فقط زمان‌بندی‌شده اجرا می‌شن.</span>
      <div class="field">
        <label for="effect-tick-action">کار دوره‌ای</label>
        <select
          id="effect-tick-action"
          class="select"
          value={tickActionDraft}
          onchange={(e) => commitEnum('tickAction', (e.currentTarget as HTMLSelectElement).value)}
          data-testid="effect-tick-action"
        >
          {#each TICK_ACTIONS as t (t.id)}<option value={t.id}>{t.label}</option>{/each}
        </select>
      </div>
      {#if tickActionDraft !== 'none'}
        <div class="two-col">
          <div class="field">
            <label for="effect-tick-amount">مقدار هر بار</label>
            <input
              id="effect-tick-amount"
              class="input"
              type="number"
              step="0.25"
              bind:value={tickAmountDraft}
              onchange={(e) => commitNumber('tickAmount', tickAmountDraft, (e.currentTarget as HTMLInputElement).value)}
              data-testid="effect-tick-amount"
            />
            {#each issuesFor('tickAmount') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
          <div class="field">
            <label for="effect-tick-interval">فاصلهٔ تکرار (تیک؛ ۲۰ = یک ثانیه)</label>
            <input
              id="effect-tick-interval"
              class="input"
              type="number"
              bind:value={tickIntervalDraft}
              onchange={(e) => commitNumber('tickIntervalTicks', tickIntervalDraft, (e.currentTarget as HTMLInputElement).value)}
              data-testid="effect-tick-interval"
            />
            {#each issuesFor('tickIntervalTicks') as e (e.code + e.messageFa)}
              <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
            {/each}
          </div>
        </div>
      {/if}
      <div class="tick-sentence" data-testid="effect-tick-sentence">
        <Icon name="sparkle" size={13} /> {tickSentence}
      </div>
    </section>

    <section class="card" data-testid="effect-icon-section">
      <div class="section-title">آیکون افکت</div>
      <span class="hint">آیکون کوچک ۱۶×۱۶ کنار اسم افکت توی بازی نشون داده می‌شه. می‌تونی از بافت‌های پروژه انتخاب کنی، تازه بسازی و با قلم‌مو رنگش کنی؛ اگه خالی بذاری، ابزار خودش یه آیکون گرد از رنگ افکت می‌سازه.</span>
      <div class="icon-row">
        <div class="icon-preview" data-testid="effect-icon-preview">
          {#if iconTexture}
            <PixelSwatch pixels={iconTexture.pixels} size={iconTexture.size} display={46} radius={10} label="آیکون افکت" />
          {:else}
            <span class="fallback-icon" data-testid="effect-icon-fallback" style={`background: radial-gradient(circle at 34% 30%, #fff8, transparent 42%), ${safeColor(colorDraft)};`}>
              <Icon name="fx" size={22} />
            </span>
          {/if}
        </div>
        <div class="grow icon-controls">
          <div class="field">
            <label for="effect-icon-select">بافت آیکون</label>
            <select
              id="effect-icon-select"
              class="select"
              value={iconRefDraft ?? ''}
              onchange={(e) => commitIcon((e.currentTarget as HTMLSelectElement).value || null)}
              data-testid="effect-icon-select"
            >
              <option value="">آیکون خودکار از رنگ افکت</option>
              {#each textures as t (t.uuid)}
                <option value={t.uuid}>{t.id}</option>
              {/each}
            </select>
          </div>
          <div class="row wrap">
            <button class="btn small primary" onclick={createIconTexture} disabled={app.busy} data-testid="effect-icon-create">
              <Icon name="plus" size={12} /> ساخت بافت آیکون
            </button>
            <button class="btn small" onclick={openIconPainter} disabled={!iconTexture} data-testid="effect-icon-painter">
              <Icon name="pencil" size={12} /> رنگ کردن با قلم‌مو
            </button>
          </div>
        </div>
      </div>
      {#each issuesFor('iconTextureRef') as e (e.code + e.messageFa)}
        <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
      {/each}
    </section>

    <section class="card" data-testid="effect-brewing-section">
      <div class="section-title">دستور معجون‌سازی (اختیاری)</div>
      <span class="hint">توی ۲۶٫۴٫۱ دستور معجون‌سازی داده‌محوره. اگه آیتم معجون‌ساز رو پر کنی، معجون این افکت هم ساخته می‌شه و دستور دم‌کردنش خودکار توی jar می‌ره؛ خالی بذاری فقط افکت ثبت می‌شه.</span>
      <div class="two-col">
        <div class="field">
          <label for="effect-brew-base">معجون پایه</label>
          <input
            id="effect-brew-base"
            class="input ltr mono"
            list="effect-brew-bases"
            bind:value={brewBaseDraft}
            onchange={(e) => commitText('brewBasePotion', (e.currentTarget as HTMLInputElement).value)}
            placeholder="minecraft:awkward"
            data-testid="effect-brew-base"
          />
          <datalist id="effect-brew-bases">
            {#each BASE_POTIONS as b (b)}<option value={b}></option>{/each}
          </datalist>
          {#each issuesFor('brewBasePotion') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="effect-brew-reagent">آیتم معجون‌ساز</label>
          <input
            id="effect-brew-reagent"
            class="input ltr mono"
            bind:value={brewReagentDraft}
            onchange={(e) => commitText('brewReagent', (e.currentTarget as HTMLInputElement).value)}
            placeholder="firecraft:ember_shard"
            data-testid="effect-brew-reagent"
          />
          {#each issuesFor('brewReagent') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="tick-sentence" data-testid="effect-brew-note">
        <Icon name="info" size={13} />
        {#if brewReagentDraft.trim()}
          با معجون {brewBaseDraft.trim() || 'minecraft:awkward'} و آیتم {brewReagentDraft.trim()}، معجون این افکت درست می‌شه.
        {:else}
          معجون‌سازی برای این افکت خاموشه؛ فقط افکت و اثرش ثبت می‌شه.
        {/if}
      </div>
    </section>
  </div>
{/if}

<style>
  .effect-panel {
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
  .effect-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 138, 60, 0.28);
    background: linear-gradient(180deg, rgba(255, 138, 60, 0.1), rgba(255, 138, 60, 0.02));
  }
  .e-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    background: rgba(255, 138, 60, 0.14);
    border: 1px solid rgba(255, 138, 60, 0.34);
    flex: 0 0 auto;
  }
  .effect-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .effect-pills {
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
  .two-col {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .color-row {
    display: flex;
    align-items: center;
    gap: 5px;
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
  .color-swatch {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    border: 1px solid rgba(255, 255, 255, 0.35);
    flex: 0 0 auto;
  }
  .operation-note,
  .tick-sentence {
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
  .tick-sentence {
    align-items: center;
  }
  .icon-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .icon-preview {
    flex: 0 0 auto;
    width: 54px;
    height: 54px;
    display: grid;
    place-items: center;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(3, 7, 12, 0.55);
  }
  .fallback-icon {
    width: 46px;
    height: 46px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    color: rgba(20, 10, 4, 0.72);
    border: 1px solid rgba(255, 255, 255, 0.25);
  }
  .icon-controls {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  @media (max-width: 1100px) {
    .two-col {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
