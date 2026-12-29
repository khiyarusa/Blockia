<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import Icon from './Icon.svelte';

  let working = $state<string | null>(null);
  let message = $state('');
  let lastOk = $state<boolean | null>(null);
  let format = $state<'zip' | 'folder'>('zip');

  const view = $derived(app.snapshot?.share ?? null);
  const files = $derived(view?.files ?? []);
  const templates = $derived(view?.templates ?? []);

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }
  function kb(size: number): string {
    return `${(size / 1024).toFixed(1)} KB`;
  }

  async function exportShare() {
    if (working) return;
    working = 'export';
    message = '';
    try {
      const res = await api.shareExport({ dir: null, format });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'ساختن بستهٔ اشتراک انجام نشد.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }

  async function applyTemplate(id: string) {
    if (working) return;
    working = `tpl-${id}`;
    message = '';
    try {
      const res = await api.templateApply({ templateId: id });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'اعمال قالب انجام نشد.';
      app.notify('error', message, String(err));
    } finally {
      working = null;
    }
  }
</script>

<div class="panel-body" data-testid="share-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="share" size={18} /></span>
      <div class="grow">
        <h3>اشتراک‌گذاری پروژه و قالب‌های آماده</h3>
        <p class="hint">
          قبل از خروجی، دقیقاً ببین چه فایل‌هایی داخل بستهٔ اشتراک می‌رن. توکن‌ها، فایل‌های پشتیبان و چیزهای مخفی هیچ‌وقت وارد
          بسته نمی‌شن. قالب‌های پایین هم اصلی و متعلق به تیم بلاکیان و با یه تراکنش قابل برگشت اعمال می‌شن.
        </p>
      </div>
    </div>
    {#if view}
      <p class="summary" data-testid="share-summary">{view.summaryFa}</p>
      <div class="pills">
        <span class="pill ok">{fa(files.length)} فایل در بسته</span>
        <span class="pill">{fa(templates.length)} قالب اصلی</span>
        {#if view.lastExportFormat}
          <span class="pill ltr mono">{view.lastExportFormat}</span>
        {/if}
      </div>
    {/if}
  </section>

  {#if view}
    <section class="card" data-testid="share-inclusion">
      <div class="section-title">پیش‌نمایش فایل‌های داخل بسته</div>
      <div class="file-list">
        {#each files as file (file.path)}
          <div class="file-row" data-testid="share-file-row">
            <span class="kind ltr mono">{file.kind}</span>
            <div class="grow">
              <div class="ltr mono path">{file.path}</div>
              <div class="reason">{file.reasonFa}</div>
            </div>
            <div class="meta ltr mono">
              <span>{kb(file.size)}</span>
              <small>{file.hash}</small>
            </div>
          </div>
        {/each}
      </div>
      <div class="excluded" data-testid="share-excluded">
        <div class="section-title small-title">چیزهایی که عمداً داخل بسته نیستن</div>
        {#each view.excludedNotesFa as note (note)}
          <div class="excluded-line"><Icon name="shield" size={12} /> {note}</div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="share-export">
      <div class="section-title">ساختن بستهٔ اشتراک</div>
      <div class="row wrap">
        <button
          class="pill pick"
          class:active-pick={format === 'zip'}
          onclick={() => (format = 'zip')}
          data-testid="share-format-zip"
        >فایل zip</button>
        <button
          class="pill pick"
          class:active-pick={format === 'folder'}
          onclick={() => (format = 'folder')}
          data-testid="share-format-folder"
        >پوشه برای git</button>
        <button class="btn primary small" onclick={exportShare} disabled={working !== null} data-testid="share-export-btn">
          {#if working === 'export'}<span class="spin tiny"></span>{:else}<Icon name="export" size={13} />{/if}
          بساز ({format === 'zip' ? 'zip' : 'پوشه'})
        </button>
      </div>
      <p class="hint">
        خروجی zip یه فایل قابل فرستادن می‌سازه؛ خروجی پوشه‌ای کنارش .gitignore می‌ذاره تا راحت توی git بذاریش. فایل project.json رو
        می‌شه مستقیم توی بلاکیا باز کرد.
      </p>
      {#if view.lastExportPath}
        <div class="result-line" data-testid="share-last-path">
          <Icon name="check" size={12} /> <span class="ltr mono">{view.lastExportPath}</span>
        </div>
      {/if}
    </section>

    <section class="card" data-testid="share-templates">
      <div class="section-title">گالری قالب‌های اصلی بلاکیا</div>
      <p class="hint">
        این قالب‌ها رو خود تیم بلاکیا از صفر ساخته؛ بافت‌هاشون اصلی و با مجوز CC0 هستن و هیچ فایل مال ماینکرفت ندارن. هر قالب با یه
        تراکنش اعمال می‌شه و با Ctrl+Z کامل برمی‌گرده.
      </p>
      <div class="template-grid">
        {#each templates as tpl (tpl.id)}
          <div class="template-card" data-testid={`share-template-${tpl.id}`}>
            <div class="tpl-head">
              <span class="swatch" style:background={tpl.accentHex}></span>
              <div class="grow">
                <strong>{tpl.nameFa}</strong>
                <div class="ltr mono faint">{tpl.id}</div>
              </div>
            </div>
            <p class="hint">{tpl.descriptionFa}</p>
            <div class="pills">
              <span class="pill">{fa(tpl.nodeCount)} شیء</span>
              <span class="pill ok">مالکیت پاک</span>
            </div>
            <span class="prov">{tpl.provenanceFa}</span>
            <button
              class="btn small"
              onclick={() => applyTemplate(tpl.id)}
              disabled={working !== null}
              data-testid={`share-template-apply-${tpl.id}`}
            >
              {#if working === `tpl-${tpl.id}`}<span class="spin tiny"></span>{:else}<Icon name="plus" size={12} />{/if}
              اعمال قالب
            </button>
          </div>
        {/each}
      </div>
      {#if message}
        <p class="result" class:err={lastOk === false} data-testid="share-message">{message}</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(160,220,255,0.14); color: #a9dcff; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 10.8px; line-height: 1.7; color: var(--muted); }
  .summary { margin: 0; font-size: 11px; line-height: 1.75; color: var(--text); }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10px; white-space: nowrap; }
  .pill.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .pill.pick { cursor: pointer; font-family: inherit; }
  .pill.active-pick { border-color: rgba(110,224,200,0.45); color: #9df0e0; background: rgba(110,224,200,0.08); }
  .file-list { display: flex; flex-direction: column; gap: 5px; }
  .file-row { display: flex; align-items: center; gap: 8px; padding: 6px 7px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.07); background: rgba(0,0,0,0.16); }
  .kind { font-size: 8.5px; color: var(--muted); width: 43px; flex: 0 0 auto; text-align: left; }
  .path { font-size: 10px; color: var(--text); direction: ltr; text-align: left; overflow-wrap: anywhere; }
  .reason { font-size: 9.5px; color: var(--muted); line-height: 1.55; margin-top: 2px; }
  .meta { display: flex; flex-direction: column; align-items: flex-end; gap: 1px; font-size: 8.5px; color: var(--muted); flex: 0 0 auto; direction: ltr; }
  .excluded { display: flex; flex-direction: column; gap: 4px; padding: 8px; border-radius: 9px; border: 1px solid rgba(110,200,255,0.26); background: rgba(110,200,255,0.05); }
  .excluded-line { display: flex; align-items: center; gap: 5px; font-size: 10px; line-height: 1.6; color: #b9e0ff; }
  .row { display: flex; align-items: center; gap: 6px; }
  .row.wrap { flex-wrap: wrap; }
  .small { font-size: 10.5px; }
  .result-line { display: flex; align-items: center; gap: 5px; font-size: 10px; color: #8ff0b4; }
  .template-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 7px; }
  .template-card { display: flex; flex-direction: column; gap: 6px; padding: 8px; border-radius: 11px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.16); }
  .tpl-head { display: flex; align-items: center; gap: 6px; }
  .swatch { width: 24px; height: 24px; border-radius: 7px; flex: 0 0 auto; border: 1px solid rgba(255,255,255,0.16); }
  .tpl-head strong { font-size: 11px; }
  .tpl-head .faint { font-size: 8.5px; color: var(--muted); }
  .prov { font-size: 9px; color: var(--muted); line-height: 1.6; }
  .result { margin: 0; font-size: 10.8px; line-height: 1.7; color: #8ff0b4; }
  .result.err { color: #ffb0a0; }
  .section-title { font-size: 12px; font-weight: 700; }
  .small-title { font-size: 10.5px; color: #b9e0ff; }
  @media (max-width: 1100px) { .template-grid { grid-template-columns: 1fr; } }
</style>
