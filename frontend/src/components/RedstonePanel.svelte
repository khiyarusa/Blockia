<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import type {
    Node,
    RedstoneComparatorMode,
    RedstoneFieldUpdate,
    RedstoneNode,
    RedstonePreset,
    ValidationIssue
  } from '../lib/types';
  import Icon from './Icon.svelte';
  import PixelSwatch from './PixelSwatch.svelte';

  const PRESETS: { id: RedstonePreset; label: string; hint: string }[] = [
    { id: 'lever', label: 'اهرم', hint: 'با راست‌کلیک روشن/خاموش می‌شه و سیگنال با قدرت دلخواه می‌ده.' },
    { id: 'button', label: 'دکمه', hint: 'با راست‌کلیک یه پالس کوتاه می‌ده و خودش برمی‌گرده.' },
    { id: 'lamp', label: 'چراغ ردستون', hint: 'با سیگنال کافی روشن می‌شه و با قطع‌شدن سیگنال خاموش.' },
    { id: 'observer', label: 'ناظر', hint: 'وقتی بلوک جلوش عوض بشه به پشتش پالس می‌ده.' }
  ];
  const MODES: { id: RedstoneComparatorMode; label: string }[] = [
    { id: 'compare', label: 'مقایسه (compare)' },
    { id: 'subtract', label: 'تفریق (subtract)' }
  ];

  let creating = $state(false);
  let newFa = $state('');
  let newEn = $state('');
  let newId = $state('');
  let newPreset = $state<RedstonePreset>('lever');
  let createError = $state<string | null>(null);

  let nameFaDraft = $state('');
  let nameEnDraft = $state('');
  let sentenceDraft = $state('');

  const redstones = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'redstone' }> => n.kind === 'redstone')
  );
  const node = $derived.by<RedstoneNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'redstone') return sel;
    return redstones[0] ?? null;
  });
  const preview = $derived(node ? app.snapshot?.redstonePreview?.[node.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!node || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === node.uuid);
  });

  function syncFrom(r: RedstoneNode | null) {
    if (!r) return;
    untrack(() => {
      nameFaDraft = r.nameFa;
      nameEnDraft = r.nameEn;
      sentenceDraft = r.behaviorSentence;
    });
  }
  $effect(() => {
    const uuid = node?.uuid;
    const rev = app.snapshot?.revision;
    void uuid;
    void rev;
    syncFrom(node);
  });

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR');
  }

  function localIssue(): ValidationIssue | null {
    const local = app.errorField;
    if (!local || !node) return null;
    return {
      code: 'command.redstone',
      severity: 'error',
      nodeUuid: node.uuid,
      path: '',
      field: local.field ?? '',
      messageFa: local.message,
      technical: '',
      fix: null
    } as ValidationIssue;
  }
  function issuesFor(field: string): ValidationIssue[] {
    const out = issues.filter((i) => i.field === field || i.field.startsWith(field + '.'));
    const local = localIssue();
    if (local && local.field === field && !out.some((i) => i.messageFa === local.messageFa)) out.push(local);
    return out;
  }

  async function setField(update: RedstoneFieldUpdate) {
    if (!node) return;
    await app.runCommand({ cmd: 'SetRedstoneField', uuid: node.uuid, update });
  }
  async function commitText(field: 'nameFa' | 'nameEn' | 'behaviorSentence') {
    if (!node) return;
    const v = sentenceDraft.trim();
    if (field === 'nameFa' && nameFaDraft.trim() === node.nameFa) return;
    if (field === 'nameEn' && nameEnDraft.trim() === node.nameEn) return;
    if (field === 'behaviorSentence' && v === node.behaviorSentence.trim()) return;
    const value = field === 'nameFa' ? nameFaDraft.trim() : field === 'nameEn' ? nameEnDraft.trim() : v;
    await setField({ field, value } as RedstoneFieldUpdate);
  }
  async function commitNumber(field: 'power' | 'pulseTicks' | 'threshold' | 'sideStrength', raw: string) {
    if (!node) return;
    const parsed = Math.round(Number(raw));
    if (!Number.isFinite(parsed) || parsed === node[field]) return;
    await setField({ field, value: parsed } as RedstoneFieldUpdate);
  }
  async function commitPreset(value: string) {
    if (!node) return;
    const preset = value as RedstonePreset;
    if (preset !== node.preset) await setField({ field: 'preset', value: preset });
  }
  async function commitMode(value: string) {
    if (!node) return;
    const mode = value as RedstoneComparatorMode;
    if (mode !== node.comparatorMode) await setField({ field: 'comparatorMode', value: mode });
  }
  async function commitPiston(value: boolean) {
    if (node && value !== node.pistonMovable) await setField({ field: 'pistonMovable', value });
  }

  async function createRedstone() {
    createError = null;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const id = newId.trim() || `${modId}:redstone`;
    const outcome = await app.runCommand({
      cmd: 'CreateRedstone',
      id,
      nameFa: newFa.trim() || 'قطعهٔ ردستون تازه',
      nameEn: newEn.trim() || 'New Redstone',
      preset: newPreset
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن قطعهٔ ردستون نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'redstone');
    newFa = '';
    newEn = '';
    newId = '';
    creating = false;
  }

  async function duplicateRedstone() {
    if (!node) return;
    const modId = app.snapshot?.project.meta.modId ?? 'mod';
    const base = node.id.split(':')[1] ?? 'redstone';
    const outcome = await app.runCommand({
      cmd: 'CreateRedstone',
      id: `${modId}:${base}_copy`,
      nameFa: `${node.nameFa} کپی`,
      nameEn: `${node.nameEn} Copy`,
      preset: node.preset
    });
    if (outcome) {
      const uuid = outcome.createdNodes[0];
      if (uuid) app.select(uuid, 'redstone');
      app.notify('info', 'کپی قطعهٔ ردستون ساخته شد؛ قابل برگشت با Ctrl+Z.');
    } else {
      app.notify('error', app.errorField?.message ?? 'ساختن کپی انجام نشد.');
    }
  }

  async function removeRedstone() {
    if (!node) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: node.uuid });
    if (outcome) {
      app.notify('info', 'قطعهٔ ردستون حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = redstones.find((r) => r.uuid !== node.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
  const pathPart = $derived(node ? node.id.split(':')[1] ?? node.id : 'redstone');
  const pascal = $derived(pathPart.split(/[/_]/).map((s) => s.charAt(0).toUpperCase() + s.slice(1)).join(''));
</script>

<div class="panel-body">
  <section class="card" data-testid="redstone-section">
    <div class="head-row">
      <span class="ico"><Icon name="redstone" size={18} /></span>
      <div class="grow">
        <h3>قطعه‌های ردستون و سیم‌کشی</h3>
        <p class="hint">
          اهرم و دکمه سیگنال ۰ تا ۱۵ می‌دن، چراغ با رسیدن سیگنال به آستانه روشن می‌شه و ناظر با عوض‌شدن بلوک جلوش پالس
          می‌ده. پیش‌نمایش سیم‌کشی افت سیگنال روی سیم و حالت مقایسه/تفریق مقایسه‌گر رو حساب می‌کنه.
        </p>
      </div>
      <button class="btn primary small" onclick={() => (creating = !creating)} data-testid="redstone-new">
        <Icon name="plus" size={13} /> قطعهٔ تازه
      </button>
    </div>
    {#if creating}
      <div class="create-card">
        <div class="grid2">
          <label>اسم فارسی <input bind:value={newFa} placeholder="اهرم اخگر" data-testid="redstone-new-fa" /></label>
          <label>اسم انگلیسی <input bind:value={newEn} placeholder="Ember Lever" data-testid="redstone-new-en" /></label>
          <label>شناسه <input class="ltr mono" bind:value={newId} placeholder={`${modId}:ember_lever`} data-testid="redstone-new-id" /></label>
          <label>نوع
            <select bind:value={newPreset} data-testid="redstone-new-preset">
              {#each PRESETS as p (p.id)}<option value={p.id}>{p.label}</option>{/each}
            </select>
          </label>
        </div>
        {#if createError}<div class="error-line"><Icon name="warning" size={12} /> {createError}</div>{/if}
        <div class="row">
          <button class="btn primary small" onclick={createRedstone} data-testid="redstone-create">
            <Icon name="check" size={13} /> بساز
          </button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}
  </section>

  {#if node}
    <section class="card" data-testid="redstone-info">
      <div class="row between">
        <div class="row">
          <span class="ico small-ico"><Icon name="redstone" size={15} /></span>
          <div>
            <b>{node.nameFa || node.nameEn || node.id}</b>
            <div class="ltr mono faint small">{node.id}</div>
          </div>
        </div>
        <div class="row">
          <button class="btn ghost small" onclick={duplicateRedstone} data-testid="redstone-duplicate">
            <Icon name="folder" size={12} /> کپی
          </button>
          <button class="btn ghost danger small" onclick={removeRedstone} data-testid="redstone-delete">
            <Icon name="trash" size={12} /> حذف
          </button>
        </div>
      </div>
      {#if preview}
        <div class="preview-card" data-testid="redstone-preview">
          <div class="row between">
            <div class="row">
              <PixelSwatch pixels={preview.texturePixels} size={16} display={44} radius={8} label="بافت" />
              <div>
                <span class="pill accent">{preview.presetLabelFa}</span>
                <p class="sentence">{preview.behaviorSentence}</p>
              </div>
            </div>
          </div>
          <div class="pills">
            <span class="pill">{preview.powerLabelFa}</span>
            <span class="pill">{preview.pistonLabelFa}</span>
            <span class="pill ltr mono">power {fa(preview.sourceOutput)}/15</span>
            <span class="pill">آستانه {fa(preview.threshold)}</span>
          </div>
          <div class="wire-box" data-testid="redstone-wire">
            <div class="wire-title">افت سیگنال روی سیم (فاصله ۰ تا ۱۵ بلوک)</div>
            <div class="wire-bars ltr">
              {#each preview.wirePoints as pt (pt.distance)}
                <div class="wire-col" title={`فاصله ${pt.distance}: قدرت ${pt.strength}`}>
                  <div class="wire-bar-track">
                    <div class="wire-bar" style={`height:${(pt.strength / 15) * 100}%`}></div>
                  </div>
                  <span>{fa(pt.distance)}</span>
                </div>
              {/each}
            </div>
          </div>
          <div class="comparator-row" data-testid="redstone-comparator-values">
            <span class="pill">حالت فعال: {preview.comparatorModeLabelFa}</span>
            <span class="pill ok ltr mono">خروجی فعال {fa(preview.comparatorActiveOut)}</span>
            <span class="pill ltr mono">مقایسه {fa(preview.comparatorCompareOut)}</span>
            <span class="pill ltr mono">تفریق {fa(preview.comparatorSubtractOut)}</span>
          </div>
          {#each preview.limitsFa as limit}
            <p class="hint">• {limit}</p>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card">
      <div class="section-title">تنظیم قطعهٔ «{node.nameFa || node.nameEn || node.id}»</div>
      <div class="grid2">
        <label>اسم فارسی
          <input bind:value={nameFaDraft} onchange={() => commitText('nameFa')} data-testid="redstone-name-fa" />
        </label>
        <label>اسم انگلیسی
          <input bind:value={nameEnDraft} onchange={() => commitText('nameEn')} data-testid="redstone-name-en" />
        </label>
        <label>نوع قطعه
          <select value={node.preset} onchange={(e) => commitPreset(e.currentTarget.value)} data-testid="redstone-preset-select">
            {#each PRESETS as p (p.id)}<option value={p.id}>{p.label}</option>{/each}
          </select>
        </label>
        <label>حالت مقایسه‌گر (پیش‌نمایش سیم)
          <select value={node.comparatorMode} onchange={(e) => commitMode(e.currentTarget.value)} data-testid="redstone-comparator">
            {#each MODES as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
          </select>
        </label>
        <label>قدرت سیگنال منبع (۰ تا ۱۵)
          <input type="number" min="0" max="15" value={node.power}
            onchange={(e) => commitNumber('power', e.currentTarget.value)} data-testid="redstone-power" />
          {#each issuesFor('power') as issue}<span class="field-error">{issue.messageFa}</span>{/each}
        </label>
        <label>آستانهٔ روشن‌شدن چراغ (۰ تا ۱۵)
          <input type="number" min="0" max="15" value={node.threshold}
            onchange={(e) => commitNumber('threshold', e.currentTarget.value)} data-testid="redstone-threshold" />
          {#each issuesFor('threshold') as issue}<span class="field-error">{issue.messageFa}</span>{/each}
        </label>
        <label>مدت پالس (۱ تا ۲۰۰ تیک)
          <input type="number" min="1" max="200" value={node.pulseTicks}
            onchange={(e) => commitNumber('pulseTicks', e.currentTarget.value)} data-testid="redstone-pulse" />
          {#each issuesFor('pulseTicks') as issue}<span class="field-error">{issue.messageFa}</span>{/each}
        </label>
        <label>سیگنال کناری مقایسه‌گر (۰ تا ۱۵)
          <input type="number" min="0" max="15" value={node.sideStrength}
            onchange={(e) => commitNumber('sideStrength', e.currentTarget.value)} data-testid="redstone-side" />
          {#each issuesFor('sideStrength') as issue}<span class="field-error">{issue.messageFa}</span>{/each}
        </label>
      </div>
      <label class="check-row">
        <input type="checkbox" checked={node.pistonMovable}
          onchange={(e) => commitPiston(e.currentTarget.checked)} data-testid="redstone-piston" />
        پیستون بتونه این بلوک رو جابه‌جا کنه
        {#each issuesFor('pistonMovable') as issue}<span class="field-error">{issue.messageFa}</span>{/each}
      </label>
      <label>جملهٔ رفتار (به زبان آدمیزاد)
        <textarea rows="2" bind:value={sentenceDraft} onchange={() => commitText('behaviorSentence')} data-testid="redstone-sentence"></textarea>
        {#each issuesFor('behaviorSentence') as issue}<span class="field-error">{issue.messageFa}</span>{/each}
      </label>
      {#each PRESETS as p (p.id)}
        {#if p.id === node.preset}<p class="hint">{p.hint}</p>{/if}
      {/each}
      {#if issues.length}
        <div class="issues" data-testid="redstone-issues">
          {#each issues as issue (issue.code + issue.field + issue.messageFa)}
            <div class:err={issue.severity === 'error'} class="issue-line">
              <Icon name="warning" size={11} /> {issue.messageFa}
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <section class="card" data-testid="redstone-files">
      <div class="section-title">فایل‌های خروجی این قطعه</div>
      <div class="file-list ltr mono">
        <span>src/main/java/com/blockia/{modId}/block/{pascal}Block.java</span>
        <span>src/main/java/com/blockia/{modId}/registry/ModRedstoneBlocks.java</span>
        <span>assets/{modId}/blockstates/{pathPart}.json</span>
        <span>assets/{modId}/models/block/{pathPart}.json</span>
        <span>assets/{modId}/textures/block/{pathPart}.png</span>
        <span>data/{modId}/loot_table/blocks/{pathPart}.json</span>
      </div>
    </section>
  {:else}
    <section class="card"><p class="hint">هنوز قطعهٔ ردستونی نداری؛ از دکمهٔ «قطعهٔ تازه» یکی بساز.</p></section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(255,90,70,0.16); color: #ff8f7a; flex: 0 0 auto; }
  .ico.small-ico { width: 28px; height: 28px; border-radius: 8px; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 11px; line-height: 1.75; color: var(--muted); }
  .small { font-size: 10.5px; }
  .row { display: flex; align-items: center; gap: 7px; }
  .row.between { justify-content: space-between; }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10.5px; white-space: nowrap; }
  .pill.accent { border-color: rgba(255,120,96,0.45); color: #ffb3a3; }
  .pill.ok { border-color: rgba(95,220,140,0.45); color: #8ff0b4; }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
  label { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--muted); }
  input, select, textarea { padding: 6px 8px; border-radius: 9px; border: 1px solid var(--border); background: rgba(0,0,0,0.25); color: var(--text); font-size: 11.5px; font-family: inherit; }
  textarea { resize: vertical; line-height: 1.7; }
  .create-card { display: flex; flex-direction: column; gap: 8px; padding: 9px; border-radius: 11px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.03); }
  .preview-card { display: flex; flex-direction: column; gap: 8px; padding: 9px; border-radius: 11px; border: 1px solid rgba(255,120,96,0.22); background: rgba(255,120,96,0.05); }
  .sentence { margin: 3px 0 0; font-size: 11px; line-height: 1.75; }
  .wire-box { display: flex; flex-direction: column; gap: 4px; padding: 7px; border-radius: 9px; background: rgba(0,0,0,0.22); }
  .wire-title { font-size: 10.5px; color: var(--muted); text-align: right; }
  .wire-bars { display: flex; align-items: flex-end; gap: 3px; height: 68px; }
  .wire-col { flex: 1 1 0; display: flex; flex-direction: column; align-items: center; gap: 2px; height: 100%; min-width: 0; }
  .wire-bar-track { flex: 1 1 auto; width: 100%; display: flex; align-items: flex-end; background: rgba(255,255,255,0.04); border-radius: 4px; overflow: hidden; }
  .wire-bar { width: 100%; min-height: 2px; background: linear-gradient(180deg, #ffd27a, #ff5a3c); border-radius: 3px 3px 0 0; }
  .wire-col span { font-size: 8.5px; color: var(--muted); }
  .comparator-row { display: flex; flex-wrap: wrap; gap: 5px; }
  .check-row { flex-direction: row; align-items: center; gap: 6px; font-size: 11px; color: var(--text); }
  .field-error { font-size: 10px; color: #ffb0b0; line-height: 1.6; }
  .error-line { display: flex; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0b0; font-size: 10.5px; }
  .issues { display: flex; flex-direction: column; gap: 4px; }
  .issue-line { display: flex; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,198,109,0.28); background: rgba(255,198,109,0.06); color: #ffc66d; font-size: 10.5px; line-height: 1.6; }
  .issue-line.err { border-color: rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0b0; }
  .file-list { display: flex; flex-direction: column; gap: 3px; font-size: 9px; color: var(--muted); direction: ltr; text-align: left; overflow-wrap: anywhere; }
  .btn.ghost { background: transparent; }
  .btn.ghost.danger { color: #ffb0b0; border-color: rgba(255,110,110,0.35); }
  .section-title { font-size: 12px; font-weight: 700; }
  @media (max-width: 1100px) { .grid2 { grid-template-columns: 1fr; } }
</style>
