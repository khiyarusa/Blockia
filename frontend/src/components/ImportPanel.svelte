<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { ImportPlan } from '../lib/types';
  import Icon from './Icon.svelte';

  let busy = $state(false);
  let error = $state<string | null>(null);
  const report = $derived(app.snapshot?.importReport ?? null);
  const plan = $derived(report?.plan ?? null);

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  async function openFile(file: File) {
    busy = true;
    error = null;
    try {
      const bytes = new Uint8Array(await file.arrayBuffer());
      let binary = '';
      for (let i = 0; i < bytes.length; i += 1) binary += String.fromCharCode(bytes[i]);
      const dataBase64 = btoa(binary);
      const res = await api.importAnalyze({ fileName: file.name, dataBase64 });
      app.handleFocus(res.snapshot);
      app.notify(res.ok ? 'info' : 'error', res.messageFa);
      if (!res.ok) error = res.messageFa;
    } catch (err) {
      error = 'خواندن فایل انجام نشد؛ دوباره امتحان کن.';
      app.notify('error', error, String(err));
    } finally {
      busy = false;
    }
  }

  async function onPick(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (file) await openFile(file);
    input.value = '';
  }

  async function applyImport(p: ImportPlan) {
    if (busy) return;
    busy = true;
    try {
      const outcome = await app.runCommand({ cmd: 'ImportDatapack', plan: p });
      if (outcome) app.notify('info', 'آرشیو وارد پروژه شد؛ با Ctrl+Z یا دکمهٔ برگشت قابل کم‌کردنه.');
    } finally {
      busy = false;
    }
  }
</script>

<div class="panel-body">
  <section class="card" data-testid="import-section">
    <div class="head-row">
      <span class="ico"><Icon name="import" size={18} /></span>
      <div class="grow">
        <h3>ورود آرشیو مود، دیتاپک یا ریسورس‌پک</h3>
        <p class="hint">
          فایل zip یا jar خودت رو انتخاب کن. محتوا فقط خونده می‌شه، هیچ کدی اجرا نمی‌شه و مسیرهای ناامن یا فایل‌های خیلی
          بزرگ رد می‌شن. هرچی قابل نگاشت به پروژه باشه به شیءهای قابل ویرایش تبدیل می‌شه؛ بقیه صادقانه توی گزارش می‌مونه.
        </p>
      </div>
      <label class="btn primary small file-btn">
        <Icon name="upload" size={13} />
        {busy ? 'در حال خواندن…' : 'انتخاب فایل'}
        <input type="file" accept=".zip,.jar" onchange={onPick} disabled={busy} data-testid="import-file" />
      </label>
    </div>
    {#if error}
      <div class="error-line" data-testid="import-error"><Icon name="warning" size={12} /> {error}</div>
    {/if}
    {#if report && !report.ok}
      <div class="error-line" data-testid="import-reject"><Icon name="warning" size={12} /> {report.messageFa}</div>
    {/if}
  </section>

  {#if plan}
    <section class="card summary-card" data-testid="import-report">
      <div class="section-title">گزارش ورود «{plan.fileName}»</div>
      <p>{plan.summaryFa}</p>
      <div class="pills">
        <span class="pill accent">{plan.sourceKind}</span>
        {#if plan.packFormat !== null}<span class="pill">pack_format: {fa(plan.packFormat)}</span>{/if}
        <span class="pill">{fa(plan.items.length)} آیتم</span>
        <span class="pill">{fa(plan.recipes.length)} دستور ساخت</span>
        <span class="pill">{fa(plan.tags.length)} تگ</span>
        <span class="pill">{fa(plan.lang.length)} متن زبان</span>
        <span class="pill warn">{fa(plan.unmapped.length)} نگاشت‌نشده</span>
      </div>
      <p class="provenance" data-testid="import-provenance">{plan.provenance}</p>
      <div class="row wrap">
        <button class="btn primary small" onclick={() => applyImport(plan)} disabled={busy} data-testid="import-apply">
          <Icon name="check" size={13} /> وارد پروژه کن (قابل برگشت)
        </button>
      </div>
    </section>

    <section class="card" data-testid="import-mapped-section">
      <div class="section-title">چیزهایی که قابل ویرایش می‌شن</div>
      {#if plan.items.length || plan.recipes.length || plan.tags.length || plan.lang.length}
        <div class="grid-list">
          {#each plan.items as item (item.id)}
            <div class="mapped-row"><span class="kind">آیتم</span><span class="ltr mono">{item.id}</span><span class="grow faint">{item.nameFa}</span></div>
          {/each}
          {#each plan.recipes as r (r.id)}
            <div class="mapped-row"><span class="kind">دستور ساخت</span><span class="ltr mono">{r.id}</span><span class="grow faint ltr mono">{r.result} × {fa(r.resultCount)}</span></div>
          {/each}
          {#each plan.tags as t (t.id)}
            <div class="mapped-row"><span class="kind">تگ</span><span class="ltr mono">{t.id}</span><span class="grow faint">{fa(t.members.length)} عضو</span></div>
          {/each}
          {#each plan.lang.slice(0, 8) as l (l.key)}
            <div class="mapped-row"><span class="kind">زبان</span><span class="ltr mono">{l.key}</span><span class="grow faint">{l.fa || l.en}</span></div>
          {/each}
        </div>
      {:else}
        <p class="hint">هیچ شیء قابل ویرایشی توی این آرشیو پیدا نشد؛ فقط گزارش موند.</p>
      {/if}
    </section>

    {#if plan.unmapped.length}
      <section class="card" data-testid="import-unmapped-section">
        <div class="section-title">نگاشت‌نشده‌ها (هیچ‌کدوم بی‌صدا حذف نشدن)</div>
        <ul class="unmapped-list" data-testid="import-unmapped-list">
          {#each plan.unmapped as u (u.path)}
            <li>
              <span class="ltr mono path">{u.path}</span>
              <span class="reason">{u.reasonFa}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(156,123,255,0.16); color: #cbb7ff; flex: 0 0 auto; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .grow { flex: 1 1 auto; min-width: 0; }
  .hint { margin: 0; font-size: 11.5px; line-height: 1.8; color: var(--muted); }
  .file-btn { position: relative; overflow: hidden; cursor: pointer; }
  .file-btn input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  .section-title { font-size: 12.5px; font-weight: 700; }
  .pills { display: flex; flex-wrap: wrap; gap: 6px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 11px; }
  .pill.accent { border-color: rgba(156,123,255,0.45); color: #d8c8ff; }
  .pill.warn { border-color: rgba(255,198,109,0.45); color: #ffc66d; }
  .summary-card p { margin: 0; font-size: 11.5px; line-height: 1.8; }
  .provenance { padding: 7px 8px; border-radius: 10px; border: 1px dashed rgba(156,123,255,0.35); background: rgba(156,123,255,0.08); color: #d8c8ff; }
  .grid-list { display: flex; flex-direction: column; gap: 4px; max-height: 190px; overflow: auto; }
  .mapped-row { display: flex; align-items: center; gap: 6px; padding: 5px 7px; border-radius: 9px; background: rgba(255,255,255,0.03); font-size: 11px; }
  .kind { padding: 2px 6px; border-radius: 6px; background: rgba(156,123,255,0.16); color: #d8c8ff; white-space: nowrap; }
  .unmapped-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 5px; max-height: 220px; overflow: auto; }
  .unmapped-list li { display: flex; flex-direction: column; gap: 2px; padding: 6px 8px; border-radius: 9px; border: 1px solid rgba(255,198,109,0.25); background: rgba(255,198,109,0.06); font-size: 11px; }
  .path { color: #ffd79a; overflow-wrap: anywhere; word-break: break-all; direction: ltr; text-align: right; }
  .reason { color: var(--muted); line-height: 1.7; }
  .error-line { display: flex; align-items: center; gap: 5px; font-size: 11.5px; color: #ff8e8e; }
  .row { display: flex; align-items: center; gap: 6px; }
  .row.wrap { flex-wrap: wrap; }
  .btn.small { padding: 5px 9px; font-size: 11px; }
</style>
