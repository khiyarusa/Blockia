<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    ArmorFieldUpdate,
    ArmorSetNode,
    Node,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const PIECES = [
    { key: 'helmet', fa: 'کلاهخود', en: 'Helmet', hint: 'روی سر می‌شینه؛ دفاع معمولی‌اش ۲ تا ۳ است.' },
    { key: 'chestplate', fa: 'زرهٔ سینه', en: 'Chestplate', hint: 'بیشترین دفاع رو داره؛ تکهٔ اصلی زره‌ست.' },
    { key: 'leggings', fa: 'شلوار زره', en: 'Leggings', hint: 'پاها رو می‌پوشونه و از شلوار معمولی محافظت بیشتری داره.' },
    { key: 'boots', fa: 'چکمه', en: 'Boots', hint: 'پا رو از آسیب‌های کوچک نگه می‌داره.' }
  ] as const;

  const SOUNDS = [
    { id: 'item.armor.equip_leather', label: 'چرمی (نرم)' },
    { id: 'item.armor.equip_chain', label: 'زنجیری (جرینگ)' },
    { id: 'item.armor.equip_iron', label: 'آهنی (معمولی)' },
    { id: 'item.armor.equip_gold', label: 'طلایی (زنگ‌دار)' },
    { id: 'item.armor.equip_diamond', label: 'الماسی (براق)' },
    { id: 'item.armor.equip_netherite', label: 'نتریتی (سنگین)' },
    { id: 'item.armor.equip_copper', label: 'مسی' },
    { id: 'item.armor.equip_turtle', label: 'لاک‌پشتی' },
    { id: 'item.armor.equip_generic', label: 'عمومی' }
  ];

  const UV_LAYER_1 = [
    { piece: 'helmet', label: 'کلاهخود', x: 0, y: 0, w: 32, h: 16, color: '#ffb454' },
    { piece: 'chestplate', label: 'زرهٔ سینه', x: 16, y: 16, w: 40, h: 16, color: '#7fb2ff' },
    { piece: 'boots', label: 'چکمه', x: 0, y: 16, w: 16, h: 16, color: '#71e0b2' }
  ];
  const UV_LAYER_2 = [
    { piece: 'leggings', label: 'شلوار زره', x: 0, y: 16, w: 40, h: 16, color: '#ff8fa3' }
  ];

  let layer = $state<1 | 2>(1);
  let nameFa = $state('');
  let nameEn = $state('');
  let defenseDraft = $state<[number, number, number, number]>([2, 6, 5, 2]);
  let toughnessDraft = $state(0);
  let knockbackDraft = $state(0);
  let soundDraft = $state('item.armor.equip_iron');
  let trimDraft = $state('');
  let textureDrafts = $state<(string | null)[]>([null, null, null, null]);
  let layer1Draft = $state<string | null>(null);
  let layer2Draft = $state<string | null>(null);

  const armor = $derived.by<ArmorSetNode | null>(() => {
    if (!app.snapshot) return null;
    const selected = app.selectedNode();
    if (selected && selected.kind === 'armor_set') return selected;
    return app.snapshot.project.nodes
      ? (Object.values(app.snapshot.project.nodes).find(
          (n): n is Extract<Node, { kind: 'armor_set' }> => n.kind === 'armor_set'
        ) ?? null)
      : null;
  });

  const textures = $derived(
    app
      .sortedNodes()
      .filter((n): n is Extract<Node, { kind: 'texture' }> => n.kind === 'texture')
  );

  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!armor || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === armor.uuid);
  });

  function syncFromArmor(a: ArmorSetNode | null) {
    if (!a) return;
    untrack(() => {
      nameFa = a.nameFa;
      nameEn = a.nameEn;
      defenseDraft = [...a.defense] as [number, number, number, number];
      toughnessDraft = a.toughness;
      knockbackDraft = a.knockbackResistance;
      soundDraft = a.equipSound;
      trimDraft = a.trimNote;
      textureDrafts = [...a.textures];
      layer1Draft = a.layer1Ref;
      layer2Draft = a.layer2Ref;
    });
  }

  $effect(() => {
    const uuid = armor?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFromArmor(armor);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function errorsFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field && i.severity === 'error');
    const local = app.errorField;
    if (local && local.field === field && !out.some((i) => i.messageFa === local.message)) {
      return [
        ...out,
        {
          code: 'command.armor',
          severity: 'error',
          nodeUuid: armor?.uuid ?? null,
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

  function fieldErrorsAny(base: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === base && i.severity === 'error');
    const local = app.errorField;
    if (local && local.field === base && !out.some((i) => i.messageFa === local.message)) {
      out.push({
        code: 'command.armor',
        severity: 'error',
        nodeUuid: armor?.uuid ?? null,
        path: '',
        field: base,
        messageFa: local.message,
        technical: '',
        fix: null
      } as ValidationIssue);
    }
    return out;
  }

  async function setField(update: ArmorFieldUpdate) {
    if (!armor) return;
    await app.runCommand({ cmd: 'SetArmorField', uuid: armor.uuid, update });
  }

  async function commitNameFa() {
    if (!armor) return;
    const v = nameFa.trim();
    if (v !== armor.nameFa) await setField({ field: 'nameFa', value: v });
  }

  async function commitNameEn() {
    if (!armor) return;
    const v = nameEn.trim();
    if (v !== armor.nameEn) await setField({ field: 'nameEn', value: v });
  }

  async function commitDefensePiece(index: number, e: Event) {
    if (!armor) return;
    const raw = Math.round(Number((e.currentTarget as HTMLInputElement).value));
    const v = Number.isFinite(raw) ? raw : defenseDraft[index];
    const next = [...defenseDraft] as [number, number, number, number];
    next[index] = v;
    defenseDraft = next;
    if (v !== armor.defense[index]) await setField({ field: 'defense', value: next });
  }

  async function commitToughness(e: Event) {
    if (!armor) return;
    const raw = Number((e.currentTarget as HTMLInputElement).value);
    const v = Number.isFinite(raw) ? raw : toughnessDraft;
    toughnessDraft = v;
    if (v !== armor.toughness) await setField({ field: 'toughness', value: v });
  }

  async function commitKnockback(e: Event) {
    if (!armor) return;
    const raw = Number((e.currentTarget as HTMLInputElement).value);
    const v = Number.isFinite(raw) ? raw : knockbackDraft;
    knockbackDraft = v;
    if (v !== armor.knockbackResistance) await setField({ field: 'knockbackResistance', value: v });
  }

  async function commitSound(e: Event) {
    if (!armor) return;
    const v = (e.currentTarget as HTMLSelectElement).value;
    soundDraft = v;
    if (v !== armor.equipSound) await setField({ field: 'equipSound', value: v });
  }

  async function commitTrim() {
    if (!armor) return;
    const v = trimDraft.trim();
    if (v !== armor.trimNote) await setField({ field: 'trimNote', value: v });
  }

  async function commitPieceTexture(index: number, e: Event) {
    if (!armor) return;
    const raw = (e.currentTarget as HTMLSelectElement).value;
    const v = raw ? raw : null;
    const next = [...textureDrafts] as [string | null, string | null, string | null, string | null];
    next[index] = v;
    textureDrafts = next;
    if (v !== armor.textures[index]) await setField({ field: 'textures', value: next });
  }

  async function commitLayer(which: 1 | 2, e: Event) {
    if (!armor) return;
    const raw = (e.currentTarget as HTMLSelectElement).value;
    const v = raw ? raw : null;
    if (which === 1) {
      layer1Draft = v;
      if (v !== armor.layer1Ref) await setField({ field: 'layer1', value: v });
    } else {
      layer2Draft = v;
      if (v !== armor.layer2Ref) await setField({ field: 'layer2', value: v });
    }
  }

  async function removeArmor() {
    if (!armor) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: armor.uuid });
    if (outcome) {
      app.notify('info', 'زره حذف شد؛ با Ctrl+Z برمی‌گرده.');
      app.open('objects');
    }
  }

  function texOf(uuid: string | null | undefined) {
    if (!uuid || !app.snapshot) return null;
    const n = app.snapshot.project.nodes[uuid];
    return n && n.kind === 'texture' ? n : null;
  }

  const layerTex = $derived(texOf(layer === 1 ? layer1Draft : layer2Draft));
  const uvRegions = $derived(layer === 1 ? UV_LAYER_1 : UV_LAYER_2);
  const pieceTex = $derived(textures.find((t) => t.uuid === textureDrafts[layer === 1 ? 1 : 2]) ?? textures[0] ?? null);
</script>

{#if !armor}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="armor" size={38} /></div>
      <h3>هنوز زرهی نساختی</h3>
      <p>از توی «شیءها» دکمهٔ «زره کامل» رو بزن تا با یه کلیک چهار تکهٔ زره ساخته بشه.</p>
      <button class="btn primary" onclick={() => app.open('objects')}>
        <Icon name="cube" size={14} /> رفتن به شیءها
      </button>
    </div>
  </div>
{:else}
  <div class="armor-panel" data-testid="armor-section">
    <header class="armor-head">
      <div class="row">
        <span class="a-ico"><Icon name="armor" size={15} /></span>
        <div class="grow">
          <h3>زره کامل {armor.nameFa || armor.nameEn}</h3>
          <div class="ltr mono faint tiny">{armor.id}_helmet … _boots</div>
        </div>
      </div>
      <button class="icon-btn" onclick={removeArmor} title="حذف زره" aria-label="حذف زره" data-testid="armor-remove">
        <Icon name="trash" size={14} />
      </button>
    </header>

    <div class="generated-note">
      <Icon name="info" size={13} />
      <span>از این یه زره، چهار آیتم (کلاهخود، زرهٔ سینه، شلوار، چکمه) با مدل و اسم فارسی/انگلیسی ساخته می‌شه.</span>
    </div>

    <div class="two-col">
      <div class="field" class:has-error={fieldErrorsAny('nameFa').length > 0}>
        <label for="armor-fa">اسم فارسی زره</label>
        <input id="armor-fa" class="input" bind:value={nameFa} data-field="nameFa" oninput={() => app.clearErrorField('nameFa')} onblur={commitNameFa} data-testid="armor-name-fa" />
        {#each fieldErrorsAny('nameFa') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
      </div>
      <div class="field" class:has-error={fieldErrorsAny('nameEn').length > 0}>
        <label for="armor-en">اسم انگلیسی زره</label>
        <input id="armor-en" class="input ltr" bind:value={nameEn} data-field="nameEn" oninput={() => app.clearErrorField('nameEn')} onblur={commitNameEn} data-testid="armor-name-en" />
        {#each fieldErrorsAny('nameEn') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
      </div>
    </div>

    <div class="section-title">دفاع چهار تکه</div>
    <div class="defense-grid">
      {#each PIECES as piece, i (piece.key)}
        <div class="field def-field" class:has-error={fieldErrorsAny(`defense[${i}]`).length > 0}>
          <label for={`armor-defense-${piece.key}`}>
            {piece.fa}
            <span class="val">{fa(defenseDraft[i] ?? 0)}</span>
          </label>
          <input
            id={`armor-defense-${piece.key}`}
            class="input ltr"
            type="number"
            min="0"
            max="20"
            step="1"
            value={defenseDraft[i]}
            onchange={(e) => commitDefensePiece(i, e)}
            data-testid={`armor-defense-${piece.key}`}
            data-field={`defense[${i}]`}
          />
          <span class="hint">{piece.hint}</span>
          {#each fieldErrorsAny(`defense[${i}]`) as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>
      {/each}
    </div>
    {#each fieldErrorsAny('defense') as err}
      <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
    {/each}

    <div class="two-col">
      <div class="field" class:has-error={fieldErrorsAny('toughness').length > 0}>
        <label for="armor-toughness">
          سختی زره
          <span class="val">{fa(toughnessDraft)}</span>
        </label>
        <input
          id="armor-toughness"
          class="input ltr"
          type="number"
          min="0"
          max="20"
          step="0.5"
          bind:value={toughnessDraft}
          onchange={commitToughness}
          data-testid="armor-toughness"
          data-field="toughness"
        />
        <span class="hint">ضربه‌های سنگین رو نرم‌تر می‌کنه؛ الماس ۲ و نتریت ۳.</span>
        {#each fieldErrorsAny('toughness') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
      </div>
      <div class="field" class:has-error={fieldErrorsAny('knockbackResistance').length > 0}>
        <label for="armor-knockback">
          مقاومت به پرت شدن
          <span class="val">{fa(knockbackDraft)}</span>
        </label>
        <input
          id="armor-knockback"
          class="input ltr"
          type="number"
          min="0"
          max="1"
          step="0.05"
          bind:value={knockbackDraft}
          onchange={commitKnockback}
          data-testid="armor-knockback"
          data-field="knockbackResistance"
        />
        <span class="hint">۱ یعنی هیچ‌وقت با ضربه پرت نمی‌شی؛ معمولاً ۰ تا ۰٫۲ کافیه.</span>
        {#each fieldErrorsAny('knockbackResistance') as err}
          <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
        {/each}
      </div>
    </div>

    <div class="field" class:has-error={fieldErrorsAny('equipSound').length > 0}>
      <label for="armor-sound">صدای پوشیدن زره</label>
      <select id="armor-sound" class="select" value={soundDraft} onchange={commitSound} data-testid="armor-sound" data-field="equipSound">
        {#each SOUNDS as snd (snd.id)}
          <option value={snd.id}>{snd.label}</option>
        {/each}
      </select>
      <span class="hint">وقتی یه تکه رو می‌پوشی این صدا پخش می‌شه.</span>
      {#each fieldErrorsAny('equipSound') as err}
        <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
    </div>

    <div class="section-title">بافت هر تکه <span class="faint">(هر تکه بافت خودش رو داره)</span></div>
    <div class="piece-textures">
      {#each PIECES as piece, i (piece.key)}
        {@const picked = texOf(textureDrafts[i])}
        <div class="piece-row">
          <div class="piece-thumb">
            {#if picked}
              <PixelSwatch pixels={picked.pixels} size={picked.size} display={30} label={piece.fa} />
            {:else}
              <Icon name="armor" size={18} />
            {/if}
          </div>
          <div class="grow">
            <label for={`armor-tex-${piece.key}`}>{piece.fa}</label>
            <select
              id={`armor-tex-${piece.key}`}
              class="select"
              value={textureDrafts[i] ?? ''}
              onchange={(e) => commitPieceTexture(i, e)}
              data-testid={`armor-tex-${piece.key}`}
              data-field={`textures[${i}]`}
            >
              <option value="">بدون بافت</option>
              {#each textures as t (t.uuid)}
                <option value={t.uuid}>{t.id}</option>
              {/each}
            </select>
            {#each fieldErrorsAny(`textures[${i}]`) as err}
              <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
            {/each}
          </div>
        </div>
      {/each}
    </div>

    <div class="section-title">راهنمای UV زره <span class="faint">(چیدمان ۲۶٫۴٫۱ — ۶۴×۳۲)</span></div>
    <div class="uv-card">
      <div class="uv-tabs" role="tablist" aria-label="لایهٔ زره">
        <button class="chip" class:active={layer === 1} role="tab" aria-selected={layer === 1} onclick={() => (layer = 1)} data-testid="armor-layer-tab-1">
          لایهٔ یک (کلاه، سینه، چکمه)
        </button>
        <button class="chip" class:active={layer === 2} role="tab" aria-selected={layer === 2} onclick={() => (layer = 2)} data-testid="armor-layer-tab-2">
          لایهٔ دو (شلوار)
        </button>
      </div>
      <div class="uv-stage">
        <div class="uv-sheet-preview" aria-hidden="true">
          {#if layerTex}
            <PixelSwatch pixels={layerTex.pixels} size={layerTex.size} display={210} label="کاغذ لایه" />
          {:else if pieceTex}
            <PixelSwatch pixels={pieceTex.pixels} size={pieceTex.size} display={210} label="بافت تکه" />
          {/if}
        </div>
        <svg viewBox="0 0 64 32" class="uv-svg" data-testid="armor-uv-guide" role="img" aria-label="راهنمای UV زره">
          <rect x="0" y="0" width="64" height="32" fill="rgba(8,12,18,0.36)" />
          {#each [8, 16, 24, 32, 40, 48, 56] as gx}
            <line x1={gx} y1="0" x2={gx} y2="32" stroke="rgba(255,255,255,0.12)" stroke-width="0.25" />
          {/each}
          {#each [8, 16, 24] as gy}
            <line x1="0" y1={gy} x2="64" y2={gy} stroke="rgba(255,255,255,0.12)" stroke-width="0.25" />
          {/each}
          {#each uvRegions as r (r.piece)}
            <rect
              x={r.x}
              y={r.y}
              width={r.w}
              height={r.h}
              fill={r.color}
              fill-opacity="0.28"
              stroke={r.color}
              stroke-width="0.55"
              data-testid={`uv-region-${r.piece}`}
              data-x={r.x}
              data-y={r.y}
              data-w={r.w}
              data-h={r.h}
            />
          {/each}
        </svg>
      </div>
      <div class="uv-legend">
        {#each uvRegions as r (r.piece)}
          <span class="uv-legend-item">
            <span class="uv-dot" style:background={r.color}></span>
            {r.label}
            <span class="ltr mono faint">{r.x},{r.y} · {r.w}×{r.h}</span>
          </span>
        {/each}
      </div>
      <div class="two-col">
        <div class="field" class:has-error={fieldErrorsAny('layer1').length > 0}>
          <label for="armor-layer1">کاغذ لایهٔ یک <span class="faint">(اختیاری)</span></label>
          <select id="armor-layer1" class="select" value={layer1Draft ?? ''} onchange={(e) => commitLayer(1, e)} data-testid="armor-layer1" data-field="layer1">
            <option value="">خودکار از بافت تکه‌ها</option>
            {#each textures as t (t.uuid)}
              <option value={t.uuid}>{t.id}</option>
            {/each}
          </select>
          {#each fieldErrorsAny('layer1') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>
        <div class="field" class:has-error={fieldErrorsAny('layer2').length > 0}>
          <label for="armor-layer2">کاغذ لایهٔ دو <span class="faint">(اختیاری)</span></label>
          <select id="armor-layer2" class="select" value={layer2Draft ?? ''} onchange={(e) => commitLayer(2, e)} data-testid="armor-layer2" data-field="layer2">
            <option value="">خودکار از بافت شلوار</option>
            {#each textures as t (t.uuid)}
              <option value={t.uuid}>{t.id}</option>
            {/each}
          </select>
          {#each fieldErrorsAny('layer2') as err}
            <div class="field-error"><Icon name="warning" size={12} /> {err.messageFa}</div>
          {/each}
        </div>
      </div>
      <p class="hint">
        ربع‌های رنگی دقیقاً همون جاهایی هستن که بازی ۲۶٫۴٫۱ بافت زره رو برمی‌داره؛ اگه کاغذ آماده نداری، بلاکیا بافت هر تکه رو توی همین جای درست می‌چینه.
      </p>
    </div>

    <div class="field">
      <label for="armor-trim">یادداشت تزئین زره <span class="faint">(برای خودت)</span></label>
      <input id="armor-trim" class="input" bind:value={trimDraft} onblur={commitTrim} data-testid="armor-trim" placeholder="مثلاً با الگوی آهنگری طلایی سازگاره" />
      <span class="hint">این یادداشت توی خروجی نمی‌ره؛ فقط یادت می‌مونه چی برای این زره برنامه داشتی.</span>
    </div>
  </div>
{/if}

<style>
  .armor-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .armor-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .armor-head h3 {
    margin: 0;
    font-size: 12.5px;
  }
  .a-ico {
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
  .generated-note {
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
  .section-title {
    font-size: 11.5px;
    font-weight: 700;
    color: var(--text);
    margin-top: 2px;
  }
  .defense-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .def-field label {
    display: flex;
    justify-content: space-between;
    gap: 6px;
  }
  .val {
    color: #9ecbff;
    font-size: 10.5px;
    font-weight: 600;
  }
  .piece-textures {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .piece-row {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 6px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.14);
  }
  .piece-row label {
    display: block;
    font-size: 10.5px;
    color: var(--muted);
    margin-bottom: 3px;
  }
  .piece-thumb {
    width: 40px;
    height: 40px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    background: #121a26;
    border: 1px solid var(--border);
    color: var(--accent);
    flex: 0 0 auto;
    overflow: hidden;
  }
  .uv-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 9px;
    border-radius: 12px;
    border: 1px solid rgba(140, 190, 255, 0.25);
    background: linear-gradient(180deg, rgba(100, 160, 240, 0.07), rgba(100, 160, 240, 0.015));
  }
  .uv-tabs {
    display: flex;
    gap: 5px;
    flex-wrap: wrap;
  }
  .uv-tabs .chip {
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    border-radius: 99px;
    padding: 3px 9px;
    font-size: 10.5px;
  }
  .uv-tabs .chip.active {
    color: var(--accent);
    border-color: rgba(255, 180, 84, 0.4);
    background: var(--accent-soft);
  }
  .uv-stage {
    position: relative;
    width: 100%;
    aspect-ratio: 2 / 1;
    border-radius: 9px;
    overflow: hidden;
    border: 1px solid var(--border);
    background-color: #0a1018;
    background-image: linear-gradient(45deg, rgba(255, 255, 255, 0.035) 25%, transparent 25%),
      linear-gradient(-45deg, rgba(255, 255, 255, 0.035) 25%, transparent 25%),
      linear-gradient(45deg, transparent 75%, rgba(255, 255, 255, 0.035) 75%),
      linear-gradient(-45deg, transparent 75%, rgba(255, 255, 255, 0.035) 75%);
    background-size: 12px 12px;
    background-position: 0 0, 0 6px, 6px -6px, -6px 0;
  }
  .uv-sheet-preview {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    opacity: 0.85;
    image-rendering: pixelated;
  }
  .uv-svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
  }
  .uv-legend {
    display: flex;
    flex-wrap: wrap;
    gap: 5px 10px;
    font-size: 10px;
    color: var(--text-soft);
  }
  .uv-legend-item {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .uv-dot {
    width: 8px;
    height: 8px;
    border-radius: 2px;
    display: inline-block;
  }
  .armor-panel .field label {
    font-size: 11px;
    color: var(--text-soft);
    display: block;
    margin-bottom: 3px;
  }
  .armor-panel .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .tiny {
    font-size: 9.5px;
  }
</style>
