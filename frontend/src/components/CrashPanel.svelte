<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import Icon from './Icon.svelte';

  let fileName = $state('latest.log');
  let content = $state('');
  let working = $state<string | null>(null);
  let message = $state('');
  let lastOk = $state<boolean | null>(null);
  let bundlePath = $state('');

  const analysis = $derived(app.snapshot?.crashAnalysis ?? null);

  async function loadFile(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    fileName = file.name;
    content = await file.text();
  }

  async function analyzeLog() {
    if (working) return;
    working = 'analyze';
    message = '';
    try {
      const res = await api.crashAnalyze({ fileName: fileName.trim() || 'pasted-log', content });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'تحلیل لاگ انجام نشد؛ دوباره امتحان کن.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }

  async function applyFix(index: number) {
    const cause = analysis?.causes[index];
    if (!cause?.safeFix || working) return;
    working = `fix-${index}`;
    message = '';
    try {
      const outcome = await app.runTransaction(cause.safeFix.commands);
      if (!outcome) {
        lastOk = false;
        message = app.errorField?.message ?? 'اعمال پیشنهاد امن انجام نشد.';
        return;
      }
      lastOk = true;
      message = `پیشنهاد امن «${cause.safeFix.labelFa}» اعمال شد؛ با Ctrl+Z قابل برگشته.`;
      app.notify('ok', message);
    } finally {
      working = null;
    }
  }

  async function exportBundle() {
    if (working) return;
    working = 'bundle';
    message = '';
    try {
      const res = await api.crashExportBundle({ dir: null });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      bundlePath = res.path ?? '';
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'ذخیرهٔ گزارش مشکل انجام نشد.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }
</script>

<div class="panel-body" data-testid="crash-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="crash" size={18} /></span>
      <div class="grow">
        <h3>تحلیل کرش و گزارش مشکل</h3>
        <p class="hint">
          فایل crash-report یا latest.log سرور/بازی رو بده تا دلیل خطا رو به فارسی توضیح بده. پیشنهاد رفع فقط وقتی دکمه‌اش میاد که
          امن و قابل برگشت باشه و از مسیر فرمان‌ها رد بشه. گزارش مشکل خودش مسیرهای شخصی و توکن‌ها رو پاک می‌کنه.
        </p>
      </div>
      {#if analysis}
        <div class="row">
          <span class="pill ltr mono">{analysis.fileName}</span>
          <span class="pill">{fa(analysis.sizeBytes)} بایت</span>
        </div>
      {/if}
    </div>
    <div class="input-row">
      <label class="file-pick">
        <Icon name="folder" size={13} /> انتخاب فایل لاگ
        <input type="file" accept=".log,.txt,.crash,text/plain" onchange={loadFile} data-testid="crash-file" />
      </label>
      <input class="ltr mono grow" bind:value={fileName} placeholder="latest.log" aria-label="اسم فایل لاگ" data-testid="crash-file-name" />
    </div>
    <textarea
      class="log-input ltr mono"
      rows="5"
      bind:value={content}
      placeholder="یا متن چند خط آخر crash-report / latest.log را اینجا بچسبان…"
      aria-label="متن لاگ"
      data-testid="crash-input"
    ></textarea>
    <div class="row wrap">
      <button class="btn primary small" onclick={analyzeLog} disabled={working !== null || !content.trim()} data-testid="crash-analyze">
        {#if working === 'analyze'}<span class="spin tiny"></span>{:else}<Icon name="search" size={12} />{/if}
        تحلیل لاگ
      </button>
      {#if analysis}
        <button class="btn small" onclick={exportBundle} disabled={working !== null} data-testid="crash-export-bundle">
          {#if working === 'bundle'}<span class="spin tiny"></span>{:else}<Icon name="save" size={12} />{/if}
          ذخیرهٔ گزارش مشکل (پاک‌شده)
        </button>
        <span class="pill ok">{fa(analysis.safeFixCount)} پیشنهاد امن</span>
        <span class="pill">مسیرهای پاک‌شده: {fa(analysis.pathRedactionCount)}</span>
        <span class="pill">توکن‌های پاک‌شده: {fa(analysis.redactionCount)}</span>
      {/if}
    </div>
    {#if bundlePath}
      <span class="ltr mono bundle-path" data-testid="crash-bundle-path">{bundlePath}</span>
    {/if}
    {#if message}
      <p class="result" class:err={lastOk === false} data-testid="crash-message">{message}</p>
    {/if}
  </section>

  {#if analysis}
    <section class="card" data-testid="crash-analysis">
      <div class="section-title">نتیجهٔ تحلیل ({fa(analysis.causes.length)} دلیل)</div>
      <p class="summary" data-testid="crash-summary">{analysis.summaryFa}</p>
      <div class="cause-list">
        {#each analysis.causes as cause, i (cause.id + ':' + i)}
          <div class="cause-card" data-testid={`crash-cause-${cause.id}`}>
            <div class="row between">
              <div class="row">
                <span class="pill" class:warn={cause.severity === 'warning'} class:danger={cause.severity === 'error'}>
                  {cause.severity === 'error' ? 'خطا' : 'هشدار'}
                </span>
                <strong>{cause.titleFa}</strong>
              </div>
              {#if cause.matchedNodeLabelFa}
                <span class="pill">{cause.matchedNodeLabelFa}</span>
              {/if}
            </div>
            <p class="hint">{cause.explanationFa}</p>
            <ul class="guide">
              {#each cause.guidanceFa as line (line)}
                <li>{line}</li>
              {/each}
            </ul>
            {#if cause.safeFix}
              <div class="fix-row">
                <button
                  class="btn small primary"
                  onclick={() => applyFix(i)}
                  disabled={working !== null}
                  data-testid={`crash-fix-${cause.id}`}
                >
                  <Icon name="check" size={12} /> {cause.safeFix.labelFa}
                </button>
                <span class="hint">فقط مقدار مشکل‌دار رو عوض می‌کنه؛ با Ctrl+Z برمی‌گرده.</span>
              </div>
            {/if}
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="crash-bundle-card">
      <div class="section-title">پیش‌نمایش گزارش مشکل</div>
      <p class="hint">این همون متنیه که ذخیره می‌شه؛ مسیرهای شخصی و مقدارهای حساس قبلش با &lt;PATH&gt; و &lt;REDACTED&gt; عوض شدن.</p>
      <pre class="bundle ltr mono" data-testid="crash-bundle-preview">{analysis.bundlePreview}</pre>
    </section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: start; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(255,120,100,0.14); color: #ffab9f; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 10.8px; line-height: 1.7; color: var(--muted); }
  .summary { margin: 0; font-size: 11px; line-height: 1.75; color: var(--text); }
  .input-row { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .file-pick { position: relative; display: inline-flex; align-items: center; gap: 5px; padding: 6px 9px; border-radius: 9px; border: 1px solid var(--border); background: rgba(0,0,0,0.2); font-size: 10.5px; cursor: pointer; }
  .file-pick input { position: absolute; inset: 0; opacity: 0; cursor: pointer; width: 100%; }
  .grow { flex: 1 1 auto; min-width: 0; }
  input[type='text'], input:not([type]) { padding: 6px 8px; border-radius: 9px; border: 1px solid var(--border); background: rgba(0,0,0,0.25); color: var(--text); font-size: 11px; }
  .log-input { width: 100%; padding: 8px; border-radius: 10px; border: 1px solid var(--border); background: rgba(0,0,0,0.28); color: var(--text); font-size: 9.5px; line-height: 1.55; direction: ltr; text-align: left; resize: vertical; }
  .row { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .row.between { justify-content: space-between; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10px; white-space: nowrap; }
  .pill.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .pill.warn { border-color: rgba(255,198,109,0.4); color: #ffc98a; }
  .pill.danger { border-color: rgba(255,130,110,0.45); color: #ffb0a0; }
  .cause-list { display: flex; flex-direction: column; gap: 7px; }
  .cause-card { display: flex; flex-direction: column; gap: 5px; padding: 8px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.16); }
  .cause-card strong { font-size: 11px; }
  .guide { margin: 0; padding-inline-start: 18px; font-size: 10.3px; line-height: 1.75; color: var(--muted); }
  .fix-row { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .bundle { margin: 0; padding: 8px; border-radius: 9px; background: rgba(0,0,0,0.28); border: 1px solid rgba(255,255,255,0.06); font-size: 8.5px; line-height: 1.55; max-height: 220px; overflow: auto; white-space: pre-wrap; direction: ltr; text-align: left; }
  .bundle-path { font-size: 9px; color: var(--muted); direction: ltr; text-align: left; overflow-wrap: anywhere; }
  .small { font-size: 10.5px; }
  .result { margin: 0; font-size: 10.8px; line-height: 1.7; color: #8ff0b4; }
  .result.err { color: #ffb0a0; }
  .section-title { font-size: 12px; font-weight: 700; }
</style>
