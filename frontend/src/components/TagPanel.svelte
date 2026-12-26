<script lang="ts">
  import { app } from '../lib/state.svelte';
  import type { Node, TagRegistry, TagSetNode, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';

  const REGISTRIES: { id: TagRegistry; label: string; hint: string }[] = [
    { id: 'block', label: 'بلوک‌ها', hint: 'برای بلوک‌ها؛ مثل تگ «با کلنگ کنده می‌شه» یا تگ گروهی خودت.' },
    { id: 'item', label: 'آیتم‌ها', hint: 'برای آیتم‌ها؛ مثل تگ «خرده‌های اخگر» که توی دستور ساخت استفاده می‌شه.' },
    { id: 'entity_type', label: 'موجودها', hint: 'برای موجودها؛ توی مراحل بعد برای اسپاون و رفتار به کار می‌ره.' }
  ];

  let newMember = $state('');

  const tags = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'tag_set' }> => n.kind === 'tag_set')
  );
  const tag = $derived.by<TagSetNode | null>(() => {
    if (!app.snapshot) return null;
    const sel = app.selectedNode();
    if (sel && sel.kind === 'tag_set') return sel;
    return tags[0] ?? null;
  });
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!tag || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === tag.uuid);
  });
  const candidates = $derived.by<{ id: string; label: string }[]>(() => {
    if (!tag) return [];
    const out: { id: string; label: string }[] = [];
    for (const n of app.sortedNodes()) {
      if (tag.registry === 'block' && n.kind === 'block') {
        out.push({ id: n.id, label: n.nameFa || n.nameEn || n.id });
      } else if (tag.registry === 'item' && (n.kind === 'item' || n.kind === 'block')) {
        out.push({ id: n.id, label: n.nameFa || n.nameEn || n.id });
      }
    }
    return out;
  });
  const currentPath = $derived.by(() => {
    if (!tag) return '';
    const [ns, path] = tag.id.split(':');
    const folder = tag.registry === 'block' ? 'block' : tag.registry === 'item' ? 'item' : 'entity_type';
    return `data/${ns}/tags/${folder}/${path}.json`;
  });
  const previewJson = $derived(
    tag && app.snapshot?.tagFiles ? (app.snapshot.tagFiles[currentPath] ?? '') : ''
  );

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  async function createTag() {
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const count = tags.length + 1;
    const outcome = await app.runCommand({
      cmd: 'CreateTagSet',
      id: `${modId}:tag_group_${count}`,
      registry: 'block',
      members: [],
      replace: false
    });
    if (outcome?.createdNodes?.[0]) {
      app.select(outcome.createdNodes[0]);
      app.open('tags');
    }
  }

  async function toggleMember(id: string) {
    if (!tag || !id.trim()) return;
    await app.runCommand({ cmd: 'ToggleTagMember', uuid: tag.uuid, member: id.trim() });
  }

  async function addTypedMember() {
    const value = newMember.trim();
    if (!value) return;
    await toggleMember(value);
    newMember = '';
  }

  async function setRegistry(e: Event) {
    if (!tag) return;
    const v = (e.currentTarget as HTMLSelectElement).value as TagRegistry;
    if (v !== tag.registry) {
      await app.runCommand({ cmd: 'SetTagField', uuid: tag.uuid, update: { field: 'registry', value: v } });
    }
  }

  async function toggleReplace() {
    if (!tag) return;
    await app.runCommand({ cmd: 'SetTagField', uuid: tag.uuid, update: { field: 'replace', value: !tag.replace } });
  }
</script>

<div class="tag-panel" data-testid="tag-section">
  <div class="row wrap">
    <button class="btn small primary" onclick={createTag} disabled={app.busy} data-testid="tag-create">
      <Icon name="plus" size={13} /> تگ تازه
    </button>
    {#if tags.length > 1}
      <select class="select grow" value={tag?.uuid ?? ''} onchange={(e) => app.select((e.currentTarget as HTMLSelectElement).value)} aria-label="انتخاب تگ">
        {#each tags as t (t.uuid)}
          <option value={t.uuid}>{t.id}</option>
        {/each}
      </select>
    {/if}
  </div>

  {#if !tag}
    <div class="empty">
      <div class="empty-art"><Icon name="tag" size={38} /></div>
      <h3>هنوز تگی نداری</h3>
      <p>یه تگ تازه بساز؛ بعدش بلوک‌ها یا آیتم‌های خودت رو عضو تگ کن.</p>
    </div>
  {:else}
    <div class="tag-head">
      <div class="row">
        <span class="t-ico"><Icon name="tag" size={15} /></span>
        <div class="grow">
          <h3 class="ltr mono">{tag.id}</h3>
          <div class="faint tiny">این تگ می‌ره توی دیتاپک داخل jar؛ توی بازی با دستور یا دستور ساخت قابل استفاده‌ست.</div>
        </div>
      </div>
    </div>

    <div class="field">
      <label for="tag-registry">این تگ برای چه نوع شیئیه؟</label>
      <select id="tag-registry" class="select" value={tag.registry} onchange={setRegistry} data-testid="tag-registry">
        {#each REGISTRIES as r (r.id)}
          <option value={r.id}>{r.label}</option>
        {/each}
      </select>
      <span class="hint">{REGISTRIES.find((r) => r.id === tag.registry)?.hint}</span>
    </div>

    <div class="section-row">
      <div>
        <div class="section-title">اعضای تگ <span class="faint">({fa(tag.members.length)} تا)</span></div>
        <span class="hint">هر چیزی که عضو تگ باشه، هر جایی که بازی این تگ رو صدا بزنه حساب می‌شه.</span>
      </div>
    </div>
    {#if tag.members.length === 0}
      <div class="empty-members"><Icon name="info" size={13} /> هنوز عضوی نداری؛ از پایین یکی اضافه کن.</div>
    {:else}
      <div class="member-list">
        {#each tag.members as member (member)}
          <button class="member-chip" onclick={() => toggleMember(member)} title="برای برداشتن بزن" data-testid={`tag-member-${member}`}>
            <span class="ltr mono">{member}</span>
            <Icon name="close" size={11} />
          </button>
        {/each}
      </div>
    {/if}
    {#if candidates.length > 0}
      <div class="candidate-list">
        {#each candidates as c (c.id)}
          <button
            class="candidate"
            class:picked={tag.members.includes(c.id)}
            onclick={() => toggleMember(c.id)}
            data-testid={`tag-candidate-${c.id}`}
          >
            <Icon name={tag.members.includes(c.id) ? 'check' : 'plus'} size={12} />
            <span>{c.label}</span>
            <span class="ltr mono faint tiny">{c.id}</span>
          </button>
        {/each}
      </div>
    {/if}
    <div class="row add-row">
      <input class="input ltr mono grow" placeholder="minecraft:logs یا آیتم دلخواه" bind:value={newMember} data-testid="tag-new-member" aria-label="شناسهٔ عضو تازه" />
      <button class="btn small" onclick={addTypedMember} disabled={app.busy} data-testid="tag-add-member">
        <Icon name="plus" size={13} /> اضافه کن
      </button>
    </div>
    {#each issues.filter((i) => i.field.startsWith('members')) as err (err.field + err.code)}
      <div class={err.severity === 'error' ? 'field-error' : 'field-warn'}><Icon name="warning" size={12} /> {err.messageFa}</div>
    {/each}

    <div class="replace-card" class:danger={tag.replace}>
      <div class="row">
        <div class="grow">
          <div class="title">جایگزینی کامل تگ (replace)</div>
          <div class="desc">
            خاموش باشه: عضوهات با تگ‌های وانیلا و بقیهٔ مادها قاطی می‌شن (پیشنهاد ما).
            روشن باشه: کل محتوای قبلی تگ پاک می‌شه و فقط همین اعضا می‌مونه — لازم نیست معمولاً.
          </div>
        </div>
        <button
          class="switch"
          role="switch"
          aria-checked={tag.replace}
          aria-label="حالت جایگزینی تگ"
          onclick={toggleReplace}
          data-testid="tag-replace"
        ></button>
      </div>
      {#if tag.replace}
        <div class="replace-warn" data-testid="tag-replace-warning">
          <Icon name="warning" size={13} />
          <span>حواست باشه! با روشن بودن replace، تگ‌های خود ماینکرفت هم پاک می‌شن. اگه فقط می‌خوای عضوهات اضافه بشن، خاموشش کن.</span>
        </div>
      {/if}
    </div>

    <div class="file-card">
      <div class="section-title">فایل خروجی توی دیتاپک / jar</div>
      <div class="ltr mono tiny file-path" data-testid="tag-file-path">{currentPath}</div>
      {#if previewJson}
        <pre class="ltr mono json-preview" data-testid="tag-json-preview">{previewJson}</pre>
      {:else}
        <div class="faint tiny">فایل این تگ بعد از ذخیره ساخته می‌شه.</div>
      {/if}
      <span class="hint">دیتاپک‌ها و تگ‌ها با فرمت نسخهٔ ۲۶٫۴٫۱ ساخته می‌شن؛ پوشهٔ data توی jar همینه.</span>
    </div>
  {/if}
</div>

<style>
  .tag-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .tag-head h3 {
    margin: 0;
    font-size: 11.5px;
    word-break: break-all;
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
  .tag-panel .field label,
  .section-title {
    font-size: 11px;
    color: var(--text-soft);
  }
  .section-title {
    font-weight: 700;
    color: var(--text);
  }
  .section-row {
    display: flex;
    justify-content: space-between;
    gap: 8px;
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
  .member-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .member-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border-radius: 99px;
    border: 1px solid rgba(255, 180, 84, 0.35);
    background: var(--accent-soft);
    color: var(--accent);
    padding: 2px 7px;
    font-size: 10px;
  }
  .candidate-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 150px;
    overflow-y: auto;
    padding: 2px;
  }
  .candidate {
    display: flex;
    align-items: center;
    gap: 6px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: rgba(0, 0, 0, 0.14);
    color: var(--text-soft);
    padding: 5px 7px;
    text-align: right;
    font-size: 10.5px;
  }
  .candidate.picked {
    border-color: rgba(102, 224, 176, 0.35);
    background: rgba(102, 224, 176, 0.07);
    color: var(--text);
  }
  .candidate .mono {
    margin-inline-start: auto;
    color: var(--faint);
  }
  .add-row {
    display: flex;
    gap: 5px;
  }
  .replace-card,
  .file-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: rgba(255, 255, 255, 0.025);
  }
  .replace-card .row {
    align-items: flex-start;
    gap: 8px;
  }
  .replace-card .title {
    font-size: 11.5px;
    font-weight: 600;
  }
  .replace-card .desc {
    font-size: 10px;
    line-height: 1.55;
    color: var(--muted);
  }
  .replace-card.danger {
    border-color: rgba(255, 120, 100, 0.35);
    background: rgba(255, 90, 70, 0.05);
  }
  .replace-warn {
    display: flex;
    align-items: flex-start;
    gap: 5px;
    padding: 6px 7px;
    border-radius: 8px;
    border: 1px solid rgba(255, 120, 100, 0.35);
    background: rgba(255, 90, 70, 0.09);
    color: #ffb1a4;
    font-size: 10.5px;
    line-height: 1.55;
  }
  .file-path {
    color: #9ecbff;
    word-break: break-all;
  }
  .json-preview {
    margin: 0;
    padding: 7px;
    border-radius: 8px;
    background: rgba(5, 9, 15, 0.55);
    border: 1px solid var(--border);
    color: var(--text-soft);
    font-size: 9.5px;
    overflow-x: auto;
    direction: ltr;
    max-height: 130px;
  }
  .tiny {
    font-size: 9.5px;
  }
</style>
