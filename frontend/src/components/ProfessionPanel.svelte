<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    Node,
    ProfessionFieldUpdate,
    ProfessionKind,
    ProfessionNode,
    TradePool,
    ValidationIssue,
    VillagerTradeOffer
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const KINDS: { id: ProfessionKind; label: string; hint: string }[] = [
    {
      id: 'villager',
      label: 'شغل روستایی',
      hint: 'روستایی‌های بی‌کار وقتی بلوک ایستگاه کارِ این شغل رو نزدیک خودشون ببینن این شغل رو برمی‌دارن و از معامله‌های سطح ۱ شروع می‌کنن.'
    },
    {
      id: 'wandering_trader',
      label: 'معامله‌های مسافر دوره‌گرد',
      hint: 'این معامله‌ها به استخرهای معمولی، کمیاب یا خریدِ مسافر دوره‌گرد اضافه می‌شن و ایستگاه کار لازم ندارن.'
    }
  ];

  const WORK_SOUNDS: { id: string; label: string }[] = [
    { id: 'minecraft:entity.villager.work_armorer', label: 'زره‌ساز' },
    { id: 'minecraft:entity.villager.work_butcher', label: 'قصاب' },
    { id: 'minecraft:entity.villager.work_cartographer', label: 'نقشه‌کش' },
    { id: 'minecraft:entity.villager.work_cleric', label: 'روحانی' },
    { id: 'minecraft:entity.villager.work_farmer', label: 'کشاورز' },
    { id: 'minecraft:entity.villager.work_fisherman', label: 'ماهیگیر' },
    { id: 'minecraft:entity.villager.work_fletcher', label: 'تیرساز' },
    { id: 'minecraft:entity.villager.work_leatherworker', label: 'چرم‌ساز' },
    { id: 'minecraft:entity.villager.work_librarian', label: 'کتابدار' },
    { id: 'minecraft:entity.villager.work_mason', label: 'سنگ‌تراش' },
    { id: 'minecraft:entity.villager.work_shepherd', label: 'چوپان' },
    { id: 'minecraft:entity.villager.work_toolsmith', label: 'ابزارساز' }
  ];

  const VILLAGER_POOLS: TradePool[] = ['level1', 'level2', 'level3', 'level4', 'level5'];
  const WANDERING_POOLS: TradePool[] = ['wandering_common', 'wandering_uncommon', 'wandering_buying'];
  const POOL_LABELS: Record<TradePool, string> = {
    level1: 'سطح ۱ (تازه‌کار)',
    level2: 'سطح ۲ (کارآموز)',
    level3: 'سطح ۳ (استاد)',
    level4: 'سطح ۴ (ماهر)',
    level5: 'سطح ۵ (بزرگ)',
    wandering_common: 'مسافر — معمولی',
    wandering_uncommon: 'مسافر — کمیاب',
    wandering_buying: 'مسافر — خرید از بازیکن'
  };

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newKind = $state<ProfessionKind>('villager');
  let newWorkstation = $state('');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let workstationDraft = $state('');
  let workSoundDraft = $state('');
  let amountDraft = $state(2);

  const professions = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'profession' }> => n.kind === 'profession')
  );
  const nodes = $derived.by<ProfessionNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'profession') return sel;
    return professions[0] ?? null;
  });
  const preview = $derived(nodes ? app.snapshot?.professionPreview?.[nodes.uuid] ?? null : null);
  const blocks = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'block' }> => n.kind === 'block')
  );
  const pools = $derived(nodes?.professionKind === 'wandering_trader' ? WANDERING_POOLS : VILLAGER_POOLS);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!nodes || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === nodes.uuid);
  });

  function syncFrom(p: ProfessionNode | null) {
    if (!p) return;
    untrack(() => {
      nameFaDraft = p.nameFa;
      nameEnDraft = p.nameEn;
      workstationDraft = p.workstationBlock;
      workSoundDraft = p.workSound;
      amountDraft = p.tradeSetAmount;
    });
  }
  $effect(() => {
    const uuid = nodes?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(nodes);
  });
  $effect(() => {
    if (!newWorkstation && blocks.length > 0) newWorkstation = blocks[0].id;
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !nodes) return null;
    return {
      code: 'command.profession',
      severity: 'error',
      nodeUuid: nodes.uuid,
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

  async function setField(update: ProfessionFieldUpdate) {
    if (!nodes) return false;
    return Boolean(await app.runCommand({ cmd: 'SetProfessionField', uuid: nodes.uuid, update }));
  }
  async function commitText(field: 'nameFa' | 'nameEn' | 'workstationBlock' | 'workSound', value: string) {
    if (!nodes) return;
    const v = value.trim();
    if (v !== nodes[field]) await setField({ field, value: v } as ProfessionFieldUpdate);
  }
  async function commitKind(value: ProfessionKind) {
    if (nodes && value !== nodes.professionKind) await setField({ field: 'kind', value });
  }
  async function commitAmount(raw: string) {
    if (!nodes) return;
    const parsed = Math.round(Number(raw));
    if (!Number.isFinite(parsed)) return;
    amountDraft = parsed;
    if (parsed !== nodes.tradeSetAmount) await setField({ field: 'tradeSetAmount', value: parsed });
  }
  async function commitTrades(next: VillagerTradeOffer[]) {
    if (!nodes) return false;
    return setField({ field: 'trades', value: next.map((t) => ({ ...t })) });
  }
  async function updateTrade(index: number, key: keyof VillagerTradeOffer, raw: string) {
    if (!nodes) return;
    const next = nodes.trades.map((t) => ({ ...t }));
    const trade = next[index];
    if (!trade) return;
    if (key === 'wantsItem') trade.wantsItem = raw.trim();
    else if (key === 'givesItem') trade.givesItem = raw.trim();
    else if (key === 'additionalWantsItem') trade.additionalWantsItem = raw.trim();
    else if (key === 'id') trade.id = raw.trim();
    else if (key === 'pool') trade.pool = raw as TradePool;
    else if (key === 'reputationDiscount') {
      const v = Number(raw);
      if (!Number.isFinite(v) || trade.reputationDiscount === v) return;
      trade.reputationDiscount = v;
    } else if (key === 'wantsCount') {
      const v = Math.round(Number(raw));
      if (!Number.isFinite(v) || trade.wantsCount === v) return;
      trade.wantsCount = v;
    } else if (key === 'additionalWantsCount') {
      const v = Math.round(Number(raw));
      if (!Number.isFinite(v) || trade.additionalWantsCount === v) return;
      trade.additionalWantsCount = v;
    } else if (key === 'givesCount') {
      const v = Math.round(Number(raw));
      if (!Number.isFinite(v) || trade.givesCount === v) return;
      trade.givesCount = v;
    } else if (key === 'maxUses') {
      const v = Math.round(Number(raw));
      if (!Number.isFinite(v) || trade.maxUses === v) return;
      trade.maxUses = v;
    } else if (key === 'xp') {
      const v = Math.round(Number(raw));
      if (!Number.isFinite(v) || trade.xp === v) return;
      trade.xp = v;
    }
    await commitTrades(next);
  }
  async function addTrade() {
    if (!nodes) return;
    const used = new Set(nodes.trades.map((t) => t.id));
    let n = nodes.trades.length + 1;
    let id = `trade_${n}`;
    while (used.has(id)) {
      n += 1;
      id = `trade_${n}`;
    }
    const isTrader = nodes.professionKind === 'wandering_trader';
    const pool = isTrader ? 'wandering_common' : 'level1';
    const next: VillagerTradeOffer[] = [
      ...nodes.trades.map((t) => ({ ...t })),
      {
        id,
        pool,
        wantsItem: 'minecraft:emerald',
        wantsCount: 1,
        additionalWantsItem: '',
        additionalWantsCount: 1,
        givesItem: isTrader ? 'minecraft:oak_sapling' : 'minecraft:bread',
        givesCount: isTrader ? 1 : 2,
        maxUses: isTrader ? 6 : 12,
        xp: isTrader ? 0 : 2,
        reputationDiscount: 0.05
      }
    ];
    await commitTrades(next);
  }
  async function removeTrade(index: number) {
    if (!nodes) return;
    await commitTrades(nodes.trades.filter((_, i) => i !== index));
  }

  async function createProfession() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:profession`;
    const outcome = await app.runCommand({
      cmd: 'CreateProfession',
      id,
      nameFa: newFa.trim() || 'شغل تازه',
      nameEn: newEn.trim() || 'New Profession',
      kind: newKind,
      workstationBlock: newKind === 'villager' ? newWorkstation.trim() || blocks[0]?.id || '' : ''
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن شغل نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'professions');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function duplicateProfession() {
    if (!nodes) return;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const base = nodes.id.split(':')[1] ?? 'profession';
    const outcome = await app.runCommand({
      cmd: 'CreateProfession',
      id: `${modId}:${base}_copy`,
      nameFa: `${nodes.nameFa} کپی`,
      nameEn: `${nodes.nameEn} Copy`,
      kind: nodes.professionKind,
      workstationBlock: nodes.professionKind === 'villager' ? nodes.workstationBlock : ''
    });
    if (!outcome) {
      app.notify('error', app.errorField?.message ?? 'ساختن کپی انجام نشد.');
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) {
      if (nodes.workSound) {
        await app.runCommand({
          cmd: 'SetProfessionField',
          uuid,
          update: { field: 'workSound', value: nodes.workSound }
        });
      }
      await app.runCommand({
        cmd: 'SetProfessionField',
        uuid,
        update: { field: 'tradeSetAmount', value: nodes.tradeSetAmount }
      });
      await app.runCommand({
        cmd: 'SetProfessionField',
        uuid,
        update: { field: 'trades', value: nodes.trades.map((t) => ({ ...t })) }
      });
      app.select(uuid, 'professions');
      app.notify('info', 'کپی شغل ساخته شد؛ قابل برگشت با Ctrl+Z.');
    }
  }

  async function removeProfession() {
    if (!nodes) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: nodes.uuid });
    if (outcome) {
      app.notify('info', 'شغل حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = professions.find((p) => p.uuid !== nodes.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const pathPart = $derived(nodes ? nodes.id.split(':')[1] ?? nodes.id : 'profession');
  const fileTradePath = $derived(pathPart.replace(/\//g, '/'));
  const firstVillager = $derived(nodes?.professionKind !== 'wandering_trader');
</script>

<div class="panel-body" data-testid="profession-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="profession" size={18} /></span>
      <div class="grow">
        <h3>شغل‌ها، ایستگاه کار و معامله‌ها</h3>
        <p class="hint">
          شغل روستایی با یه بلوک ایستگاه کار به روستایی‌ها وصل می‌شه؛ هر سطح معامله‌های خودش رو داره و سطح‌های بعدی وقتی
          باز می‌شن که روستایی با معامله‌کردن تجربه بگیره. معامله‌های مسافر دوره‌گرد هم به استخرهای خودشون اضافه می‌شن.
        </p>
      </div>
      <button class="btn primary small" onclick={() => (creating = !creating)} data-testid="profession-new">
        <Icon name="plus" size={13} /> شغل تازه
      </button>
    </div>
    {#if creating}
      <div class="create-card">
        <div class="grid2">
          <label>اسم فارسی <input bind:value={newFa} placeholder="سازندهٔ اخگر" data-testid="profession-new-fa" /></label>
          <label>اسم انگلیسی <input bind:value={newEn} placeholder="Ember Smith" data-testid="profession-new-en" /></label>
          <label>شناسه <input class="ltr mono" bind:value={newId} placeholder={`${modId}:ember_smith`} data-testid="profession-new-id" /></label>
          <label>نوع
            <select bind:value={newKind} data-testid="profession-new-kind">
              {#each KINDS as k (k.id)}<option value={k.id}>{k.label}</option>{/each}
            </select>
          </label>
          {#if newKind === 'villager'}
            <label>بلوک ایستگاه کار
              <select bind:value={newWorkstation} data-testid="profession-new-workstation">
                {#each blocks as b (b.uuid)}<option value={b.id}>{b.nameFa || b.nameEn || b.id}</option>{/each}
              </select>
            </label>
          {/if}
        </div>
        {#each KINDS as k (k.id)}
          {#if k.id === newKind}<p class="hint">{k.hint}</p>{/if}
        {/each}
        {#if createError}<div class="error-line" data-testid="profession-create-error"><Icon name="warning" size={12} /> {createError}</div>{/if}
        <div class="row">
          <button class="btn primary small" onclick={createProfession} data-testid="profession-create">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}
  </section>

  {#if nodes}
    <section class="card" data-testid="profession-info">
      <div class="row between">
        <div class="row">
          <span class="ico small-ico"><Icon name="profession" size={15} /></span>
          <div>
            <b>{nodes.nameFa || nodes.nameEn || nodes.id}</b>
            <div class="ltr mono faint small">{nodes.id}</div>
          </div>
        </div>
        <div class="row">
          <button class="btn ghost small" onclick={duplicateProfession} data-testid="profession-duplicate">
            <Icon name="folder" size={12} /> کپی
          </button>
          <button class="btn ghost danger small" onclick={removeProfession} data-testid="profession-delete">
            <Icon name="trash" size={12} /> حذف
          </button>
        </div>
      </div>
      {#if preview}
        <div class="preview-card" data-testid="profession-preview">
          <div class="row">
            <PixelSwatch pixels={preview.emblemPixels} size={16} display={48} radius={10} label="نشان شغل" />
            <div class="grow">
              <span class="pill accent">{preview.kindLabelFa}</span>
              <p class="sentence" data-testid="profession-workstation-note">{preview.workstationNoteFa}</p>
            </div>
          </div>
          <div class="pills">
            <span class="pill">ایستگاه کار: {preview.workstationLabelFa}</span>
            <span class="pill">هر سطح تا {fa(preview.tradeSetAmount)} معامله</span>
            <span class="pill">{fa(preview.totalTrades)} معامله</span>
          </div>
          <div class="level-grid" data-testid="profession-levels">
            {#each preview.levelCounts as level (level.level)}
              <div class="level-chip" class:has={level.hasTrades}>
                <strong>{level.labelFa}</strong>
                <span>{fa(level.count)} معامله</span>
                <small>{level.hasTrades ? `نمایش ${fa(level.amount)} از ${fa(level.count)}` : 'خالی'}</small>
              </div>
            {/each}
          </div>
          <div class="trade-preview" data-testid="profession-trade-list">
            {#each preview.trades as trade (trade.id)}
              <div class="trade-row" data-testid="profession-trade-preview">
                <span class="pill pool">{trade.poolLabelFa}</span>
                <span class="trade-line ltr mono">{trade.lineFa}</span>
                <span class="pill">حداکثر {fa(trade.maxUses)} بار</span>
                <span class="pill">{fa(trade.xp)} تجربه</span>
                <span class="pill">{trade.discountLabelFa}</span>
              </div>
            {/each}
          </div>
          {#each preview.limitsFa as limit}
            <p class="hint">• {limit}</p>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card">
      <div class="section-title">تنظیم شغل «{nodes.nameFa || nodes.nameEn || nodes.id}»</div>
      <div class="grid2">
        <label>اسم فارسی
          <input bind:value={nameFaDraft} onchange={() => commitText('nameFa', nameFaDraft)} data-testid="profession-name-fa" />
          {#each issuesFor('nameFa') as issue}<span class="field-error">{issue.messageFa}</span>{/each}
        </label>
        <label>اسم انگلیسی
          <input bind:value={nameEnDraft} onchange={() => commitText('nameEn', nameEnDraft)} data-testid="profession-name-en" />
        </label>
        <label>نوع شغل
          <select value={nodes.professionKind} onchange={(e) => commitKind(e.currentTarget.value as ProfessionKind)} data-testid="profession-kind">
            {#each KINDS as k (k.id)}<option value={k.id}>{k.label}</option>{/each}
          </select>
        </label>
        {#if firstVillager}
          <label>بلوک ایستگاه کار
            <select value={nodes.workstationBlock} onchange={(e) => commitText('workstationBlock', e.currentTarget.value)} data-testid="profession-workstation">
              <option value="">— انتخاب کن —</option>
              {#each blocks as b (b.uuid)}<option value={b.id}>{b.nameFa || b.nameEn || b.id} ({b.id})</option>{/each}
            </select>
            {#each issuesFor('workstationBlock') as issue}<span class="field-error" data-testid="profession-workstation-error">{issue.messageFa}</span>{/each}
          </label>
          <label>صدای کار
            <select value={nodes.workSound} onchange={(e) => commitText('workSound', e.currentTarget.value)} data-testid="profession-work-sound">
              {#each WORK_SOUNDS as s (s.id)}<option value={s.id}>{s.label} — {s.id}</option>{/each}
            </select>
            {#each issuesFor('workSound') as issue}<span class="field-error" data-testid="profession-work-sound-error">{issue.messageFa}</span>{/each}
          </label>
        {/if}
        <label>تعداد معامله‌های هر سطح (۱ تا ۱۰)
          <input type="number" min="1" max="10" value={amountDraft}
            onchange={(e) => commitAmount(e.currentTarget.value)} data-testid="profession-amount" />
          {#each issuesFor('tradeSetAmount') as issue}<span class="field-error" data-testid="profession-amount-error">{issue.messageFa}</span>{/each}
        </label>
      </div>
      {#if firstVillager}
        <p class="hint">
          اتصال ایستگاه کار: وقتی این بلوک رو در دنیا بذاری، روستایی بی‌کارِ نزدیک اون رو به‌عنوان محل کار پیدا می‌کنه و
          شغل «{nodes.nameFa || nodes.nameEn}» رو برمی‌داره. اگر بلوک رو بر داری، شغلش رو هم از دست می‌ده.
        </p>
      {:else}
        <p class="hint">مسافر دوره‌گرد ایستگاه کار نمی‌خواد؛ معامله‌هاش توی استخر معمولی/کمیاب/خرید به‌صورت تصادفی انتخاب می‌شن.</p>
      {/if}
    </section>

    <section class="card" data-testid="profession-trades">
      <div class="row between">
        <div class="section-title">معامله‌ها ({fa(nodes.trades.length)})</div>
        <button class="btn small" onclick={addTrade} data-testid="profession-add-trade">
          <Icon name="plus" size={12} /> معاملهٔ تازه
        </button>
      </div>
      {#each issuesFor('trades') as issue}
        <div class="error-line"><Icon name="warning" size={12} /> {issue.messageFa}</div>
      {/each}
      {#each nodes.trades as trade, i (trade.id + ':' + i)}
        <div class="trade-edit" data-testid={`profession-trade-${i}`}>
          <div class="row between">
            <span class="pill pool">{POOL_LABELS[trade.pool]}</span>
            <button class="btn ghost danger small" onclick={() => removeTrade(i)} data-testid={`profession-trade-${i}-remove`}>
              <Icon name="trash" size={11} /> حذف
            </button>
          </div>
          <div class="grid3">
            <label>شناسهٔ معامله
              <input class="ltr mono" value={trade.id}
                onchange={(e) => updateTrade(i, 'id', e.currentTarget.value)} data-testid={`profession-trade-${i}-id`} />
              {#each issuesFor(`trades[${i}].id`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>استخر
              <select value={trade.pool}
                onchange={(e) => updateTrade(i, 'pool', e.currentTarget.value)} data-testid={`profession-trade-${i}-pool`}>
                {#each pools as pool (pool)}<option value={pool}>{POOL_LABELS[pool]}</option>{/each}
              </select>
              {#each issuesFor(`trades[${i}].pool`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>حداکثر استفاده (۱ تا ۶۴)
              <input type="number" min="1" max="64" value={trade.maxUses}
                onchange={(e) => updateTrade(i, 'maxUses', e.currentTarget.value)} data-testid={`profession-trade-${i}-uses`} />
              {#each issuesFor(`trades[${i}].maxUses`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>بازیکن چه بده (شناسه)
              <input class="ltr mono" value={trade.wantsItem}
                onchange={(e) => updateTrade(i, 'wantsItem', e.currentTarget.value)} data-testid={`profession-trade-${i}-wants`} />
              {#each issuesFor(`trades[${i}].wantsItem`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>تعداد ورودی (۱ تا ۶۴)
              <input type="number" min="1" max="64" value={trade.wantsCount}
                onchange={(e) => updateTrade(i, 'wantsCount', e.currentTarget.value)} data-testid={`profession-trade-${i}-wants-count`} />
              {#each issuesFor(`trades[${i}].wantsCount`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>آیتم کمکی (اختیاری)
              <input class="ltr mono" value={trade.additionalWantsItem}
                onchange={(e) => updateTrade(i, 'additionalWantsItem', e.currentTarget.value)} data-testid={`profession-trade-${i}-extra`} />
              {#each issuesFor(`trades[${i}].additionalWantsItem`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>تعداد آیتم کمکی
              <input type="number" min="1" max="64" value={trade.additionalWantsCount}
                onchange={(e) => updateTrade(i, 'additionalWantsCount', e.currentTarget.value)} data-testid={`profession-trade-${i}-extra-count`} />
              {#each issuesFor(`trades[${i}].additionalWantsCount`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>معامله چه بده (شناسه)
              <input class="ltr mono" value={trade.givesItem}
                onchange={(e) => updateTrade(i, 'givesItem', e.currentTarget.value)} data-testid={`profession-trade-${i}-gives`} />
              {#each issuesFor(`trades[${i}].givesItem`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>تعداد خروجی (۱ تا ۶۴)
              <input type="number" min="1" max="64" value={trade.givesCount}
                onchange={(e) => updateTrade(i, 'givesCount', e.currentTarget.value)} data-testid={`profession-trade-${i}-gives-count`} />
              {#each issuesFor(`trades[${i}].givesCount`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>تجربه (۰ تا ۱۰۰۰)
              <input type="number" min="0" max="1000" value={trade.xp}
                onchange={(e) => updateTrade(i, 'xp', e.currentTarget.value)} data-testid={`profession-trade-${i}-xp`} />
              {#each issuesFor(`trades[${i}].xp`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
            <label>تخفیف اعتبار (۰ تا ۱)
              <input type="number" min="0" max="1" step="0.01" value={trade.reputationDiscount}
                onchange={(e) => updateTrade(i, 'reputationDiscount', e.currentTarget.value)} data-testid={`profession-trade-${i}-discount`} />
              {#each issuesFor(`trades[${i}].reputationDiscount`) as issue}<span class="field-error">{issue.messageFa}</span>{/each}
            </label>
          </div>
        </div>
      {/each}
      {#if issues.length}
        <div class="issues" data-testid="profession-issues">
          {#each issues as issue (issue.code + issue.field + issue.messageFa)}
            <div class:err={issue.severity === 'error'} class="issue-line">
              <Icon name="warning" size={11} /> {issue.messageFa}
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card" data-testid="profession-files">
      <div class="section-title">فایل‌های خروجی این شغل</div>
      <div class="file-list ltr mono">
        <span>src/main/java/com/blockia/{modId}/registry/ModProfessions.java</span>
        <span>data/{modId}/villager_trade/{fileTradePath}/…json</span>
        <span>data/{modId}/trade_set/{fileTradePath}/level_*.json</span>
        <span>data/{modId}/tags/villager_trade/{fileTradePath}/level_*.json</span>
        <span>data/minecraft/tags/point_of_interest_type/acquirable_job_site.json</span>
      </div>
    </section>
  {:else}
    <section class="card"><p class="hint">هنوز شغلی نساختی؛ از دکمهٔ «شغل تازه» یکی بساز.</p></section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(110,224,200,0.16); color: #8ce8d6; flex: 0 0 auto; }
  .ico.small-ico { width: 28px; height: 28px; border-radius: 8px; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .small { font-size: 10.5px; }
  .row { display: flex; align-items: center; gap: 7px; }
  .row.between { justify-content: space-between; }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10.5px; white-space: nowrap; }
  .pill.accent { border-color: rgba(110,224,200,0.45); color: #9df0e0; }
  .pill.pool { border-color: rgba(255,186,108,0.38); color: #ffc98a; }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
  .grid3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 7px; }
  label { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--muted); }
  input, select, textarea { padding: 6px 8px; border-radius: 9px; border: 1px solid var(--border); background: rgba(0,0,0,0.25); color: var(--text); font-size: 11.5px; font-family: inherit; min-width: 0; }
  .create-card { display: flex; flex-direction: column; gap: 8px; padding: 9px; border-radius: 11px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.03); }
  .preview-card { display: flex; flex-direction: column; gap: 8px; padding: 9px; border-radius: 11px; border: 1px solid rgba(110,224,200,0.22); background: rgba(110,224,200,0.05); }
  .sentence { margin: 3px 0 0; font-size: 11px; line-height: 1.75; }
  .level-grid { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 5px; }
  .level-chip { display: flex; flex-direction: column; gap: 2px; padding: 6px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.18); font-size: 9.5px; color: var(--muted); }
  .level-chip strong { font-size: 10px; color: var(--text); }
  .level-chip.has { border-color: rgba(110,224,200,0.35); }
  .trade-preview { display: flex; flex-direction: column; gap: 5px; }
  .trade-row { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 9px; background: rgba(0,0,0,0.2); }
  .trade-line { font-size: 10px; direction: ltr; }
  .trade-edit { display: flex; flex-direction: column; gap: 7px; padding: 8px; border-radius: 11px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.025); }
  .field-error { font-size: 10px; color: #ffb0b0; line-height: 1.6; }
  .error-line { display: flex; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0b0; font-size: 10.5px; }
  .issues { display: flex; flex-direction: column; gap: 4px; }
  .issue-line { display: flex; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,198,109,0.28); background: rgba(255,198,109,0.06); color: #ffc66d; font-size: 10.5px; line-height: 1.6; }
  .issue-line.err { border-color: rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0b0; }
  .file-list { display: flex; flex-direction: column; gap: 3px; font-size: 9px; color: var(--muted); direction: ltr; text-align: left; overflow-wrap: anywhere; }
  .btn.ghost { background: transparent; }
  .btn.ghost.danger { color: #ffb0b0; border-color: rgba(255,110,110,0.35); }
  .section-title { font-size: 12px; font-weight: 700; }
  @media (max-width: 1100px) { .grid2, .grid3 { grid-template-columns: 1fr; } .level-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
</style>
