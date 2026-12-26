<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type {
    LootContext,
    LootEntry,
    LootPool,
    LootSimResponse,
    LootTableNode,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';

  const CONTEXTS: { id: LootContext; label: string; hint: string }[] = [
    { id: 'block', label: 'بلوک', hint: 'وقتی بلوک شکسته می‌شه (با ابزار درست) چی بریزه.' },
    { id: 'mob', label: 'موجود', hint: 'وقتی موجود شکست می‌خوره چی بریزه.' },
    { id: 'chest', label: 'صندوق', hint: 'وقتی صندوق باز می‌شه چی داخلش باشه.' },
    { id: 'fishing', label: 'ماهی‌گیری', hint: 'وقتی با قلاب ماهی می‌گیری چی بیاد.' }
  ];

  const VANILLA_ITEMS = [
    'minecraft:coal',
    'minecraft:iron_ingot',
    'minecraft:gold_ingot',
    'minecraft:diamond',
    'minecraft:emerald',
    'minecraft:stick',
    'minecraft:bone',
    'minecraft:string',
    'minecraft:leather',
    'minecraft:bowl',
    'minecraft:apple',
    'minecraft:bread'
  ];

  let rawDraft = $state('');
  let rawError = $state<string | null>(null);
  let simSeed = $state(42);
  let simResult = $state<LootSimResponse | null>(null);
  let simBusy = $state(false);
  let confirmDelete = $state(false);

  const tables = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'loot_table' }> => n.kind === 'loot_table')
  );

  const table = $derived.by<LootTableNode | null>(() => {
    if (!app.snapshot) return null;
    const sel = app.selectedNode();
    if (sel && sel.kind === 'loot_table') return sel;
    return tables[0] ?? null;
  });

  const itemOptions = $derived.by<string[]>(() => {
    const out: string[] = [];
    for (const n of app.sortedNodes()) {
      if (n.kind === 'item' || n.kind === 'block') out.push(n.id);
    }
    for (const v of VANILLA_ITEMS) if (!out.includes(v)) out.push(v);
    if (table && table.pools.some((p) => p.entries.some((e) => !out.includes(e.item)))) {
      for (const p of table.pools) for (const e of p.entries) if (!out.includes(e.item)) out.push(e.item);
    }
    return out;
  });

  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!table || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === table.uuid);
  });

  const contextHint = $derived(
    CONTEXTS.find((c) => c.id === table?.context)?.hint ?? ''
  );

  $effect(() => {
    const uuid = table?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    if (!table || !app.snapshot) return;
    untrack(() => {
      rawDraft = app.snapshot?.lootJson?.[table.uuid] ?? '';
      rawError = null;
    });
  });

  $effect(() => {
    const uuid = table?.uuid;
    if (uuid !== lastSimUuid) {
      simResult = null;
      lastSimUuid = uuid ?? null;
    }
  });
  let lastSimUuid: string | null = null;

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 1 });
  }

  function fieldErrors(field: string): string[] {
    const out = issues.filter((i) => i.field === field && i.severity === 'error').map((i) => i.messageFa);
    const local = app.errorField;
    if (local && local.message && local.field === field && !out.includes(local.message)) out.push(local.message);
    return out;
  }

  function poolSum(pool: LootPool): number {
    return pool.entries.reduce((s, e) => s + e.weight, 0);
  }

  function chance(pool: LootPool, entry: LootEntry): number {
    const sum = poolSum(pool);
    return sum > 0 ? (entry.weight / sum) * 100 : 0;
  }

  async function createTable() {
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const count = tables.length + 1;
    const outcome = await app.runCommand({
      cmd: 'CreateLootTable',
      id: `${modId}:loot_table_${count}`,
      nameFa: `جدول لوت ${count}`,
      nameEn: `Loot Table ${count}`,
      context: 'block'
    });
    if (outcome?.createdNodes?.[0]) {
      app.select(outcome.createdNodes[0]);
      app.open('loot');
    }
  }

  function clonePools(): LootPool[] {
    return table ? (JSON.parse(JSON.stringify(table.pools)) as LootPool[]) : [];
  }

  async function savePools(pools: LootPool[]) {
    if (!table) return;
    await app.runCommand({ cmd: 'SetLootField', uuid: table.uuid, update: { field: 'pools', value: pools } });
  }

  async function addEntry() {
    if (!table) return;
    const item = itemOptions[0] ?? 'minecraft:iron_ingot';
    await app.runCommand({
      cmd: 'AddLootEntry',
      tableUuid: table.uuid,
      item,
      weight: 1,
      min: 1,
      max: 1,
      fortuneBonus: false,
      silkTouch: false,
      killedByPlayer: false,
      poolIndex: 0
    });
  }

  async function patchEntry(pi: number, ei: number, patch: Partial<LootEntry>) {
    const pools = clonePools();
    const entry = pools[pi]?.entries[ei];
    if (!entry) return;
    Object.assign(entry, patch);
    await savePools(pools);
  }

  async function removeEntry(pi: number, ei: number) {
    const pools = clonePools();
    pools[pi]?.entries.splice(ei, 1);
    await savePools(pools);
  }

  function readInt(e: Event, fallback: number): number {
    const n = Number((e.currentTarget as HTMLInputElement).value);
    return Number.isFinite(n) ? Math.round(n) : fallback;
  }

  async function commitNameFa(e: Event) {
    if (!table) return;
    const v = (e.currentTarget as HTMLInputElement).value.trim();
    if (v !== table.nameFa) await app.runCommand({ cmd: 'SetLootField', uuid: table.uuid, update: { field: 'nameFa', value: v } });
  }

  async function commitNameEn(e: Event) {
    if (!table) return;
    const v = (e.currentTarget as HTMLInputElement).value.trim();
    if (v !== table.nameEn) await app.runCommand({ cmd: 'SetLootField', uuid: table.uuid, update: { field: 'nameEn', value: v } });
  }

  async function commitContext(e: Event) {
    if (!table) return;
    const v = (e.currentTarget as HTMLSelectElement).value as LootContext;
    if (v !== table.context) await app.runCommand({ cmd: 'SetLootField', uuid: table.uuid, update: { field: 'context', value: v } });
  }

  async function applyRaw() {
    if (!table) return;
    rawError = null;
    app.clearErrorField('rawJson');
    const outcome = await app.runCommand({ cmd: 'SetLootRawJson', uuid: table.uuid, json: rawDraft });
    if (!outcome) {
      rawError = app.errorField?.message ?? 'JSON لوت اعمال نشد.';
      return;
    }
    app.notify('ok', 'JSON لوت خونده شد و کارت‌ها به‌روز شدن.');
  }

  async function simulate() {
    if (!table) return;
    simBusy = true;
    try {
      const res = await api.simulateLoot({ uuid: table.uuid, seed: Number(simSeed) || 42 });
      simResult = res;
      if (!res.ok) app.notify('error', res.messageFa);
    } catch (err) {
      app.notify('error', 'شبیه‌سازی لوت انجام نشد.', String(err));
    } finally {
      simBusy = false;
    }
  }

  async function deleteTable() {
    if (!table) return;
    if (!confirmDelete) {
      confirmDelete = true;
      return;
    }
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: table.uuid });
    confirmDelete = false;
    if (outcome) app.open('objects');
  }

  function itemLabel(id: string): string {
    if (!app.snapshot) return id;
    const node = Object.values(app.snapshot.project.nodes).find(
      (n) => (n.kind === 'item' || n.kind === 'block') && n.id === id
    );
    if (node && (node.kind === 'item' || node.kind === 'block')) {
      return `${node.nameFa || node.nameEn || id}`;
    }
    return id.replace('minecraft:', '');
  }
</script>

<div class="loot-panel" data-testid="loot-section">
  <div class="row wrap loot-top">
    <button class="btn small primary" onclick={createTable} disabled={app.busy} data-testid="loot-create">
      <Icon name="plus" size={13} /> جدول لوت تازه
    </button>
    {#if tables.length > 1}
      <select
        class="select grow"
        value={table?.uuid ?? ''}
        onchange={(e) => app.select((e.currentTarget as HTMLSelectElement).value)}
        aria-label="انتخاب جدول لوت"
      >
        {#each tables as t (t.uuid)}
          <option value={t.uuid}>{t.nameFa || t.nameEn || t.id}</option>
        {/each}
      </select>
    {/if}
  </div>

  {#if !table}
    <div class="empty">
      <div class="empty-art"><Icon name="loot" size={38} /></div>
      <h3>هنوز جدول لوتی نداری</h3>
      <p>یه جدول تازه بساز؛ بعدش ورودی‌ها، وزن و شانس هر کدوم رو با درصد می‌بینی.</p>
    </div>
  {:else}
    <div class="loot-head">
      <div class="row">
        <span class="l-ico"><Icon name="loot" size={15} /></span>
        <div class="grow">
          <div class="ltr mono faint tiny">{table.id}</div>
          <div class="faint tiny">نوع: {CONTEXTS.find((c) => c.id === table.context)?.label}</div>
        </div>
      </div>
      <button class="icon-btn" class:danger={confirmDelete} onclick={deleteTable} title="حذف جدول لوت" aria-label="حذف جدول لوت" data-testid="loot-delete">
        <Icon name="trash" size={14} />
      </button>
    </div>
    {#if confirmDelete}
      <div class="confirm-line">
        <span>مطمئنی؟ این جدول لوت حذف می‌شه (با Ctrl+Z برمی‌گرده).</span>
        <button class="btn small danger" onclick={deleteTable} data-testid="loot-delete-confirm">آره، حذف کن</button>
        <button class="btn small" onclick={() => (confirmDelete = false)}>نه</button>
      </div>
    {/if}

    <div class="two-col">
      <div class="field">
        <label for="loot-name-fa">اسم فارسی</label>
        <input id="loot-name-fa" class="input" value={table.nameFa} onchange={commitNameFa} data-testid="loot-name-fa" />
      </div>
      <div class="field">
        <label for="loot-name-en">اسم انگلیسی</label>
        <input id="loot-name-en" class="input ltr" value={table.nameEn} onchange={commitNameEn} data-testid="loot-name-en" />
      </div>
    </div>

    <div class="field">
      <label for="loot-context">این لوت کِی استفاده می‌شه؟</label>
      <select id="loot-context" class="select" value={table.context} onchange={commitContext} data-testid="loot-context">
        {#each CONTEXTS as c (c.id)}
          <option value={c.id}>{c.label}</option>
        {/each}
      </select>
      <span class="hint">{contextHint}</span>
    </div>

    <div class="section-row">
      <div>
        <div class="section-title">کارت‌های شانس لوت</div>
        <span class="hint">وزن‌ها نسبی‌ان؛ درصد هر ورودی از مجموع وزن‌های همون استخر حساب می‌شه.</span>
      </div>
      <button class="btn small primary" onclick={addEntry} disabled={app.busy} data-testid="loot-add-entry">
        <Icon name="plus" size={13} /> ورودی
      </button>
    </div>

    {#each table.pools as pool, pi (pi)}
      <div class="pool-card">
        <div class="pool-head">
          <span class="pill accent" data-testid="loot-total-weight">
            مجموع وزن: {fa(poolSum(pool))}
          </span>
          <span class="faint tiny">
            قرعه {fa(pool.rollsMin)} {pool.rollsMax !== pool.rollsMin ? `تا ${fa(pool.rollsMax)}` : ''} بار
          </span>
        </div>
        {#if pool.entries.length === 0}
          <div class="no-entry">
            <Icon name="info" size={13} /> هنوز ورودی‌ای نداره؛ با دکمهٔ «ورودی» یکی اضافه کن.
          </div>
        {/if}
        {#each pool.entries as entry, ei (ei)}
          {@const pct = chance(pool, entry)}
          <div class="entry-card" data-testid={`loot-entry-${ei}`}>
            <div class="entry-top">
              <span class="entry-badge">{fa(pct)}٪</span>
              <div class="grow">
                <select
                  class="select ltr mono"
                  value={entry.item}
                  onchange={(e) => patchEntry(pi, ei, { item: (e.currentTarget as HTMLSelectElement).value })}
                  data-testid={`loot-entry-item-${ei}`}
                  aria-label="آیتم ورودی"
                >
                  {#each itemOptions as id (id)}
                    <option value={id}>{id} — {itemLabel(id)}</option>
                  {/each}
                </select>
              </div>
              <button class="icon-btn" onclick={() => removeEntry(pi, ei)} title="حذف ورودی" aria-label="حذف ورودی" data-testid={`loot-remove-entry-${ei}`}>
                <Icon name="trash" size={13} />
              </button>
            </div>
            <div class="chance-bar">
              <span style:width={`${Math.min(100, pct)}%`}></span>
            </div>
            {#if poolSum(pool) > 0}
              <div class="chance-caption">شانس این ورودی از این استخر: {fa(pct)}٪</div>
            {/if}
            <div class="entry-grid">
              <div class="field" class:has-error={fieldErrors(`pools[${pi}].entries[${ei}].weight`).length > 0}>
                <label>وزن</label>
                <input
                  class="input ltr"
                  type="number"
                  min="1"
                  max="1000"
                  value={entry.weight}
                  onchange={(e) => patchEntry(pi, ei, { weight: readInt(e, entry.weight) })}
                  data-testid={`loot-weight-${ei}`}
                  data-field={`pools[${pi}].entries[${ei}].weight`}
                />
              </div>
              <div class="field">
                <label>کمینه</label>
                <input
                  class="input ltr"
                  type="number"
                  min="0"
                  max="64"
                  value={entry.min}
                  onchange={(e) => patchEntry(pi, ei, { min: readInt(e, entry.min) })}
                  data-testid={`loot-min-${ei}`}
                  data-field={`pools[${pi}].entries[${ei}].min`}
                />
              </div>
              <div class="field">
                <label>بیشینه</label>
                <input
                  class="input ltr"
                  type="number"
                  min="0"
                  max="64"
                  value={entry.max}
                  onchange={(e) => patchEntry(pi, ei, { max: readInt(e, entry.max) })}
                  data-testid={`loot-max-${ei}`}
                  data-field={`pools[${pi}].entries[${ei}].max`}
                />
              </div>
            </div>
            {#each fieldErrors(`pools[${pi}].entries[${ei}].weight`).concat(fieldErrors(`pools[${pi}].entries[${ei}].min`)) as err}
              <div class="field-error"><Icon name="warning" size={12} /> {err}</div>
            {/each}
            <div class="entry-flags">
              <label class="flag">
                <input type="checkbox" checked={entry.fortuneBonus} onchange={(e) => patchEntry(pi, ei, { fortuneBonus: (e.currentTarget as HTMLInputElement).checked })} data-testid={`loot-fortune-${ei}`} />
                فرچون اثر کنه
              </label>
              <label class="flag">
                <input type="checkbox" checked={entry.silkTouch} onchange={(e) => patchEntry(pi, ei, { silkTouch: (e.currentTarget as HTMLInputElement).checked })} data-testid={`loot-silk-${ei}`} />
                فقط با ابریشم
              </label>
              <label class="flag">
                <input type="checkbox" checked={entry.killedByPlayer} onchange={(e) => patchEntry(pi, ei, { killedByPlayer: (e.currentTarget as HTMLInputElement).checked })} data-testid={`loot-killed-${ei}`} />
                فقط با کشتن بازیکن
              </label>
            </div>
          </div>
        {/each}
      </div>
    {/each}

    <div class="sim-card">
      <div class="section-title">پیش‌نمایش قرعهٔ لوت</div>
      <span class="hint">یه دانه (seed) انتخاب کن و ببین با وزن‌های فعلی چی می‌ریزه؛ هر بار با همون دانه خروجی یکی می‌شه.</span>
      <div class="row sim-row">
        <input class="input ltr mono grow" type="number" bind:value={simSeed} data-testid="loot-sim-seed" aria-label="دانهٔ شبیه‌سازی" />
        <button class="btn primary small" onclick={simulate} disabled={simBusy} data-testid="loot-simulate">
          <Icon name="play" size={13} /> شبیه‌سازی کن
        </button>
      </div>
      {#if simResult?.ok}
        <div class="sim-result" data-testid="loot-sim-result">
          <div class="faint tiny">{simResult.messageFa}</div>
          <div class="sim-chances">
            {#each simResult.entries as e, i (e.item + i)}
              <div class="sim-chance-row">
                <span class="ltr mono tiny">{e.item}</span>
                <span class="chance-bar grow"><span style:width={`${Math.min(100, e.chancePercent)}%`}></span></span>
                <span class="tiny">{fa(e.chancePercent)}٪</span>
              </div>
            {/each}
          </div>
          <div class="sample-list" data-testid="loot-sample">
            {#if simResult.sample.length === 0}
              <span class="faint tiny">این قرعه چیزی نریخت (چون استخر خالیه).</span>
            {:else}
              {#each simResult.sample as drop, i (drop.item + i)}
                <span class="sample-chip">
                  <Icon name="cube" size={11} /> {itemLabel(drop.item)} × {fa(drop.count)}
                </span>
              {/each}
            {/if}
          </div>
        </div>
      {/if}
    </div>

    <div class="raw-card">
      <div class="section-title">JSON خام لوت <span class="faint">(رفت و برگشت با کارت‌ها)</span></div>
      <span class="hint">
        اگر JSON رو دستی عوض کنی و اعمالش کنی، اگه ساختهٔ همین فرمت باشه برمی‌گرده به کارت‌ها؛ وگرنه به فارسی می‌گیم کدوم بخش هنوز پشتیبانی نمی‌شه.
      </span>
      <textarea class="textarea ltr mono raw-area" rows="9" bind:value={rawDraft} data-testid="loot-raw-json" data-field="rawJson" spellcheck="false"></textarea>
      {#if rawError}
        <div class="field-error" data-testid="loot-raw-error"><Icon name="warning" size={12} /> {rawError}</div>
      {/if}
      {#each fieldErrors('rawJson') as err}
        {#if err !== rawError}
          <div class="field-error" data-testid="loot-raw-error"><Icon name="warning" size={12} /> {err}</div>
        {/if}
      {/each}
      <button class="btn small primary" onclick={applyRaw} disabled={app.busy} data-testid="loot-raw-apply">
        <Icon name="check" size={13} /> اعمال JSON
      </button>
    </div>

    {#if issues.length > 0}
      <div class="issue-box">
        {#each issues as issue (issue.code + issue.field)}
          <div class={issue.severity === 'error' ? 'field-error' : 'field-warn'}>
            <Icon name={issue.severity === 'error' ? 'warning' : 'info'} size={12} />
            <span><span class="ltr mono faint">{issue.field}</span> — {issue.messageFa}</span>
          </div>
        {/each}
      </div>
    {/if}
  {/if}
</div>

<style>
  .loot-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .loot-top .select {
    min-width: 0;
  }
  .loot-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .l-ico {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    color: #9ecbff;
    background: rgba(110, 170, 250, 0.15);
    border: 1px solid rgba(140, 190, 255, 0.3);
    flex: 0 0 auto;
  }
  .confirm-line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 120, 100, 0.35);
    background: rgba(255, 90, 70, 0.08);
    font-size: 10.5px;
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 7px;
  }
  .section-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .section-title {
    font-size: 11.5px;
    font-weight: 700;
    margin-top: 2px;
  }
  .loot-panel .field label {
    display: block;
    font-size: 10.5px;
    color: var(--muted);
    margin-bottom: 3px;
  }
  .pool-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 8px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .pool-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .no-entry {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 8px;
    border-radius: 8px;
    border: 1px dashed var(--border);
    color: var(--muted);
    font-size: 10.5px;
  }
  .entry-card {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 7px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.16);
  }
  .entry-top {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .entry-badge {
    min-width: 42px;
    text-align: center;
    padding: 2px 6px;
    border-radius: 99px;
    font-size: 10.5px;
    font-weight: 700;
    color: var(--accent);
    background: var(--accent-soft);
    border: 1px solid rgba(255, 180, 84, 0.32);
  }
  .chance-bar {
    display: block;
    height: 5px;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }
  .chance-bar span {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: linear-gradient(90deg, #ffb454, #ff802c);
    transition: width 0.25s var(--ease);
  }
  .chance-caption {
    font-size: 9.5px;
    color: var(--muted);
  }
  .entry-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 5px;
  }
  .entry-grid .input {
    padding: 4px;
    font-size: 10.5px;
    text-align: center;
  }
  .entry-flags {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 10px;
    font-size: 10px;
  }
  .flag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--text-soft);
    cursor: pointer;
  }
  .flag input {
    accent-color: var(--accent);
  }
  .sim-card,
  .raw-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 9px;
    border-radius: 11px;
    border: 1px solid rgba(140, 190, 255, 0.22);
    background: linear-gradient(180deg, rgba(100, 160, 240, 0.06), rgba(100, 160, 240, 0.01));
  }
  .sim-row {
    display: flex;
    gap: 6px;
  }
  .sim-result {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 7px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.18);
  }
  .sim-chances {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .sim-chance-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 70px 38px;
    align-items: center;
    gap: 5px;
  }
  .sample-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .sample-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: 99px;
    border: 1px solid rgba(102, 224, 176, 0.35);
    background: rgba(102, 224, 176, 0.08);
    color: var(--ok);
    font-size: 10px;
  }
  .raw-area {
    min-height: 150px;
    font-size: 10px;
    line-height: 1.5;
    direction: ltr;
  }
  .issue-box {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 120, 100, 0.25);
    background: rgba(255, 100, 80, 0.05);
    font-size: 10.5px;
  }
  .tiny {
    font-size: 9.5px;
  }
</style>
