<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    Command,
    Node,
    ToolFieldUpdate,
    ToolKind,
    ToolProfileNode,
    ToolTier,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  let { itemUuid }: { itemUuid: string } = $props();

  const KINDS: { id: ToolKind; label: string; hint: string }[] = [
    { id: 'pickaxe', label: 'کلنگ', hint: 'سنگ و کانی‌ها رو می‌کنه؛ سرعتش روی سنگ مهمه.' },
    { id: 'axe', label: 'تبر', hint: 'چوب و وسایل چوبی رو سریع‌تر می‌کنه و ضربهٔ سنگینی داره.' },
    { id: 'shovel', label: 'بیل', hint: 'خاک و شن و ماسه رو تندتر می‌کنه.' },
    { id: 'hoe', label: 'بیلچه', hint: 'برای کشاورزی و کندن برگ‌ها و یونجه خوبه.' },
    { id: 'sword', label: 'شمشیر', hint: 'برای جنگ نزدیک؛ آسیب بیشتر و سرعت حملهٔ متعادل.' },
    { id: 'bow', label: 'کمان', hint: 'رفتار آمادهٔ کمان ماینکرفت؛ تیر پرتاب می‌کنه.' },
    { id: 'crossbow', label: 'تیرکمان', hint: 'رفتار آمادهٔ تیرکمان؛ تیر رو شارژ و بعد شلیک می‌کنه.' }
  ];

  const TIERS: {
    id: ToolTier;
    label: string;
    miningSpeed: number;
    durability: number;
    enchantability: number;
  }[] = [
    { id: 'wood', label: 'چوبی', miningSpeed: 2, durability: 59, enchantability: 15 },
    { id: 'stone', label: 'سنگی', miningSpeed: 4, durability: 131, enchantability: 5 },
    { id: 'iron', label: 'آهنی', miningSpeed: 6, durability: 250, enchantability: 14 },
    { id: 'diamond', label: 'الماسی', miningSpeed: 8, durability: 1561, enchantability: 10 },
    { id: 'netherite', label: 'نتریتی', miningSpeed: 9, durability: 2031, enchantability: 15 }
  ];

  const VANILLA_REPAIR: { id: string; label: string }[] = [
    { id: 'minecraft:iron_ingot', label: 'شمش آهن' },
    { id: 'minecraft:copper_ingot', label: 'شمش مس' },
    { id: 'minecraft:gold_ingot', label: 'شمش طلا' },
    { id: 'minecraft:diamond', label: 'الماس' },
    { id: 'minecraft:emerald', label: 'زمرد' },
    { id: 'minecraft:netherite_ingot', label: 'شمش نتریت' },
    { id: 'minecraft:stick', label: 'چوب‌دستی' },
    { id: 'minecraft:cobblestone', label: 'سنگ‌فرش' },
    { id: 'minecraft:oak_planks', label: 'تختهٔ چوب بلوط' },
    { id: 'minecraft:stone', label: 'سنگ' },
    { id: 'minecraft:leather', label: 'چرم' },
    { id: 'minecraft:string', label: 'نخ' },
    { id: 'minecraft:flint', label: 'سنگ چخماق' },
    { id: 'minecraft:feather', label: 'پر' }
  ];

  type ToolTagged = Extract<Node, { kind: 'tool_profile' }>;

  let kindDraft = $state<ToolKind>('pickaxe');
  let tierDraft = $state<ToolTier>('iron');
  let miningSpeedDraft = $state(6);
  let durabilityDraft = $state(250);
  let enchantDraft = $state(14);
  let damageDraft = $state(1);
  let speedDraft = $state(-2.8);
  let repairDraft = $state('minecraft:iron_ingot');

  const profile = $derived.by<ToolTagged | null>(() => {
    if (!app.snapshot) return null;
    const found = Object.values(app.snapshot.project.nodes).find(
      (n): n is ToolTagged => n.kind === 'tool_profile' && n.itemUuid === itemUuid
    );
    return found ?? null;
  });

  const projectItems = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<Node, { kind: 'item' }> => n.kind === 'item' && n.uuid !== itemUuid)
  );

  const repairOptions = $derived.by(() => {
    const out = [...VANILLA_REPAIR];
    for (const it of projectItems) {
      out.push({ id: it.id, label: `${it.nameFa || it.nameEn || it.id}` });
    }
    if (profile && !out.some((o) => o.id === profile.repairIngredient)) {
      out.push({ id: profile.repairIngredient, label: profile.repairIngredient });
    }
    return out;
  });

  const profileIssues = $derived.by<ValidationIssue[]>(() => {
    if (!profile || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((issue) => issue.nodeUuid === profile.uuid);
  });

  const isProjectile = $derived(kindDraft === 'bow' || kindDraft === 'crossbow');

  function syncFromProfile(p: ToolTagged | null) {
    if (!p) return;
    untrack(() => {
      kindDraft = p.toolKind;
      tierDraft = p.tier;
      miningSpeedDraft = Number(p.miningSpeed.toFixed(2));
      durabilityDraft = p.durability;
      enchantDraft = p.enchantability;
      damageDraft = Number(p.attackDamage.toFixed(2));
      speedDraft = Number(p.attackSpeed.toFixed(2));
      repairDraft = p.repairIngredient;
    });
  }

  $effect(() => {
    const uuid = profile?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFromProfile(profile);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function errorsFor(field: string): ValidationIssue[] {
    const out = profileIssues.filter((i) => i.field === field && i.severity === 'error');
    const local = app.errorField;
    if (local && local.field === field && !out.some((i) => i.messageFa === local.message)) {
      return [
        ...out,
        {
          code: 'command.tool',
          severity: 'error',
          nodeUuid: profile?.uuid ?? null,
          path: '',
          field,
          messageFa: local.message,
          technical: '',
          fix: null
        } as ValidationIssue
      ];
    }
    return out;
  }

  function warningsFor(field: string): ValidationIssue[] {
    return profileIssues.filter((i) => i.field === field && i.severity === 'warning');
  }

  async function attach() {
    await app.runCommand({ cmd: 'AttachTool', itemUuid, kind: 'pickaxe' });
  }

  async function removeTool() {
    if (!profile) return;
    await app.runCommand({ cmd: 'DeleteNode', uuid: profile.uuid });
    app.notify('info', 'این آیتم دیگه ابزار نیست.');
  }

  async function setField(update: ToolFieldUpdate) {
    if (!profile) return;
    await app.runCommand({ cmd: 'SetToolField', uuid: profile.uuid, update });
  }

  function readNumber(e: Event, fallback: number): number {
    const raw = Number((e.currentTarget as HTMLInputElement).value);
    return Number.isFinite(raw) ? raw : fallback;
  }

  async function commitKind(e: Event) {
    const v = (e.currentTarget as HTMLSelectElement).value as ToolKind;
    kindDraft = v;
    if (v !== profile?.toolKind) await setField({ field: 'kind', value: v });
  }

  async function commitTier(e: Event) {
    const tier = (e.currentTarget as HTMLSelectElement).value as ToolTier;
    tierDraft = tier;
    if (!profile) return;
    const preset = TIERS.find((t) => t.id === tier) ?? TIERS[2];
    if (kindDraft === 'bow' || kindDraft === 'crossbow') {
      await setField({ field: 'tier', value: tier });
      return;
    }
    miningSpeedDraft = preset.miningSpeed;
    durabilityDraft = preset.durability;
    enchantDraft = preset.enchantability;
    const commands: Command[] = [
      { cmd: 'SetToolField', uuid: profile.uuid, update: { field: 'tier', value: tier } },
      {
        cmd: 'SetToolField',
        uuid: profile.uuid,
        update: { field: 'miningSpeed', value: preset.miningSpeed }
      },
      {
        cmd: 'SetToolField',
        uuid: profile.uuid,
        update: { field: 'durability', value: preset.durability }
      },
      {
        cmd: 'SetToolField',
        uuid: profile.uuid,
        update: { field: 'enchantability', value: preset.enchantability }
      }
    ];
    await app.runTransaction(commands);
  }

  async function commitMiningSpeed(e: Event) {
    const v = readNumber(e, miningSpeedDraft);
    miningSpeedDraft = v;
    if (v !== profile?.miningSpeed) await setField({ field: 'miningSpeed', value: v });
  }

  async function commitDurability(e: Event) {
    const v = Math.round(readNumber(e, durabilityDraft));
    durabilityDraft = v;
    if (v !== profile?.durability) await setField({ field: 'durability', value: v });
  }

  async function commitEnchant(e: Event) {
    const v = Math.round(readNumber(e, enchantDraft));
    enchantDraft = v;
    if (v !== profile?.enchantability) await setField({ field: 'enchantability', value: v });
  }

  async function commitDamage(e: Event) {
    const v = readNumber(e, damageDraft);
    damageDraft = v;
    if (v !== profile?.attackDamage) await setField({ field: 'attackDamage', value: v });
  }

  async function commitSpeed(e: Event) {
    const v = readNumber(e, speedDraft);
    speedDraft = v;
    if (v !== profile?.attackSpeed) await setField({ field: 'attackSpeed', value: v });
  }

  async function commitRepair(e: Event) {
    const v = (e.currentTarget as HTMLSelectElement).value;
    repairDraft = v;
    if (v !== profile?.repairIngredient) await setField({ field: 'repairIngredient', value: v });
  }
</script>

<section class="tool-card" data-testid="tool-section">
  <header class="tool-head">
    <div class="row">
      <span class="t-ico"><Icon name="sword" size={14} /></span>
      <div>
        <h3>ابزار و سلاح</h3>
        <p class="faint">یه ابزار یا سلاح با جنس خودت بساز؛ اعدادش رو با توضیح فارسی تنظیم کن.</p>
      </div>
    </div>
    {#if profile}
      <button
        class="icon-btn"
        onclick={removeTool}
        title="ابزار نباشه"
        aria-label="حذف پروفایل ابزار"
        data-testid="tool-remove"
      >
        <Icon name="trash" size={14} />
      </button>
    {/if}
  </header>

  {#if !profile}
    <div class="attach-box">
      <div class="grow">
        <div class="attach-title">این آیتم رو ابزار کن</div>
        <div class="hint">اول یه کلنگ آهنی آماده می‌سازیم؛ بعد می‌تونی نوع، جنس و همهٔ عددها رو عوض کنی.</div>
      </div>
      <button class="btn primary" onclick={attach} disabled={app.busy} data-testid="tool-attach">
        <Icon name="plus" size={14} />
        ابزارش کن
      </button>
    </div>
  {:else}
    <div class="field">
      <label for="tool-kind">چه چیزی باشه؟</label>
      <select
        id="tool-kind"
        class="select"
        value={kindDraft}
        onchange={(e) => commitKind(e)}
        data-testid="tool-kind"
        data-field="kind"
      >
        {#each KINDS as k (k.id)}
          <option value={k.id}>{k.label}</option>
        {/each}
      </select>
      <span class="hint">{KINDS.find((k) => k.id === kindDraft)?.hint}</span>
      {#each errorsFor('kind') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
    </div>

    {#if isProjectile}
      <div class="preset-note">
        <Icon name="info" size={13} />
        <span>
          کمان و تیرکمان رفتار آمادهٔ ماینکرفت رو دارن؛ فقط دوام، شانس جادویی و آیتم تعمیر رو تنظیم کن.
        </span>
      </div>
    {:else}
      <div class="field">
        <label for="tool-tier">جنس و سطح معدن‌کاری</label>
        <select
          id="tool-tier"
          class="select"
          value={tierDraft}
          onchange={(e) => commitTier(e)}
          data-testid="tool-tier"
          data-field="tier"
        >
          {#each TIERS as t (t.id)}
            <option value={t.id}>{t.label}</option>
          {/each}
        </select>
        <span class="hint">
          جنس مشخص می‌کنه با چه بلوک‌هایی کار کنه و عددهای پیش‌فرض رو پر می‌کنه؛ بعدش هر عددی خواستی دستی عوض کن.
        </span>
        {#each errorsFor('tier') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
      </div>

      <div class="two-col">
        <div class="field" class:has-error={errorsFor('miningSpeed').length > 0}>
          <label for="tool-mining-speed">
            سرعت کنده‌کاری
            <span class="val">{fa(miningSpeedDraft)}</span>
          </label>
          <input
            id="tool-mining-speed"
            class="input ltr"
            type="number"
            min="0.1"
            max="50"
            step="0.5"
            bind:value={miningSpeedDraft}
            onchange={(e) => commitMiningSpeed(e)}
            data-testid="tool-mining-speed"
            data-field="miningSpeed"
          />
          <span class="hint">هرچی بیشتر، بلوک سریع‌تر می‌شکنه. سنگ ۴، آهن ۶، الماس ۸.</span>
          {#each errorsFor('miningSpeed') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>

        <div class="field" class:has-error={errorsFor('durability').length > 0}>
          <label for="tool-durability">
            دوام
            <span class="val">{fa(durabilityDraft)} ضربه</span>
          </label>
          <input
            id="tool-durability"
            class="input ltr"
            type="number"
            min="1"
            max="10000"
            step="1"
            bind:value={durabilityDraft}
            onchange={(e) => commitDurability(e)}
            data-testid="tool-durability"
            data-field="durability"
          />
          <span class="hint">تا چند ضربه دووم میاره؛ چوب ۵۹، آهن ۲۵۰، الماس ۱۵۶۱.</span>
          {#each errorsFor('durability') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>
      </div>

      <div class="two-col">
        <div class="field" class:has-error={errorsFor('attackDamage').length > 0}>
          <label for="tool-damage">
            آسیب
            <span class="val">{fa(damageDraft)}</span>
          </label>
          <input
            id="tool-damage"
            class="input ltr"
            type="number"
            min="-10"
            max="50"
            step="0.5"
            bind:value={damageDraft}
            onchange={(e) => commitDamage(e)}
            data-testid="tool-damage"
            data-field="attackDamage"
          />
          <span class="hint">روی آسیب پایهٔ بازیکن اضافه می‌شه؛ شمشیر معمولی ۳ و کلنگ ۱.</span>
          {#each errorsFor('attackDamage') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>

        <div class="field" class:has-error={errorsFor('attackSpeed').length > 0}>
          <label for="tool-speed">
            سرعت حمله
            <span class="val">{fa(speedDraft)}</span>
          </label>
          <input
            id="tool-speed"
            class="input ltr"
            type="number"
            min="-10"
            max="10"
            step="0.1"
            bind:value={speedDraft}
            onchange={(e) => commitSpeed(e)}
            data-testid="tool-speed"
            data-field="attackSpeed"
          />
          <span class="hint">عدد نزدیک‌تر به صفر یعنی ضربه‌های پشت‌سرهم‌تر؛ شمشیر -۲٫۴ و کلنگ -۲٫۸.</span>
          {#each errorsFor('attackSpeed') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>
      </div>
    {/if}

    {#if isProjectile}
      <div class="field" class:has-error={errorsFor('durability').length > 0}>
        <label for="tool-durability">
          دوام
          <span class="val">{fa(durabilityDraft)} ضربه</span>
        </label>
        <input
          id="tool-durability"
          class="input ltr"
          type="number"
          min="1"
          max="10000"
          step="1"
          bind:value={durabilityDraft}
          onchange={(e) => commitDurability(e)}
          data-testid="tool-durability"
          data-field="durability"
        />
        <span class="hint">کمان معمولی ۳۸۴ و تیرکمان ۴۶۵ بار کار می‌کنه.</span>
        {#each errorsFor('durability') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
      </div>
    {/if}

    <div class="field" class:has-error={errorsFor('enchantability').length > 0}>
      <label for="tool-enchant">
        شانس جادویی
        <span class="val">{fa(enchantDraft)}</span>
      </label>
      <input
        id="tool-enchant"
        class="input ltr"
        type="number"
        min="0"
        max="100"
        step="1"
        bind:value={enchantDraft}
        onchange={(e) => commitEnchant(e)}
        data-testid="tool-enchantability"
        data-field="enchantability"
      />
      <span class="hint">هرچی بیشتر، جادوهای بهتری روی ابزار می‌شینه؛ سنگ ۵، آهن ۱۴، طلا ۲۲.</span>
      {#each errorsFor('enchantability') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
      {#each warningsFor('enchantability') as warn}
        <div class="field-warn"><Icon name="info" size={12} /> {warn.messageFa}</div>
      {/each}
    </div>

    <div class="field" class:has-error={errorsFor('repairIngredient').length > 0}>
      <label for="tool-repair">با چی تعمیر بشه؟</label>
      <select
        id="tool-repair"
        class="select"
        value={repairDraft}
        onchange={(e) => commitRepair(e)}
        data-testid="tool-repair"
        data-field="repairIngredient"
      >
        {#each repairOptions as opt (opt.id)}
          <option value={opt.id}>{opt.label}</option>
        {/each}
      </select>
      <span class="hint">توی سندان با این آیتم تعمیر می‌شه؛ می‌تونی یکی از آیتم‌های خودت رو هم انتخاب کنی.</span>
      {#each errorsFor('repairIngredient') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .tool-card {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(140, 190, 255, 0.26);
    background: linear-gradient(180deg, rgba(100, 160, 240, 0.075), rgba(100, 160, 240, 0.015));
  }
  .tool-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 6px;
  }
  .tool-head h3 {
    margin: 0;
    font-size: 12px;
  }
  .tool-head p {
    margin: 0;
    font-size: 10px;
    line-height: 1.5;
  }
  .t-ico {
    width: 27px;
    height: 27px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    color: #9ecbff;
    background: rgba(110, 170, 250, 0.15);
    border: 1px solid rgba(140, 190, 255, 0.28);
    flex: 0 0 auto;
  }
  .attach-box {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    padding: 8px;
    border-radius: 10px;
    border: 1px dashed rgba(140, 190, 255, 0.35);
    background: rgba(0, 0, 0, 0.16);
  }
  .attach-title {
    font-size: 11.5px;
    font-weight: 600;
  }
  .preset-note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding: 7px 8px;
    border-radius: 9px;
    font-size: 10.5px;
    line-height: 1.6;
    color: var(--text-soft);
    background: rgba(110, 170, 250, 0.08);
    border: 1px solid rgba(140, 190, 255, 0.2);
  }
  .field label {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .val {
    color: #9ecbff;
    font-size: 10.5px;
    font-weight: 600;
    white-space: nowrap;
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 7px;
  }
</style>
