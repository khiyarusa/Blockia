<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { Node, ItemNode } from '../lib/types';
  import Icon from './Icon.svelte';

  let metaNameFa = $state('');
  let metaNameEn = $state('');
  let metaDescFa = $state('');
  let metaDescEn = $state('');
  let metaVersion = $state('');
  let metaAuthors = $state('');
  let metaLicense = $state('');
  let metaHydratedFor = $state('');
  let suggestName = $state('');
  let suggestResult = $state('');
  let pluralWord = $state('خرده');
  let pluralCount = $state(3);
  let pluralPreview = $state<{ faPlural: string; faCount: string; enPlural: string; enCount: string } | null>(null);
  let edited = $state<Record<string, { fa: string; en: string }>>({});
  let saveErr = $state<string | null>(null);

  const report = $derived(app.snapshot?.langReport ?? null);
  const meta = $derived(app.snapshot?.project.meta ?? null);
  const items = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'item' }> => n.kind === 'item')
  );
  let tipItem = $state<ItemNode | null>(null);
  let tipColorDraft = $state('#ffb454');
  let tipLoreDraft = $state('');
  let tipHydratedFor = $state('');

  $effect(() => {
    if (!meta) return;
    const key = `${meta.modId}:${meta.nameFa}:${meta.nameEn}:${meta.descriptionFa}:${meta.version}:${meta.license}:${meta.authors.join(',')}`;
    if (key === metaHydratedFor) return;
    metaHydratedFor = key;
    metaNameFa = meta.nameFa;
    metaNameEn = meta.nameEn;
    metaDescFa = meta.descriptionFa;
    metaDescEn = meta.descriptionEn;
    metaVersion = meta.version;
    metaAuthors = meta.authors.join('، ');
    metaLicense = meta.license;
  });

  $effect(() => {
    if (!tipItem && items.length > 0) tipItem = items[0];
    if (!tipItem) return;
    const key = `${tipItem.uuid}:${tipItem.tooltipColor ?? ''}:${tipItem.lore.join('|')}`;
    if (key === tipHydratedFor) return;
    tipHydratedFor = key;
    tipColorDraft = tipItem.tooltipColor ?? '#ffb454';
    tipLoreDraft = tipItem.lore.join('\n');
  });

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  function rowDraft(key: string, faText: string, enText: string) {
    return edited[key] ?? { fa: faText, en: enText };
  }

  function setDraft(key: string, part: 'fa' | 'en', value: string, row: { fa: string; en: string }) {
    const cur = edited[key] ?? { fa: row.fa, en: row.en };
    edited = { ...edited, [key]: { ...cur, [part]: value } };
  }

  async function saveMeta() {
    if (!meta) return;
    saveErr = null;
    const updates: Array<Record<string, unknown>> = [
      { field: 'nameFa', value: metaNameFa },
      { field: 'nameEn', value: metaNameEn },
      { field: 'descriptionFa', value: metaDescFa },
      { field: 'descriptionEn', value: metaDescEn },
      { field: 'version', value: metaVersion },
      { field: 'license', value: metaLicense }
    ];
    const authors = metaAuthors
      .split(/[،,\n]/)
      .map((a) => a.trim())
      .filter(Boolean);
    for (const update of updates) {
      if (update.field === 'nameFa' && update.value === meta.nameFa) continue;
      if (update.field === 'nameEn' && update.value === meta.nameEn) continue;
      if (update.field === 'descriptionFa' && update.value === meta.descriptionFa) continue;
      if (update.field === 'descriptionEn' && update.value === meta.descriptionEn) continue;
      if (update.field === 'version' && update.value === meta.version) continue;
      if (update.field === 'license' && update.value === meta.license) continue;
      const res = await app.runCommand({ cmd: 'SetProjectMeta', update } as never);
      if (!res) {
        saveErr = app.errorField?.message ?? 'ذخیره نشد.';
        return;
      }
    }
    if (authors.join('|') !== meta.authors.join('|')) {
      const res = await app.runCommand({ cmd: 'SetProjectMeta', update: { field: 'authors', value: authors } } as never);
      if (!res) {
        saveErr = app.errorField?.message ?? 'ذخیره نشد.';
        return;
      }
    }
    app.notify('ok', 'مشخصات دو‌زبانهٔ مود ذخیره شد.');
  }

  async function suggestId() {
    const name = suggestName.trim() || metaNameFa.trim() || metaNameEn.trim();
    if (!name) return;
    try {
      const res = await api.suggestId(name, 'item');
      suggestResult = `${res.suggestion} — ${res.reasonFa}`;
    } catch {
      suggestResult = 'پیشنهاد شناسه آماده نشد.';
    }
  }

  async function previewPlural() {
    try {
      pluralPreview = await api.langPreview(pluralWord, Number(pluralCount) || 1);
    } catch {
      pluralPreview = null;
    }
  }

  async function saveEntry(key: string, row: { fa: string; en: string }) {
    const draft = rowDraft(key, row.fa, row.en);
    const res = await app.runCommand({ cmd: 'SetLangEntry', key, fa: draft.fa, en: draft.en } as never);
    if (res) app.notify('ok', 'متن زبان ذخیره شد.');
  }

  async function saveTooltip() {
    if (!tipItem) return;
    const uuid = tipItem.uuid;
    const color = tipColorDraft.trim() || null;
    const lore = tipLoreDraft
      .split('\n')
      .map((l) => l.trim())
      .filter(Boolean);
    const res = await app.runTransaction(
      [
        { cmd: 'SetItemField', uuid, update: { field: 'tooltipColor', value: color } } as never,
        { cmd: 'SetItemField', uuid, update: { field: 'lore', value: lore } } as never
      ],
      'user',
      { labelFa: 'رنگ و توضیحات تولتیپ عوض شد', labelEn: 'Tooltip updated' }
    );
    if (res) app.notify('ok', 'رنگ و توضیحات تولتیپ ذخیره شد.');
  }
</script>

<div class="lang-panel" data-testid="lang-section">
  <div class="lang-card">
    <div class="section-row">
      <div>
        <div class="section-title">مشخصات دو‌زبانهٔ مود</div>
        <span class="hint">اسم و توضیح مود رو برای بازیکن‌های فارسی‌زبان و انگلیسی‌زبان جدا بنویس.</span>
      </div>
    </div>
    <div class="two-col">
      <div class="field">
        <label for="lang-name-fa">اسم مود (فارسی)</label>
        <input id="lang-name-fa" class="input" bind:value={metaNameFa} data-testid="lang-meta-name-fa" />
      </div>
      <div class="field">
        <label for="lang-name-en">اسم مود (انگلیسی)</label>
        <input id="lang-name-en" class="input ltr" bind:value={metaNameEn} data-testid="lang-meta-name-en" />
      </div>
    </div>
    <div class="field">
      <label for="lang-desc-fa">توضیح مود (فارسی)</label>
      <textarea id="lang-desc-fa" class="input" rows="2" bind:value={metaDescFa} data-testid="lang-meta-desc-fa"></textarea>
    </div>
    <div class="field">
      <label for="lang-desc-en">توضیح مود (انگلیسی)</label>
      <textarea id="lang-desc-en" class="input ltr" rows="2" bind:value={metaDescEn} data-testid="lang-meta-desc-en"></textarea>
    </div>
    <div class="three-col">
      <div class="field">
        <label for="lang-version">نسخه</label>
        <input id="lang-version" class="input ltr mono" bind:value={metaVersion} data-testid="lang-meta-version" />
      </div>
      <div class="field">
        <label for="lang-license">مجوز</label>
        <input id="lang-license" class="input ltr" bind:value={metaLicense} data-testid="lang-meta-license" />
      </div>
      <div class="field">
        <label for="lang-authors">سازنده‌ها</label>
        <input id="lang-authors" class="input" bind:value={metaAuthors} data-testid="lang-meta-authors" />
      </div>
    </div>
    {#if saveErr}
      <div class="field-error"><Icon name="warning" size={12} /> {saveErr}</div>
    {/if}
    <div class="row wrap">
      <button class="btn small primary" onclick={saveMeta} disabled={app.busy} data-testid="lang-save-meta">
        <Icon name="save" size={13} /> ذخیرهٔ مشخصات مود
      </button>
      <input class="input grow" placeholder="اسم فارسی یا انگلیسی برای پیشنهاد شناسه" bind:value={suggestName} data-testid="lang-suggest-name" aria-label="اسم برای پیشنهاد شناسه" />
      <button class="btn small" onclick={suggestId} data-testid="lang-suggest-btn">
        <Icon name="sparkle" size={13} /> پیشنهاد شناسه
      </button>
    </div>
    {#if suggestResult}
      <div class="suggest-line ltr mono" data-testid="lang-suggest-result">{suggestResult}</div>
    {/if}
  </div>

  <div class="lang-card" class:has-missing={report && !report.complete}>
    <div class="section-row">
      <div>
        <div class="section-title">ترجمه‌های ناقص</div>
        <span class="hint">هیچ ترجمه‌ای بی‌صدا جا نمی‌مونه؛ هر چیزی که فارسی یا انگلیسی‌ش خالیه همین‌جا لیست می‌شه.</span>
      </div>
      {#if report?.complete}
        <span class="pill ok" data-testid="lang-complete"><span class="dot"></span> همه‌چیز کامله</span>
      {:else if report}
        <span class="pill warn" data-testid="lang-missing-count">{fa(report.missingFa.length + report.missingEn.length)} مورد ناقص</span>
      {/if}
    </div>
    {#if report && !report.complete}
      <div class="missing-list" data-testid="lang-missing-list">
        {#each report.missingFa as key (key)}
          <div class="missing-row"><Icon name="warning" size={12} /> <span class="ltr mono">{key}</span> — فارسی خالیه</div>
        {/each}
        {#each report.missingEn as key (key)}
          <div class="missing-row"><Icon name="warning" size={12} /> <span class="ltr mono">{key}</span> — انگلیسی خالیه</div>
        {/each}
      </div>
    {:else}
      <div class="ok-line" data-testid="lang-all-ok"><Icon name="check" size={13} /> هر دو فایل fa_ir و en_us کامل پر می‌شن.</div>
    {/if}
  </div>

  <div class="lang-card">
    <div class="section-title">جدول متن‌ها (fa_ir و en_us)</div>
    <span class="hint">کلیدهای واقعی که داخل jar می‌رن؛ اگر کلیدی رو عوض کنی، نسخهٔ دستی‌ات جای اسم خودکار می‌نشینه.</span>
    <div class="entry-list">
      {#each report?.entries ?? [] as row (row.key)}
        {@const draft = rowDraft(row.key, row.fa, row.en)}
        <div class="entry" class:missing={row.missingFa || row.missingEn} data-testid={`lang-entry-${row.key}`}>
          <div class="ltr mono entry-key">{row.key}</div>
          <div class="two-col">
            <div class="field">
              <label>فارسی</label>
              <input
                class="input"
                value={draft.fa}
                oninput={(e) => setDraft(row.key, 'fa', (e.currentTarget as HTMLInputElement).value, row)}
                data-testid={`lang-fa-${row.key}`}
              />
            </div>
            <div class="field">
              <label>انگلیسی</label>
              <input
                class="input ltr"
                value={draft.en}
                oninput={(e) => setDraft(row.key, 'en', (e.currentTarget as HTMLInputElement).value, row)}
                data-testid={`lang-en-${row.key}`}
              />
            </div>
          </div>
          <div class="row">
            {#if row.missingFa}<span class="badge-miss">فارسی خالی</span>{/if}
            {#if row.missingEn}<span class="badge-miss">انگلیسی خالی</span>{/if}
            <button class="btn small" onclick={() => saveEntry(row.key, row)} disabled={app.busy} data-testid={`lang-save-${row.key}`}>
              <Icon name="save" size={12} /> ذخیره
            </button>
          </div>
        </div>
      {/each}
    </div>
  </div>

  <div class="lang-card">
    <div class="section-title">رنگ و توضیحات تولتیپ</div>
    <span class="hint">رنگ اسم آیتم و خط‌های توضیح زیرش رو همین‌جا تنظیم کن؛ توی بازی با همون رنگ دیده می‌شن.</span>
    <div class="row wrap">
      <select class="select" value={tipItem?.uuid ?? ''} onchange={(e) => {
        const n = app.node((e.currentTarget as HTMLSelectElement).value);
        tipItem = n && n.kind === 'item' ? n : null;
      }} aria-label="انتخاب آیتم تولتیپ">
        {#each items as item (item.uuid)}
          <option value={item.uuid}>{item.nameFa || item.nameEn || item.id}</option>
        {/each}
      </select>
      <input type="color" class="color-in" bind:value={tipColorDraft} data-testid="lang-tooltip-color" aria-label="رنگ تولتیپ" />
      <span class="ltr mono tiny" style={`color:${tipColorDraft}`} data-testid="lang-tooltip-preview">{tipItem?.nameFa ?? ''}</span>
    </div>
    <textarea class="input" rows="2" placeholder="هر خط یه توضیح زیر اسم آیتمه" bind:value={tipLoreDraft} data-testid="lang-lore-input"></textarea>
    <button class="btn small primary" onclick={saveTooltip} disabled={app.busy} data-testid="lang-save-tooltip">
      <Icon name="save" size={12} /> ذخیرهٔ تولتیپ
    </button>
  </div>

  <div class="lang-card">
    <div class="section-title">کمک‌کنندهٔ جمع و تعداد فارسی</div>
    <span class="hint">برای متن‌های فارسی درست: «۱ آیتم» و «۳ آیتم‌ها». یک کلمه و تعداد رو امتحان کن.</span>
    <div class="row wrap">
      <input class="input" bind:value={pluralWord} data-testid="lang-plural-word" aria-label="کلمه" />
      <input class="input narrow" type="number" min="0" bind:value={pluralCount} data-testid="lang-plural-count" aria-label="تعداد" />
      <button class="btn small" onclick={previewPlural} data-testid="lang-plural-btn">نمایش</button>
    </div>
    {#if pluralPreview}
      <div class="plural-out" data-testid="lang-plural-preview">
        <div>فارسی: <strong>{pluralPreview.faCount}</strong> · جمع: <span>{pluralPreview.faPlural}</span></div>
        <div class="ltr">English: <strong>{pluralPreview.enCount}</strong> · plural: <span>{pluralPreview.enPlural}</span></div>
      </div>
    {/if}
  </div>
</div>

<style>
  .lang-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .lang-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .lang-card.has-missing {
    border-color: rgba(255, 190, 90, 0.35);
    background: rgba(255, 180, 84, 0.04);
  }
  .section-row {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    align-items: flex-start;
  }
  .section-title {
    font-size: 11.5px;
    font-weight: 700;
  }
  .hint {
    font-size: 9.5px;
    color: var(--muted);
    line-height: 1.55;
  }
  .two-col {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  .three-col {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    gap: 6px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .field label {
    font-size: 10px;
    color: var(--text-soft);
  }
  .entry-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 190px;
    overflow-y: auto;
    padding-inline-end: 2px;
  }
  .entry {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 7px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.12);
  }
  .entry.missing {
    border-color: rgba(255, 190, 90, 0.4);
  }
  .entry-key {
    font-size: 9.5px;
    color: #9ecbff;
    word-break: break-all;
  }
  .missing-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .missing-row {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 10px;
    color: #ffd08a;
  }
  .ok-line {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 10.5px;
    color: #8ee7bf;
  }
  .badge-miss {
    font-size: 9px;
    padding: 1px 6px;
    border-radius: 99px;
    background: rgba(255, 90, 70, 0.12);
    color: #ffb1a4;
    border: 1px solid rgba(255, 120, 100, 0.3);
  }
  .suggest-line {
    font-size: 9.5px;
    color: var(--accent);
    word-break: break-all;
  }
  .plural-out {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 7px;
    border-radius: 9px;
    background: rgba(5, 9, 15, 0.45);
    border: 1px solid var(--border);
    font-size: 10px;
  }
  .narrow {
    width: 70px;
  }
  .color-in {
    width: 34px;
    height: 26px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .wrap {
    flex-wrap: wrap;
  }
  .grow {
    flex: 1;
  }
  .tiny {
    font-size: 9.5px;
  }
</style>
