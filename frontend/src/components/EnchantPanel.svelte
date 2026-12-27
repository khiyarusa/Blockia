<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    EnchantEffectKind,
    EnchantFieldUpdate,
    EnchantSlot,
    EnchantmentNode,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const EFFECTS: { id: EnchantEffectKind; label: string; hint: string }[] = [
    { id: 'damage', label: 'آسیب بیشتر (damage)', hint: 'به حملهٔ نزدیک اضافه می‌شه؛ مثل تیزی شمشیر.' },
    { id: 'damage_protection', label: 'کم‌کردن آسیب (protection)', hint: 'آسیب دریافتی رو کم می‌کنه؛ مثل محافظت زره.' },
    { id: 'mining_efficiency', label: 'سرعت کندن بیشتر (efficiency)', hint: 'سرعت کندن بلوک با ابزار رو زیاد می‌کنه.' },
    { id: 'repair_with_xp', label: 'ترمیم با تجربه (mending-like)', hint: 'با گرفتن تجربه، دوام آیتم ترمیم می‌شه.' }
  ];
  const SLOTS: { id: EnchantSlot; label: string }[] = [
    { id: 'mainhand', label: 'دست اصلی' },
    { id: 'offhand', label: 'دست دوم' },
    { id: 'hand', label: 'هر دو دست' },
    { id: 'any', label: 'هر جا' },
    { id: 'armor', label: 'زره' },
    { id: 'head', label: 'کلاه' },
    { id: 'chest', label: 'سینه‌پوش' },
    { id: 'legs', label: 'شلوار' },
    { id: 'feet', label: 'چکمه' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newKind = $state<EnchantEffectKind>('damage');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let maxLevelDraft = $state(3);
  let weightDraft = $state(5);
  let anvilDraft = $state(2);
  let minBaseDraft = $state(5);
  let minPerDraft = $state(10);
  let maxBaseDraft = $state(25);
  let maxPerDraft = $state(10);
  let supportedDraft = $state('');
  let primaryDraft = $state('');
  let slotsDraft = $state<EnchantSlot[]>([]);
  let effectKindDraft = $state<EnchantEffectKind>('damage');
  let effectBaseDraft = $state(1);
  let effectPerDraft = $state(0.5);
  let exclusiveDraft = $state('');

  const enchantments = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'enchantment' }> => n.kind === 'enchantment')
  );
  const enchantment = $derived.by<EnchantmentNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'enchantment') return sel;
    return enchantments[0] ?? null;
  });
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!enchantment || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === enchantment.uuid);
  });
  const enchantJson = $derived(enchantment ? app.snapshot?.enchantJson?.[enchantment.uuid] ?? '' : '');
  const curve = $derived(enchantment ? app.snapshot?.enchantCurves?.[enchantment.uuid] ?? [] : []);

  const graph = $derived.by(() => {
    const points = curve;
    const width = 280;
    const height = 138;
    const padL = 28;
    const padR = 10;
    const padT = 12;
    const padB = 22;
    const maxY = Math.max(
      10,
      ...points.map((p) => p.maxCost),
      minBaseDraft,
      maxBaseDraft
    );
    const maxLevel = Math.max(1, points.length);
    const x = (idx: number) =>
      padL + (maxLevel === 1 ? (width - padL - padR) / 2 : (idx / (maxLevel - 1)) * (width - padL - padR));
    const y = (v: number) => padT + (1 - v / maxY) * (height - padT - padB);
    const minLine = points.map((p, i) => `${x(i).toFixed(1)},${y(p.minCost).toFixed(1)}`).join(' ');
    const maxLine = points.map((p, i) => `${x(i).toFixed(1)},${y(p.maxCost).toFixed(1)}`).join(' ');
    return { width, height, padL, padR, padT, padB, maxY, maxLevel, minLine, maxLine, x, y };
  });

  function syncFrom(e: EnchantmentNode | null) {
    if (!e) return;
    untrack(() => {
      nameFaDraft = e.nameFa;
      nameEnDraft = e.nameEn;
      maxLevelDraft = e.maxLevel;
      weightDraft = e.weight;
      anvilDraft = e.anvilCost;
      minBaseDraft = e.minCostBase;
      minPerDraft = e.minCostPerLevel;
      maxBaseDraft = e.maxCostBase;
      maxPerDraft = e.maxCostPerLevel;
      supportedDraft = e.supportedItems;
      primaryDraft = e.primaryItems;
      slotsDraft = [...e.slots];
      effectKindDraft = e.effectKind;
      effectBaseDraft = e.effectBase;
      effectPerDraft = e.effectPerLevel;
      exclusiveDraft = e.exclusiveWith.join(', ');
    });
  }

  $effect(() => {
    const uuid = enchantment?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(enchantment);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !enchantment) return null;
    return {
      code: 'command.enchant',
      severity: 'error',
      nodeUuid: enchantment.uuid,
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

  function prefixIssues(prefix: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field.startsWith(prefix));
    const local = localIssue();
    if (local && local.field.startsWith(prefix) && !out.some((i) => i.messageFa === local.messageFa)) out.push(local);
    return out;
  }

  async function setField(update: EnchantFieldUpdate) {
    if (!enchantment) return;
    await app.runCommand({ cmd: 'SetEnchantField', uuid: enchantment.uuid, update });
  }

  async function commitText(field: 'nameFa' | 'nameEn' | 'supportedItems' | 'primaryItems', draft: string) {
    if (!enchantment) return;
    const v = draft.trim();
    if (v !== enchantment[field]) await setField({ field, value: v } as EnchantFieldUpdate);
  }

  async function commitNumber(
    field:
      | 'maxLevel'
      | 'weight'
      | 'anvilCost'
      | 'minCostBase'
      | 'minCostPerLevel'
      | 'maxCostBase'
      | 'maxCostPerLevel'
      | 'effectBase'
      | 'effectPerLevel',
    draft: number,
    raw: string
  ) {
    if (!enchantment) return;
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) return;
    const integer = ['maxLevel', 'weight', 'anvilCost', 'minCostBase', 'minCostPerLevel', 'maxCostBase', 'maxCostPerLevel'].includes(field);
    const v = integer ? Math.round(parsed) : parsed;
    if (v === enchantment[field]) return;
    if (field === 'maxLevel') maxLevelDraft = v;
    else if (field === 'weight') weightDraft = v;
    else if (field === 'anvilCost') anvilDraft = v;
    else if (field === 'minCostBase') minBaseDraft = v;
    else if (field === 'minCostPerLevel') minPerDraft = v;
    else if (field === 'maxCostBase') maxBaseDraft = v;
    else if (field === 'maxCostPerLevel') maxPerDraft = v;
    else if (field === 'effectBase') effectBaseDraft = v;
    else if (field === 'effectPerLevel') effectPerDraft = v;
    void draft;
    await setField({ field, value: v } as EnchantFieldUpdate);
  }

  async function commitEffectKind(kind: EnchantEffectKind) {
    effectKindDraft = kind;
    if (enchantment && kind !== enchantment.effectKind) await setField({ field: 'effectKind', value: kind });
  }

  async function toggleSlot(slot: EnchantSlot) {
    const next = slotsDraft.includes(slot) ? slotsDraft.filter((s) => s !== slot) : [...slotsDraft, slot];
    slotsDraft = next;
    await setField({ field: 'slots', value: next });
  }

  async function commitExclusive() {
    if (!enchantment) return;
    const list = exclusiveDraft.split(/[,\n،]/).map((s) => s.trim()).filter(Boolean);
    if (list.join('\n') === enchantment.exclusiveWith.join('\n')) return;
    await setField({ field: 'exclusiveWith', value: list });
  }

  async function createEnchantment() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:enchantment`;
    const outcome = await app.runCommand({
      cmd: 'CreateEnchantment',
      id,
      nameFa: newFa.trim() || 'طلسم تازه',
      nameEn: newEn.trim() || 'New Enchantment',
      effectKind: newKind
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن طلسم نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'enchantments');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function removeEnchantment() {
    if (!enchantment) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: enchantment.uuid });
    if (outcome) {
      app.notify('info', 'طلسم حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = enchantments.find((e) => e.uuid !== enchantment.uuid);
      app.select(next?.uuid ?? null);
    }
  }
</script>

{#if !enchantment}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="enchant" size={38} /></div>
      <h3>هنوز طلسمی نساختی</h3>
      <p>یه طلسم داده‌محور با سطح، هزینه و اثر بساز؛ توی ماینکرفت ۲۶٫۴٫۱ طلسم‌ها دیگه کد جاوا نمی‌خوان.</p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-enchant">
        <Icon name="plus" size={14} /> طلسم تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="enchant-create-card">
          <div class="field">
            <label for="enchant-new-effect">نوع اثر</label>
            <select id="enchant-new-effect" class="select" bind:value={newKind} data-testid="new-enchant-effect">
              {#each EFFECTS as e (e.id)}<option value={e.id}>{e.label}</option>{/each}
            </select>
          </div>
          <div class="field">
            <label for="enchant-new-fa">اسم فارسی</label>
            <input id="enchant-new-fa" class="input" bind:value={newFa} data-testid="new-enchant-fa" placeholder="لمس اخگر" />
          </div>
          <div class="field">
            <label for="enchant-new-en">اسم انگلیسی</label>
            <input id="enchant-new-en" class="input ltr" bind:value={newEn} data-testid="new-enchant-en" placeholder="Ember Touch" />
          </div>
          <div class="field">
            <label for="enchant-new-id">شناسه</label>
            <input id="enchant-new-id" class="input ltr mono" bind:value={newId} data-testid="new-enchant-id" placeholder="firecraft:ember_touch" />
          </div>
          {#if createError}
            <div class="field-error"><Icon name="warning" size={12} /> {createError}</div>
          {/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createEnchantment} disabled={app.busy} data-testid="create-enchant-submit">
              <Icon name="check" size={13} /> بساز
            </button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="enchant-panel" data-testid="enchant-section">
    <header class="enchant-head">
      <div class="row">
        <span class="e-ico"><Icon name="enchant" size={15} /></span>
        <div class="grow">
          <h3>سازندهٔ طلسم {enchantment.nameFa || enchantment.nameEn}</h3>
          <div class="ltr mono faint tiny">{enchantment.id}</div>
        </div>
        <button class="icon-btn danger" onclick={removeEnchantment} aria-label="حذف طلسم" data-testid="enchant-delete">
          <Icon name="trash" size={14} />
        </button>
      </div>
      <div class="enchant-pills">
        <span class="pill accent">{EFFECTS.find((e) => e.id === effectKindDraft)?.label}</span>
        <span class="pill">سطح ۱ تا {fa(maxLevelDraft)}</span>
        <span class="pill">وزن {fa(weightDraft)} · سندان {fa(anvilDraft)}</span>
      </div>
    </header>

    <section class="card">
      <div class="section-title">مشخصات و اثر طلسم</div>
      <span class="hint">طلسم‌ها توی ۲۶٫۴٫۱ داده‌محورن؛ فرمت JSON مستقیم می‌ره توی jar و بازی خودش لودش می‌کنه.</span>
      <div class="two-col">
        <div class="field">
          <label for="enchant-name-fa">اسم فارسی</label>
          <input id="enchant-name-fa" class="input" bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="enchant-name-fa" />
        </div>
        <div class="field">
          <label for="enchant-name-en">اسم انگلیسی</label>
          <input id="enchant-name-en" class="input ltr" bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="enchant-name-en" />
        </div>
      </div>
      <div class="field">
        <label for="enchant-effect">نوع اثر</label>
        <select
          id="enchant-effect"
          class="select"
          value={effectKindDraft}
          onchange={(e) => commitEffectKind((e.currentTarget as HTMLSelectElement).value as EnchantEffectKind)}
          data-testid="enchant-effect"
        >
          {#each EFFECTS as e (e.id)}<option value={e.id}>{e.label}</option>{/each}
        </select>
        <span class="hint">{EFFECTS.find((e) => e.id === effectKindDraft)?.hint}</span>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="enchant-effect-base">قدرت پایهٔ اثر</label>
          <input
            id="enchant-effect-base"
            class="input"
            type="number"
            step="0.1"
            bind:value={effectBaseDraft}
            onchange={(e) => commitNumber('effectBase', effectBaseDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-effect-base"
          />
          <span class="hint">سطح ۱ با این عدد شروع می‌شه.</span>
          {#each issuesFor('effectBase') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="enchant-effect-per">افزایش هر سطح</label>
          <input
            id="enchant-effect-per"
            class="input"
            type="number"
            step="0.1"
            bind:value={effectPerDraft}
            onchange={(e) => commitNumber('effectPerLevel', effectPerDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-effect-per"
          />
          <span class="hint">هر سطح بالاتر این مقدار به اثر اضافه می‌شه.</span>
          {#each issuesFor('effectPerLevel') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="three-col">
        <div class="field">
          <label for="enchant-max-level">بیشترین سطح</label>
          <input
            id="enchant-max-level"
            class="input"
            type="number"
            bind:value={maxLevelDraft}
            onchange={(e) => commitNumber('maxLevel', maxLevelDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-max-level"
          />
          {#each issuesFor('maxLevel') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="enchant-weight">وزن (شانس پیدا شدن)</label>
          <input
            id="enchant-weight"
            class="input"
            type="number"
            bind:value={weightDraft}
            onchange={(e) => commitNumber('weight', weightDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-weight"
          />
          <span class="hint">۱ تا ۱۰۲۴؛ عدد بیشتر = شانس بیشتر توی چرخه‌سنگ.</span>
          {#each issuesFor('weight') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="enchant-anvil">هزینهٔ سندان</label>
          <input
            id="enchant-anvil"
            class="input"
            type="number"
            bind:value={anvilDraft}
            onchange={(e) => commitNumber('anvilCost', anvilDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-anvil"
          />
          {#each issuesFor('anvilCost') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card" data-testid="enchant-cost-section">
      <div class="section-title">نمودار منحنی هزینه</div>
      <span class="hint">این نمودار از همین چهار عدد هزینه ساخته می‌شه؛ خط پایین کمترین و خط بالا بیشترین هزینهٔ چرخه‌سنگ برای هر سطحه. همون عددها توی JSON می‌رن.</span>
      <div
        class="cost-graph-wrap"
        data-testid="enchant-cost-graph"
        data-max-level={enchantment.maxLevel}
        data-min-base={enchantment.minCostBase}
        data-min-per={enchantment.minCostPerLevel}
        data-max-base={enchantment.maxCostBase}
        data-max-per={enchantment.maxCostPerLevel}
      >
        <svg viewBox={`0 0 ${graph.width} ${graph.height}`} role="img" aria-label="نمودار هزینه طلسم">
          <line x1={graph.padL} y1={graph.height - graph.padB} x2={graph.width - graph.padR} y2={graph.height - graph.padB} stroke="rgba(255,255,255,0.18)" />
          <line x1={graph.padL} y1={graph.padT} x2={graph.padL} y2={graph.height - graph.padB} stroke="rgba(255,255,255,0.18)" />
          {#if curve.length > 0}
            <polyline points={graph.maxLine} fill="none" stroke="#ffb454" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
            <polyline points={graph.minLine} fill="none" stroke="#7fb2ff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
            {#each curve as p, i (p.level)}
              <circle cx={graph.x(i)} cy={graph.y(p.minCost)} r="2.6" fill="#7fb2ff" />
              <circle cx={graph.x(i)} cy={graph.y(p.maxCost)} r="2.6" fill="#ffb454" />
              <text x={graph.x(i)} y={graph.height - 7} text-anchor="middle" fill="#94a6bd" font-size="8.5">{fa(p.level)}</text>
            {/each}
          {/if}
          <text x="4" y={graph.padT + 6} fill="#94a6bd" font-size="8">{fa(Math.round(graph.maxY))}</text>
          <text x="4" y={graph.height - graph.padB} fill="#94a6bd" font-size="8">۰</text>
        </svg>
        <div class="graph-legend">
          <span><i style="background:#7fb2ff"></i> کمترین هزینه</span>
          <span><i style="background:#ffb454"></i> بیشترین هزینه</span>
          <span class="faint">سطح‌ها: {curve.map((p) => fa(p.level)).join('، ')}</span>
        </div>
        <div class="curve-points">
          {#each curve as p (p.level)}
            <span class="pill">سطح {fa(p.level)} · کم {fa(p.minCost)} · بیش {fa(p.maxCost)}</span>
          {/each}
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="enchant-min-base">کمترین هزینهٔ پایه</label>
          <input
            id="enchant-min-base"
            class="input"
            type="number"
            bind:value={minBaseDraft}
            onchange={(e) => commitNumber('minCostBase', minBaseDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-min-base"
          />
          {#each issuesFor('minCostBase') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="enchant-min-per">افزایش کمترین هزینه هر سطح</label>
          <input
            id="enchant-min-per"
            class="input"
            type="number"
            bind:value={minPerDraft}
            onchange={(e) => commitNumber('minCostPerLevel', minPerDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-min-per"
          />
          {#each issuesFor('minCostPerLevel') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="enchant-max-base">بیشترین هزینهٔ پایه</label>
          <input
            id="enchant-max-base"
            class="input"
            type="number"
            bind:value={maxBaseDraft}
            onchange={(e) => commitNumber('maxCostBase', maxBaseDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-max-base"
          />
          {#each issuesFor('maxCostBase') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
        <div class="field">
          <label for="enchant-max-per">افزایش بیشترین هزینه هر سطح</label>
          <input
            id="enchant-max-per"
            class="input"
            type="number"
            bind:value={maxPerDraft}
            onchange={(e) => commitNumber('maxCostPerLevel', maxPerDraft, (e.currentTarget as HTMLInputElement).value)}
            data-testid="enchant-max-per"
          />
          {#each issuesFor('maxCostPerLevel') as e (e.code + e.messageFa)}
            <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
          {/each}
        </div>
      </div>
    </section>

    <section class="card">
      <div class="section-title">روی چه آیتم‌ها و جاهایی کار کنه؟</div>
      <span class="hint">می‌تونی یه تگ بنویسی (مثل #minecraft:enchantable/sharp_weapon) تا روی یه گروه از آیتم‌ها کار کنه؛ شناسهٔ یه آیتم خاص هم قبوله.</span>
      <div class="field">
        <label for="enchant-supported">آیتم‌های پشتیبانی‌شده</label>
        <input
          id="enchant-supported"
          class="input ltr mono"
          bind:value={supportedDraft}
          onchange={(e) => commitText('supportedItems', (e.currentTarget as HTMLInputElement).value)}
          data-testid="enchant-supported"
        />
        {#each issuesFor('supportedItems') as e (e.code + e.messageFa)}
          <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
      </div>
      <div class="field">
        <label for="enchant-primary">آیتم‌های اصلی پیشنهادی (اختیاری)</label>
        <input
          id="enchant-primary"
          class="input ltr mono"
          bind:value={primaryDraft}
          onchange={(e) => commitText('primaryItems', (e.currentTarget as HTMLInputElement).value)}
          data-testid="enchant-primary"
        />
        <span class="hint">اگه خالی باشه، بازی از آیتم‌های پشتیبانی‌شده استفاده می‌کنه.</span>
        {#each issuesFor('primaryItems') as e (e.code + e.messageFa)}
          <div class="field-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
      </div>
      <div class="field">
        <label>جاهای طلسم</label>
        <div class="slot-grid" data-testid="enchant-slots">
          {#each SLOTS as s (s.id)}
            <label class="slot-chip" class:on={slotsDraft.includes(s.id)}>
              <input type="checkbox" checked={slotsDraft.includes(s.id)} onchange={() => toggleSlot(s.id)} data-testid={`enchant-slot-${s.id}`} />
              {s.label}
            </label>
          {/each}
        </div>
        {#each issuesFor('slots') as e (e.code + e.messageFa)}
          <div class="field-error" data-testid="enchant-slots-error"><Icon name="warning" size={12} /> {e.messageFa}</div>
        {/each}
      </div>
    </section>

    <section class="card">
      <div class="section-title">ناسازگاری با طلسم‌های دیگه</div>
      <span class="hint">هر طلسمی که با این یکی توی یه آیتم جمع نمی‌شه رو با شناسه بنویس (با ویرگول جدا کن). بازی خودش موقع طلسم‌کردن این ناسازگاری رو چک می‌کنه.</span>
      <div class="field">
        <label for="enchant-exclusive">طلسم‌های ناسازگار</label>
        <input
          id="enchant-exclusive"
          class="input ltr mono"
          bind:value={exclusiveDraft}
          onchange={commitExclusive}
          data-testid="enchant-exclusive"
          placeholder="firecraft:ember_frost"
        />
        {#each prefixIssues('exclusiveWith') as e (e.code + e.field + e.messageFa)}
          <div class={e.severity === 'error' ? 'field-error' : 'field-warning'} data-testid="enchant-exclusive-issue">
            <Icon name="warning" size={12} /> {e.messageFa}
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="enchant-json-section">
      <div class="section-title">JSON طلسم (۲۶٫۴٫۱)</div>
      <span class="hint">همین فایل توی data/&lt;مود&gt;/enchantment/ می‌ره و بازی مستقیم لودش می‌کنه.</span>
      <pre class="json-preview ltr mono" data-testid="enchant-json-preview">{enchantJson}</pre>
    </section>
  </div>
{/if}

<style>
  .enchant-panel {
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
  .enchant-head {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(190, 140, 255, 0.28);
    background: linear-gradient(180deg, rgba(190, 140, 255, 0.12), rgba(190, 140, 255, 0.02));
  }
  .e-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    color: #c9a2ff;
    background: rgba(190, 140, 255, 0.14);
    border: 1px solid rgba(190, 140, 255, 0.34);
    flex: 0 0 auto;
  }
  .enchant-head h3 {
    margin: 0;
    font-size: 13px;
  }
  .enchant-pills {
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
  .three-col {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .cost-graph-wrap {
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(3, 7, 12, 0.55);
  }
  .cost-graph-wrap svg {
    width: 100%;
    height: auto;
    display: block;
  }
  .graph-legend {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
    font-size: 10px;
    align-items: center;
  }
  .graph-legend i {
    display: inline-block;
    width: 10px;
    height: 3px;
    border-radius: 2px;
    margin-inline-end: 4px;
    vertical-align: middle;
  }
  .curve-points {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 6px;
  }
  .curve-points .pill {
    font-size: 9.5px;
  }
  .slot-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .slot-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 7px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(5, 9, 15, 0.4);
    font-size: 10.5px;
    cursor: pointer;
  }
  .slot-chip.on {
    border-color: rgba(190, 140, 255, 0.55);
    background: rgba(190, 140, 255, 0.14);
    color: #e2ccff;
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
