<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { DirectJavaNode, JavaDiagnostic, Node, ValidationIssue } from '../lib/types';
  import Icon from './Icon.svelte';

  let creating = $state(false);
  let newClass = $state('');
  let newPackage = $state('custom');
  let createError = $state<string | null>(null);
  let host = $state<HTMLElement | null>(null);
  let editorLoading = $state(true);
  let editorError = $state<string | null>(null);
  let sourceDraft = $state('');
  let saveError = $state<string | null>(null);
  let liveDiagnostics = $state<JavaDiagnostic[]>([]);
  let editorHandle: { getSource(): string; setSource(s: string): void; setDiagnosticLines(l: number[]): void; destroy(): void } | null = null;
  let loadedUuid = '';
  let diagnoseSeq = 0;
  let diagnoseTimer: ReturnType<typeof setTimeout> | null = null;
  let diffInfo = $state({ added: 0, removed: 0 });

  const files = $derived(
    app.sortedNodes().filter((n): n is Extract<Node, { kind: 'direct_java' }> => n.kind === 'direct_java')
  );
  const file = $derived.by<DirectJavaNode | null>(() => {
    const sel = app.selectedNode();
    if (sel && sel.kind === 'direct_java') return sel;
    return files[0] ?? null;
  });
  const preview = $derived(file ? app.snapshot?.directJavaPreview?.[file.uuid] ?? null : null);
  const issues = $derived.by<ValidationIssue[]>(() => {
    if (!file || !app.snapshot) return [];
    const v = app.snapshot.validation;
    return [...v.errors, ...v.warnings].filter((i) => i.nodeUuid === file.uuid);
  });
  const diagnostics = $derived(liveDiagnostics.length > 0 ? liveDiagnostics : preview?.diagnostics ?? []);
  const errorCount = $derived(diagnostics.filter((d) => d.severity === 'error').length);
  const dirty = $derived(Boolean(file && sourceDraft !== file.source));

  function computeDiff(base: string, next: string) {
    const a = new Set(base.split('\n').map((l) => l.trim()).filter(Boolean));
    const b = new Set(next.split('\n').map((l) => l.trim()).filter(Boolean));
    let added = 0;
    let removed = 0;
    for (const line of b) if (!a.has(line)) added += 1;
    for (const line of a) if (!b.has(line)) removed += 1;
    return { added, removed };
  }

  function runDiagnose(source: string) {
    const seq = ++diagnoseSeq;
    if (diagnoseTimer) clearTimeout(diagnoseTimer);
    diagnoseTimer = setTimeout(async () => {
      try {
        const res = await api.diagnoseJava({ source });
        if (seq !== diagnoseSeq) return;
        liveDiagnostics = res.diagnostics;
        editorHandle?.setDiagnosticLines(res.diagnostics.filter((d) => d.severity === 'error').map((d) => d.line));
      } catch {
        // Keep previous diagnostics if the bridge is briefly busy.
      }
    }, 130);
  }

  function onEditorChange(next: string) {
    sourceDraft = next;
    saveError = null;
    if (file) diffInfo = computeDiff(file.source, next);
    runDiagnose(next);
  }

  async function ensureEditor() {
    if (!file || !host) return;
    if (!editorHandle) {
      editorLoading = true;
      editorError = null;
      try {
        const mod = await import('../lib/javaEditor');
        if (!host) return;
        editorHandle = await mod.mountJavaEditor(host, file.source, onEditorChange);
      } catch (e) {
        editorError = 'بارگذاری ویرایشگر جاوا نشد؛ صفحه رو دوباره باز کن.';
        editorLoading = false;
        return;
      }
      editorLoading = false;
    }
    if (loadedUuid !== file.uuid) {
      loadedUuid = file.uuid;
      sourceDraft = file.source;
      untrack(() => {
        editorHandle?.setSource(file.source);
      });
      const lines = (preview?.diagnostics ?? []).filter((d) => d.severity === 'error').map((d) => d.line);
      editorHandle.setDiagnosticLines(lines);
      diffInfo = { added: 0, removed: 0 };
      saveError = null;
    }
  }

  $effect(() => {
    if (!file) return;
    const uuid = file.uuid;
    const rev = app.snapshot?.revision;
    void rev;
    queueMicrotask(async () => {
      await ensureEditor();
      if (uuid !== loadedUuid) return;
      if (file && sourceDraft === '' && file.source) {
        sourceDraft = file.source;
        editorHandle?.setSource(file.source);
      }
    });
  });

  onMount(() => {
    queueMicrotask(() => void ensureEditor());
  });

  onDestroy(() => {
    if (diagnoseTimer) clearTimeout(diagnoseTimer);
    editorHandle?.destroy();
    editorHandle = null;
    const w = window as unknown as { __blockiaJavaEditor?: unknown };
    if (w.__blockiaJavaEditor) w.__blockiaJavaEditor = undefined;
  });

  async function save() {
    if (!file) return;
    saveError = null;
    const next = editorHandle?.getSource() ?? sourceDraft;
    const outcome = await app.runCommand({
      cmd: 'WriteDirectJava',
      uuid: file.uuid,
      source: next,
      baseSource: file.source
    });
    if (!outcome) {
      saveError = app.errorField?.message ?? 'ذخیرهٔ فایل جاوا انجام نشد.';
      if (app.errorField?.message) liveDiagnostics = [{ line: 1, column: 1, severity: 'error', code: 'direct_java.save', messageFa: app.errorField.message, technical: app.errorField.message }];
      return;
    }
    sourceDraft = next;
    liveDiagnostics = [];
    diffInfo = { added: 0, removed: 0 };
    app.notify('ok', 'فایل جاوا ذخیره شد؛ خروجی دوباره همون فایل رو دست‌نخورده نگه می‌داره.');
  }

  async function createFile() {
    createError = null;
    const cls = newClass.trim();
    if (!cls) {
      createError = 'یه اسم کلاس انگلیسی مثل EmberHelper بنویس.';
      return;
    }
    const outcome = await app.runCommand({
      cmd: 'CreateDirectJava',
      className: cls,
      packageName: newPackage.trim() || 'custom',
      source: null
    });
    if (!outcome) {
      createError = app.errorField?.message ?? 'ساختن فایل جاوا نشد.';
      return;
    }
    const uuid = outcome.createdNodes[0];
    if (uuid) app.select(uuid, 'java');
    newClass = '';
    creating = false;
  }

  async function removeFile() {
    if (!file) return;
    const outcome = await app.runCommand({ cmd: 'DeleteNode', uuid: file.uuid });
    if (outcome) {
      app.notify('info', 'فایل جاوا حذف شد؛ با Ctrl+Z برمی‌گرده.');
      const next = files.find((f) => f.uuid !== file.uuid);
      app.select(next?.uuid ?? null);
    }
  }

  const modId = $derived(app.snapshot?.project.meta.modId ?? 'mod');
</script>

{#if !file}
  <div class="panel-body">
    <div class="empty">
      <div class="empty-art"><Icon name="java" size={38} /></div>
      <h3>هنوز فایل جاوایی نساختی</h3>
      <p>
        اگه منطق خاصی می‌خوای که با فرم و دستور ساخته نمی‌شه، یه فایل توی پوشهٔ جداگونهٔ custom بساز. کدساز هیچ‌وقت این پوشه رو
        با کد خودش قاطی نمی‌کنه و فایل تو دست‌نخورده می‌مونه.
      </p>
      <button class="btn primary" onclick={() => (creating = !creating)} data-testid="new-direct-java">
        <Icon name="plus" size={14} /> فایل جاوا تازه
      </button>
      {#if creating}
        <div class="create-card" data-testid="java-create-card">
          <div class="two-col">
            <div class="field"><label for="new-java-class">اسم کلاس</label><input id="new-java-class" class="input ltr mono" bind:value={newClass} data-testid="new-java-class" placeholder="EmberHelper" /></div>
            <div class="field"><label for="new-java-package">پکیج (زیر custom)</label><input id="new-java-package" class="input ltr mono" bind:value={newPackage} data-testid="new-java-package" placeholder="custom" /></div>
          </div>
          {#if createError}<div class="field-error" data-testid="java-create-error"><Icon name="warning" size={12} /> {createError}</div>{/if}
          <div class="row wrap">
            <button class="btn primary small" onclick={createFile} disabled={app.busy} data-testid="create-java-submit"><Icon name="check" size={13} /> بساز</button>
            <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{:else}
  <div class="java-panel" data-testid="java-section">
    <header class="java-head">
      <div class="row">
        <span class="j-ico"><Icon name="java" size={15} /></span>
        <div class="grow">
          <h3>{file.className}.java</h3>
          <div class="ltr mono faint tiny">{preview?.path}</div>
        </div>
        <button class="btn small" onclick={() => (creating = !creating)} data-testid="java-new"><Icon name="plus" size={13} /> فایل تازه</button>
        <button class="icon-btn danger" onclick={removeFile} aria-label="حذف فایل جاوا" data-testid="java-delete"><Icon name="trash" size={14} /></button>
      </div>
      <div class="java-pills">
        <span class="pill accent ltr mono">{preview?.fullPackage}</span>
        <span class="pill">{file.boundaryMarker ? 'مرز BLOCKIA-CUSTOM دارد' : 'مرز ندارد'}</span>
        <span class="pill">{preview?.lineCount ?? 0} خط</span>
        <span class="pill" class:bad={errorCount > 0}>{errorCount} خطا</span>
      </div>
    </header>

    {#if creating}
      <div class="create-card" data-testid="java-create-card">
        <div class="two-col">
          <div class="field"><label for="new-java-class">اسم کلاس</label><input id="new-java-class" class="input ltr mono" bind:value={newClass} data-testid="new-java-class" /></div>
          <div class="field"><label for="new-java-package">پکیج (زیر custom)</label><input id="new-java-package" class="input ltr mono" bind:value={newPackage} data-testid="new-java-package" /></div>
        </div>
        {#if createError}<div class="field-error" data-testid="java-create-error"><Icon name="warning" size={12} /> {createError}</div>{/if}
        <div class="row wrap">
          <button class="btn primary small" onclick={createFile} disabled={app.busy} data-testid="create-java-submit"><Icon name="check" size={13} /> بساز</button>
          <button class="btn small" onclick={() => (creating = false)}>بی‌خیال</button>
        </div>
      </div>
    {/if}

    <section class="card">
      <div class="section-title">فایل‌های دست‌ساز (پوشهٔ custom)</div>
      <div class="key-tabs">
        {#each files as f (f.uuid)}
          <button class="key-tab" class:active={f.uuid === file.uuid} data-testid="java-file-row" data-class={f.className} onclick={() => app.select(f.uuid, 'java')}>
            <span class="ltr mono">{f.className}.java</span>
          </button>
        {/each}
      </div>
    </section>

    <section class="card editor-card">
      <div class="row">
        <div class="section-title grow">ویرایشگر جاوا (CodeMirror ۶، فقط وقتی این صفحه بازه لود می‌شه)</div>
        {#if dirty}<span class="pill warn">تغییر ذخیره‌نشده: +{diffInfo.added} / -{diffInfo.removed}</span>{/if}
        <button class="btn primary small" onclick={save} disabled={app.busy || !dirty} data-testid="java-save">
          <Icon name="check" size={13} /> ذخیره با بررسی تفاوت
        </button>
      </div>
      <div class="editor-host" data-testid="java-editor-host" bind:this={host}></div>
      {#if editorLoading}<div class="hint" data-testid="java-editor-loading">دارم ویرایشگر جاوا رو لود می‌کنم…</div>{/if}
      {#if editorError}<div class="field-error" data-testid="java-editor-error">{editorError}</div>{/if}
      {#if saveError}<div class="field-error" data-testid="java-save-error"><Icon name="warning" size={12} /> {saveError}</div>{/if}
      <div class="diff-note" data-testid="java-diff-summary">
        {#if dirty}
          تفاوت با نسخهٔ ذخیره‌شده: {diffInfo.added} خط اضافه، {diffInfo.removed} خط حذف. اگه فایل از وقتی بازش کردی عوض شده باشه، ذخیره رد می‌شه تا چیزی از دست نره.
        {:else}
          همه‌چیز با نسخهٔ ذخیره‌شده یکیه.
        {/if}
      </div>
    </section>

    <section class="card diag-card" data-testid="java-diagnostics-section">
      <div class="section-title">خطاهای جاوا با شمارهٔ خط و توضیح فارسی</div>
      {#if diagnostics.length === 0}
        <div class="ok-note" data-testid="java-no-errors"><Icon name="check" size={12} /> خطای شناخته‌شده‌ای پیدا نشد.</div>
      {:else}
        {#each diagnostics as d (d.line + d.code + d.messageFa)}
          <div class={d.severity === 'error' ? 'diag-error' : 'diag-warn'} data-testid="java-diagnostic" data-line={d.line}>
            <span class="ltr mono">خط {d.line}:{d.column}</span> — {d.messageFa}
          </div>
        {/each}
      {/if}
    </section>

    <section class="card sync-card">
      <p>
        <strong>مرز کد:</strong> فایل‌های این بخش توی پوشهٔ <span class="ltr mono">custom</span> ذخیره می‌شن و کدساز هیچ‌وقت روی‌شون نمی‌نویسه.
        کلاس‌های سمت بازیکن (<span class="ltr mono">net.minecraft.client</span>) توی فایل مشترک قبول نمی‌شن تا سرور کرش نکنه.
        خروجی گرفتن دوباره هم فایل‌های تو رو دست‌نخورده نگاه می‌داره.
      </p>
    </section>

    <section class="card" data-testid="java-export-section">
      <div class="section-title">محل خروجی فایل</div>
      <div class="file-list">
        <code class="file-chip ltr mono">{preview?.path}</code>
        <code class="file-chip ltr mono">مرز: {file.boundaryMarker}</code>
      </div>
    </section>
  </div>
{/if}

<style>
  .java-panel { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; max-width: 100%; min-width: 0; overflow: hidden; }
  .create-card { display: grid; gap: 8px; margin-top: 10px; padding: 10px; border: 1px dashed var(--border-strong); border-radius: 12px; background: rgba(255,255,255,0.02); text-align: right; }
  .java-head { display: flex; flex-direction: column; gap: 8px; padding: 10px; border: 1px solid var(--border); border-radius: 14px; background: linear-gradient(145deg, rgba(255, 166, 87, 0.1), rgba(156, 123, 255, 0.06)); text-align: right; }
  .java-head h3 { margin: 0; font-size: 14px; }
  .j-ico { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 10px; background: rgba(255, 166, 87, 0.16); color: #ffd0a1; }
  .java-pills { display: flex; flex-wrap: wrap; gap: 6px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 11px; overflow-wrap: anywhere; max-width: 100%; }
  .pill.accent { border-color: rgba(255, 166, 87, 0.45); color: #ffd0a1; }
  .pill.bad { border-color: rgba(255, 107, 107, 0.55); color: #ffb1b1; }
  .pill.warn { border-color: rgba(255, 198, 109, 0.45); color: #ffe3a3; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 10px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; max-width: 100%; min-width: 0; }
  .section-title { font-size: 12.5px; font-weight: 700; }
  .hint { font-size: 11px; color: var(--muted); line-height: 1.7; }
  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .field { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .field label { font-size: 11px; color: var(--muted); }
  .field-error { display: flex; align-items: flex-start; gap: 4px; font-size: 11px; color: #ff8e8e; line-height: 1.6; overflow-wrap: anywhere; }
  .key-tabs { display: flex; flex-wrap: wrap; gap: 5px; }
  .key-tab { padding: 4px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.03); color: var(--muted); font-size: 11px; cursor: pointer; font-family: inherit; }
  .key-tab.active { border-color: rgba(255, 166, 87, 0.55); background: rgba(255, 166, 87, 0.14); color: #ffe0c4; }
  .editor-host { min-height: 220px; max-height: 360px; width: 100%; max-width: 100%; min-width: 0; overflow: hidden; direction: ltr; text-align: left; border-radius: 10px; }
  .editor-host :global(.cm-editor) { min-height: 220px; max-width: 100%; }
  .editor-host :global(.cm-line) { white-space: pre-wrap !important; overflow-wrap: anywhere !important; word-break: break-word !important; }
  .editor-host :global(.cm-content) { white-space: pre-wrap !important; width: 100% !important; max-width: 100% !important; min-width: 0 !important; box-sizing: border-box; }
  .editor-host :global(.cm-scroller) { overflow-x: hidden !important; }
  .editor-host :global(.cm-gutters) { flex-shrink: 0; }
  .java-head .tiny { overflow-wrap: anywhere; word-break: break-all; max-width: 100%; }
  .diff-note { font-size: 11px; color: var(--muted); line-height: 1.7; overflow-wrap: anywhere; }
  .diag-card { gap: 5px; }
  .ok-note { display: flex; align-items: center; gap: 5px; font-size: 11.5px; color: #b9f5d8; }
  .diag-error, .diag-warn { font-size: 11.5px; line-height: 1.7; overflow-wrap: anywhere; padding: 5px 7px; border-radius: 8px; }
  .diag-error { color: #ffb1b1; background: rgba(255, 107, 107, 0.1); border: 1px solid rgba(255, 107, 107, 0.28); }
  .diag-warn { color: #ffe3a3; background: rgba(255, 198, 109, 0.08); border: 1px solid rgba(255, 198, 109, 0.25); }
  .sync-card p { margin: 0; font-size: 11.5px; line-height: 1.8; color: var(--muted); overflow-wrap: anywhere; }
  .file-list { display: flex; flex-direction: column; gap: 4px; }
  .file-chip { display: block; width: 100%; box-sizing: border-box; padding: 5px 7px; border-radius: 8px; background: rgba(255,255,255,0.04); border: 1px solid var(--border); font-size: 10.5px; white-space: normal; overflow-wrap: anywhere; word-break: break-all; text-align: left; direction: ltr; max-width: 100%; }
  .row { display: flex; align-items: center; gap: 6px; }
  .grow { flex: 1 1 auto; min-width: 0; }
  .row.wrap { flex-wrap: wrap; }
  .btn.small { padding: 5px 9px; font-size: 11px; }
  @media (max-width: 720px) { .two-col { grid-template-columns: 1fr; } }
</style>
