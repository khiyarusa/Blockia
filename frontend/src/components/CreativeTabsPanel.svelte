<script lang="ts">
  import { app } from '../lib/state.svelte';
  import type { Node, CreativeTabNode, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';

  let addId = $state('');
  let dragIndex = $state<number | null>(null);
  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let hydratedFor = $state('');

  const tabs = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'creative_tab' }> => n.kind === 'creative_tab')
  );
  const tab = $derived.by<CreativeTabNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'creative_tab') return sel;
    return tabs[0] ?? null;
  });
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!tab || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === tab.uuid);
  });
  const candidates = $derived.by<{ id: string; label: string }[]>(() => {
    const out: { id: string; label: string }[] = [];
    for (const n of app.sortedNodes()) {
      if (n.kind === 'item') out.push({ id: n.id, label: n.nameFa || n.nameEn || n.id });
      else if (n.kind === 'block') out.push({ id: n.id, label: n.nameFa || n.nameEn || n.id });
      else if (n.kind === 'armor_set') {
        for (const piece of ['helmet', 'chestplate', 'leggings', 'boots']) {
          const id = `${n.id}_${piece}`;
          out.push({ id, label: `${n.nameFa || n.nameEn || n.id} (${piece})` });
        }
      }
    }
    out.sort((a, b) => a.id.localeCompare(b.id));
    return out;
  });
  const available = $derived(candidates.filter((c) => !(tab?.items ?? []).includes(c.id)));
  const iconOptions = $derived.by(() => {
    const list = [...candidates];
    if (tab?.icon && !list.some((c) => c.id === tab.icon)) {
      list.push({ id: tab.icon, label: tab.icon });
    }
    return list;
  });
  const resolvedIssues = $derived(issues.filter((i) => i.field === 'items' || i.field.startsWith('items[focus') || i.field.startsWith('items[') || i.field === 'icon' || i.field === 'nameFa' || i.field === 'nameEn'));

  $effect(() => {
    if (!tab) return;
    const key = `${tab.uuid}:${tab.nameFa}:${tab.nameEn}:${tab.icon ?? ''}:${tab.items.join(',')}`;
    if (key === hydratedFor) return;
    hydratedFor = key;
    nameFaDraft = tab.nameFa;
    nameEnDraft = tab.nameEn;
  });

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  function candidateLabel(id: string): string {
    return candidates.find((c) => c.id === id)?.label ?? id;
  }

  async function createTab() {
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const count = tabs.length + 1;
    const outcome = await app.runCommand({
      cmd: 'CreateCreativeTab',
      id: `${modId}:creative_tab_${count}`,
      nameFa: `تب تازهٔ ${count}`,
      nameEn: `New Tab ${count}`,
      icon: null,
      items: []
    });
    if (outcome?.createdNodes?.[0]) {
      app.select(outcome.createdNodes[0]);
      app.open('tabs');
    }
  }

  async function update(field: string, value: unknown) {
    if (!tab) return;
    await app.runCommand({ cmd: 'SetCreativeTabField', uuid: tab.uuid, update: { field, value } } as never);
  }

  async function addItem() {
    if (!tab || !addId.trim()) return;
    if (tab.items.includes(addId.trim())) return;
    await update('items', [...tab.items, addId.trim()]);
    addId = '';
  }

  async function removeItem(id: string) {
    if (!tab) return;
    await update('items', tab.items.filter((i) => i !== id));
  }

  async function reorder(from: number, to: number) {
    if (!tab || to < 0 || to >= tab.items.length || from === to) return;
    const next = [...tab.items];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    await update('items', next);
  }

  function onDrop(index: number) {
    if (dragIndex !== null) {
      reorder(dragIndex, index);
      dragIndex = null;
    }
  }
</script>

<div class="tabs-panel" data-testid="tabs-section">
  <div class="row wrap">
    <button class="btn small primary" onclick={createTab} disabled={app.busy} data-testid="tab-create">
      <Icon name="plus" size={13} /> تب کریتیو تازه
    </button>
    {#if tabs.length > 1}
      <select class="select grow" value={tab?.uuid ?? ''} onchange={(e) => app.select((e.currentTarget as HTMLSelectElement).value)} aria-label="انتخاب تب">
        {#each tabs as t (t.uuid)}
          <option value={t.uuid}>{t.nameFa || t.nameEn || t.id}</option>
        {/each}
      </select>
    {/if}
  </div>

  {#if !tab}
    <div class="empty">
      <div class="empty-art"><Icon name="folder" size={38} /></div>
      <h3>هنوز تب کریتیو نداری</h3>
      <p>یه تب بساز تا آیتم‌ها و بلوک‌هات توی صفحهٔ کریتیو بازی با ترتیب خودت دیده بشن.</p>
    </div>
  {:else}
    <div class="tab-card">
      <div class="row">
        <span class="t-ico"><Icon name="folder" size={15} /></span>
        <div class="grow">
          <h3 class="ltr mono">{tab.id}</h3>
          <div class="faint tiny">این تب توی بازی کنار تب‌های ماینکرفت می‌شینه و آیتم‌ها به همون ترتیبی که چیدی نشون داده می‌شن.</div>
        </div>
      </div>
      <div class="two-col">
        <div class="field">
          <label for="tab-name-fa">اسم فارسی تب</label>
          <input
            id="tab-name-fa"
            class="input"
            bind:value={nameFaDraft}
            onchange={() => update('nameFa', nameFaDraft)}
            data-testid="tab-name-fa"
          />
        </div>
        <div class="field">
          <label for="tab-name-en">اسم انگلیسی تب</label>
          <input
            id="tab-name-en"
            class="input ltr"
            bind:value={nameEnDraft}
            onchange={() => update('nameEn', nameEnDraft)}
            data-testid="tab-name-en"
          />
        </div>
      </div>
      <div class="field">
        <label for="tab-icon">آیکون تب</label>
        <select
          id="tab-icon"
          class="select"
          value={tab.icon ?? ''}
          onchange={(e) => update('icon', (e.currentTarget as HTMLSelectElement).value || null)}
          data-testid="tab-icon"
        >
          <option value="">خودکار (اولین آیتم)</option>
          {#each iconOptions as c (c.id)}
            <option value={c.id}>{c.label} — {c.id}</option>
          {/each}
        </select>
        <span class="hint">آیکون توی نوار تب‌های بازی دیده می‌شه؛ اگه خالی بذاری اولین آیتم انتخاب می‌شه.</span>
      </div>
    </div>

    <div class="tab-card">
      <div class="section-row">
        <div>
          <div class="section-title">آیتم‌های تب <span class="faint">({fa(tab.items.length)} تا)</span></div>
          <span class="hint">با کشیدن و رها کردن یا دکمه‌های بالا/پایین ترتیب رو عوض کن؛ همون ترتیب توی بازی می‌ره.</span>
        </div>
      </div>
      {#if tab.items.length === 0}
        <div class="empty-members"><Icon name="info" size={13} /> هنوز آیتمی توی این تب نیست؛ از پایین اضافه کن.</div>
      {:else}
        <div class="item-list" data-testid="tab-items">
          {#each tab.items as item, index (item)}
            <div
              class="tab-item"
              draggable="true"
              ondragstart={() => (dragIndex = index)}
              ondragover={(e) => e.preventDefault()}
              ondrop={() => onDrop(index)}
              data-testid={`tab-item-${item}`}
            >
              <span class="drag-dots" aria-hidden="true">⋮⋮</span>
              <span class="grow">
                <span class="item-name">{candidateLabel(item)}</span>
                <span class="ltr mono faint tiny block">{item}</span>
              </span>
              <button class="icon-btn small" onclick={() => reorder(index, index - 1)} disabled={index === 0} aria-label="بالا" data-testid={`tab-up-${index}`}>
                <Icon name="chevron" size={13} />
              </button>
              <button class="icon-btn small up-flip" onclick={() => reorder(index, index + 1)} disabled={index === tab.items.length - 1} aria-label="پایین" data-testid={`tab-down-${index}`}>
                <Icon name="chevron" size={13} />
              </button>
              <button class="icon-btn small" onclick={() => removeItem(item)} aria-label="برداشتن از تب" data-testid={`tab-remove-${item}`}>
                <Icon name="close" size={13} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
      <div class="row add-row">
        <select class="select grow" bind:value={addId} data-testid="tab-add-select" aria-label="آیتم برای افزودن">
          <option value="">یه آیتم یا بلوک انتخاب کن…</option>
          {#each available as c (c.id)}
            <option value={c.id}>{c.label} — {c.id}</option>
          {/each}
        </select>
        <button class="btn small" onclick={addItem} disabled={app.busy || !addId} data-testid="tab-add-item">
          <Icon name="plus" size={13} /> اضافه کن
        </button>
      </div>
      {#each resolvedIssues as err (err.code + err.field)}
        <div class={err.severity === 'error' ? 'field-error' : 'field-warn'}><Icon name="warning" size={12} /> {err.messageFa}</div>
      {/each}
    </div>

    <div class="tab-card preview-card">
      <div class="section-title">پیش‌نمایش ترتیب توی بازی</div>
      <div class="tab-preview">
        {#each tab.items as item (item)}
          <span class="pill">{candidateLabel(item)}</span>
        {/each}
        {#if tab.items.length === 0}
          <span class="faint tiny">خالی</span>
        {/if}
      </div>
      <span class="hint">برای تب‌های چندتایی، با کشیدن آیتم‌ها توی فهرست بالا ترتیب نهایی رو بچین.</span>
    </div>
  {/if}
</div>

<style>
  .tabs-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .tab-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .t-ico {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    color: #ffc46b;
    background: rgba(255, 180, 84, 0.13);
    border: 1px solid rgba(255, 180, 84, 0.3);
    flex: 0 0 auto;
  }
  .tab-card h3 {
    margin: 0;
    font-size: 11.5px;
    word-break: break-all;
  }
  .section-row {
    display: flex;
    justify-content: space-between;
    gap: 8px;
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
  .field {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .field label {
    font-size: 10px;
    color: var(--text-soft);
  }
  .empty-members {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 7px 8px;
    border-radius: 9px;
    border: 1px dashed var(--border);
    color: var(--muted);
    font-size: 10.5px;
  }
  .item-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 170px;
    overflow-y: auto;
    padding: 2px;
  }
  .tab-item {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 5px 6px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.14);
    cursor: grab;
  }
  .tab-item:active {
    cursor: grabbing;
  }
  .drag-dots {
    color: var(--faint);
    font-size: 10px;
    letter-spacing: -2px;
    user-select: none;
  }
  .item-name {
    display: block;
    font-size: 10.5px;
  }
  .block {
    display: block;
  }
  .add-row {
    display: flex;
    gap: 5px;
  }
  .icon-btn.small {
    width: 24px;
    height: 24px;
    padding: 0;
  }
  .up-flip {
    transform: rotate(180deg);
  }
  .tab-preview {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    min-height: 22px;
  }
  .tiny {
    font-size: 9.5px;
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
</style>
