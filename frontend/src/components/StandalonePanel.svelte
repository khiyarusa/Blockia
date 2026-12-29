<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { StandaloneView } from '../lib/types';
  import Icon from './Icon.svelte';

  let view = $state<StandaloneView | null>(null);
  let busy = $state<'export' | 'boot' | null>(null);
  let error = $state<string | null>(null);
  let showAllFiles = $state(false);

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }

  async function refresh() {
    try {
      view = await api.standalonePreview();
      error = null;
    } catch (err) {
      error = 'گرفتن پیش‌نمایش بسته‌های تنها انجام نشد؛ دوباره امتحان کن.';
      console.error(err);
    }
  }

  onMount(refresh);

  async function exportPacks(confirm: boolean) {
    if (busy) return;
    busy = 'export';
    error = null;
    try {
      const res = await api.standaloneExport({ dir: null, confirmOverwrite: confirm });
      app.handleFocus(res.snapshot);
      view = res.snapshot.standalone;
      app.notify(res.ok ? 'ok' : 'info', res.messageFa);
      if (!res.ok && res.snapshot.standalone.lastDir) {
        // A second click asks for explicit overwrite confirmation.
        error = 'پوشه از قبل پر است؛ برای نوشتن دوباره دکمه را با تأیید بزن.';
      }
    } catch (err) {
      error = 'نوشتن بسته‌های تنها انجام نشد؛ دوباره امتحان کن.';
      app.notify('error', error, String(err));
    } finally {
      busy = null;
    }
  }

  async function bootPacks() {
    if (busy) return;
    busy = 'boot';
    error = null;
    try {
      const res = await api.standaloneBoot({ timeoutSecs: 180 });
      app.handleFocus(res.snapshot);
      view = res.snapshot.standalone;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      error = 'تست سرور وانیلا شروع نشد؛ دوباره امتحان کن.';
      app.notify('error', error, String(err));
    } finally {
      busy = null;
    }
  }

  const datapackFiles = $derived(view?.datapackFiles ?? []);
  const resourcepackFiles = $derived(view?.resourcepackFiles ?? []);
  const warnings = $derived(view?.warnings ?? []);
  const capabilities = $derived(view?.capabilities ?? []);
  const boot = $derived(view?.boot ?? null);
  const warningCount = $derived(warnings.length);
  const dpShown = $derived(showAllFiles ? datapackFiles : datapackFiles.slice(0, 14));
  const rpShown = $derived(showAllFiles ? resourcepackFiles : resourcepackFiles.slice(0, 14));
</script>

<div class="panel-body">
  <section class="card hero" data-testid="standalone-section">
    <div class="head-row">
      <span class="ico"><Icon name="export" size={18} /></span>
      <div class="grow">
        <h3>دیتاپک و ریسورس‌پک تنها</h3>
        <p class="hint">
          این خروجی فقط بخش داده‌ای پروژه‌ست که بازی وانیلا می‌فهمه: بدون جاوا و بدون مود. هرچی بدون مود کار نمی‌کنه
          پایین با دلیل صادقانه نوشته می‌شه و بی‌صدا حذف نمی‌شه.
        </p>
      </div>
    </div>
    <div class="pins">
      <span class="pill accent ltr mono">Minecraft {app.snapshot?.project.meta.target.minecraft ?? '26.4.1'}</span>
      <span class="pill ltr mono">data {fa(view?.datapackFormat ?? 129)}</span>
      <span class="pill ltr mono">resource {fa(view?.resourcepackFormat ?? 104)}</span>
      <span class="pill">ماشین v1.0.0</span>
      <span class="pill warn">{fa(warningCount)} هشدار</span>
    </div>
    {#if error}
      <div class="error-line" data-testid="standalone-error"><Icon name="warning" size={12} /> {error}</div>
    {/if}
  </section>

  {#if view}
    <section class="card summary-card" data-testid="standalone-summary">
      <div class="row between">
        <span class="section-title">خلاصهٔ بسته‌ها</span>
        <div class="row wrap">
          <button
            class="btn primary small"
            onclick={() => exportPacks(Boolean(view?.lastDir))}
            disabled={busy !== null}
            data-testid="standalone-export"
          >
            <Icon name="save" size={13} /> {busy === 'export' ? 'در حال نوشتن…' : 'تولید بسته‌ها'}
          </button>
          <button
            class="btn small"
            onclick={bootPacks}
            disabled={busy !== null}
            data-testid="standalone-boot"
          >
            <Icon name="play" size={13} /> {busy === 'boot' ? 'در حال تست سرور…' : 'تست روی سرور وانیلا'}
          </button>
        </div>
      </div>
      <p class="summary" data-testid="standalone-summary-text">{view.summaryFa}</p>
      <p class="provenance" data-testid="standalone-provenance">{view.provenanceFa}</p>
      <div class="pills">
        <span class="pill accent ltr mono">{view.datapackZipName}</span>
        <span class="pill accent ltr mono">{view.resourcepackZipName}</span>
      </div>
      {#if view.lastMessageFa}
        <p class="last-msg" class:ok={view.lastOk} data-testid="standalone-last-message">{view.lastMessageFa}</p>
      {/if}
      {#if boot && boot.state && boot.state !== 'idle'}
        <div class="boot-card" data-testid="standalone-boot-result">
          <div class="row wrap">
            <span class="pill {boot.state === 'passed' ? 'ok' : boot.state === 'failed' ? 'danger' : 'warn'}">
              <Icon name={boot.state === 'passed' ? 'check' : 'info'} size={11} />
              {boot.state === 'passed' ? 'تست وانیلا سبز' : boot.state === 'failed' ? 'تست وانیلا مشکل داشت' : 'در حال تست…'}
            </span>
            <span class="faint small">{fa(boot.durationMs)} میلی‌ثانیه</span>
          </div>
          <p class="hint" data-testid="standalone-boot-message">{boot.messageFa}</p>
          <div class="checks">
            <span class="check-chip" class:pass={boot.doneSeen}>بالا آمدن سرور <b>{boot.doneSeen ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.datapackEnabled}>فعال شدن دیتاپک <b>{boot.datapackEnabled ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.reloaded}>reload <b>{boot.reloaded ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.advancementsLoaded}>لود دستاوردها <b>{boot.advancementsLoaded ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.enchantmentsOk}>طلسم واقعی <b>{boot.enchantmentsOk ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.featuresOk}>فیچر واقعی <b>{boot.featuresOk ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.dimensionsOk}>بعد سفارشی <b>{boot.dimensionsOk ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.cleanLog}>لاگ تمیز <b>{boot.cleanLog ? '✓' : '✕'}</b></span>
            <span class="check-chip" class:pass={boot.cleanShutdown}>خاموشی تمیز <b>{boot.cleanShutdown ? '✓' : '✕'}</b></span>
          </div>
        </div>
      {/if}
    </section>

    <section class="card" data-testid="standalone-capabilities">
      <div class="section-title">چی توی بستهٔ تنها کار می‌کنه و چی مود لازم داره</div>
      <div class="cap-list">
        {#each capabilities as cap (cap.id)}
          <div class="cap-row" class:off={!cap.supported} data-capability={cap.id}>
            <span class="pill {cap.supported ? 'ok' : 'danger'}">
              {cap.supported ? 'دیتاپک/ریسورس‌پک' : 'فقط با مود'}
            </span>
            <div class="cap-text">
              <b>{cap.labelFa}</b>
              <span>{cap.detailFa}</span>
            </div>
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="standalone-warning-list">
      <div class="row between">
        <span class="section-title">هشدارهای صادقانه ({fa(warningCount)})</span>
        <span class="faint small">هر مورد دلیل دقیقش کنارشه</span>
      </div>
      {#if warnings.length}
        <ul class="warn-list">
          {#each warnings as w (w.code + w.subject + w.messageFa)}
            <li>
              <span class="code ltr mono">{w.code}</span>
              <span class="reason">{w.messageFa}</span>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="hint">هیچ هشداری نیست؛ همهٔ داده‌های پروژه با وانیلا سازگارن.</p>
      {/if}
    </section>

    <section class="card" data-testid="standalone-files">
      <div class="row between">
        <span class="section-title">فایل‌های خروجی</span>
        <button class="btn ghost small" onclick={() => (showAllFiles = !showAllFiles)}>
          {showAllFiles ? 'کمتر نشون بده' : 'همه رو نشون بده'}
        </button>
      </div>
      <div class="file-cols">
        <div class="file-col">
          <div class="col-head"><Icon name="folder" size={13} /> دیتاپک <span class="pill">{fa(datapackFiles.length)}</span></div>
          <ul class="file-list">
            {#each dpShown as f (f.path)}
              <li><span class="kind ltr mono">{f.kind}</span><span class="ltr mono path">{f.path}</span></li>
            {/each}
          </ul>
          {#if !showAllFiles && datapackFiles.length > dpShown.length}
            <span class="faint small">و {fa(datapackFiles.length - dpShown.length)} فایل دیگه…</span>
          {/if}
        </div>
        <div class="file-col">
          <div class="col-head"><Icon name="folder" size={13} /> ریسورس‌پک <span class="pill">{fa(resourcepackFiles.length)}</span></div>
          <ul class="file-list">
            {#each rpShown as f (f.path)}
              <li><span class="kind ltr mono">{f.kind}</span><span class="ltr mono path">{f.path}</span></li>
            {/each}
          </ul>
          {#if !showAllFiles && resourcepackFiles.length > rpShown.length}
            <span class="faint small">و {fa(resourcepackFiles.length - rpShown.length)} فایل دیگه…</span>
          {/if}
        </div>
      </div>
    </section>
  {:else}
    <section class="card"><span class="hint">در حال آماده‌کردن پیش‌نمایش بسته‌ها…</span></section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(255,180,84,0.16); color: var(--accent); flex: 0 0 auto; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .grow { flex: 1 1 auto; min-width: 0; }
  .hint { margin: 0; font-size: 11.5px; line-height: 1.8; color: var(--muted); }
  .small { font-size: 11px; }
  .pins, .pills { display: flex; flex-wrap: wrap; gap: 6px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 11px; white-space: nowrap; }
  .pill.accent { border-color: rgba(255,180,84,0.45); color: #ffd7a1; }
  .pill.warn { border-color: rgba(255,198,109,0.45); color: #ffc66d; }
  .pill.ok { border-color: rgba(95,220,140,0.5); color: #8ff0b4; }
  .pill.danger { border-color: rgba(255,110,110,0.5); color: #ffb0b0; }
  .row { display: flex; align-items: center; gap: 8px; }
  .row.between { justify-content: space-between; }
  .row.wrap { flex-wrap: wrap; }
  .section-title { font-size: 12.5px; font-weight: 700; }
  .summary { margin: 0; font-size: 11.5px; line-height: 1.8; }
  .provenance { margin: 0; padding: 7px 8px; border-radius: 10px; border: 1px dashed rgba(156,123,255,0.35); background: rgba(156,123,255,0.08); color: #d8c8ff; font-size: 11px; line-height: 1.8; }
  .last-msg { margin: 0; font-size: 11px; color: #ffc66d; line-height: 1.7; }
  .last-msg.ok { color: #8ff0b4; }
  .error-line { display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-radius: 9px; border: 1px solid rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0b0; font-size: 11px; }
  .boot-card { display: flex; flex-direction: column; gap: 6px; padding: 8px; border-radius: 10px; border: 1px solid rgba(95,220,140,0.25); background: rgba(95,220,140,0.05); }
  .checks { display: flex; flex-wrap: wrap; gap: 5px; }
  .check-chip { display: inline-flex; align-items: center; gap: 4px; padding: 2px 7px; border-radius: 999px; border: 1px solid rgba(255,110,110,0.35); background: rgba(255,110,110,0.06); color: #ffb0b0; font-size: 10.5px; }
  .check-chip.pass { border-color: rgba(95,220,140,0.4); background: rgba(95,220,140,0.07); color: #8ff0b4; }
  .cap-list { display: flex; flex-direction: column; gap: 5px; max-height: 230px; overflow: auto; }
  .cap-row { display: flex; align-items: flex-start; gap: 7px; padding: 6px 7px; border-radius: 9px; background: rgba(255,255,255,0.03); }
  .cap-row.off { opacity: 0.86; }
  .cap-text { display: flex; flex-direction: column; gap: 2px; font-size: 11px; line-height: 1.7; }
  .cap-text span { color: var(--muted); }
  .warn-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 5px; max-height: 250px; overflow: auto; }
  .warn-list li { display: flex; flex-direction: column; gap: 2px; padding: 6px 8px; border-radius: 9px; border: 1px solid rgba(255,198,109,0.25); background: rgba(255,198,109,0.06); font-size: 11px; }
  .code { font-size: 9.5px; color: #ffc66d; opacity: 0.85; direction: ltr; text-align: right; }
  .reason { line-height: 1.75; }
  .file-cols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 8px; }
  .file-col { display: flex; flex-direction: column; gap: 5px; min-width: 0; overflow: hidden; }
  .col-head { display: flex; align-items: center; gap: 5px; font-size: 11.5px; font-weight: 700; }
  .file-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 3px; max-height: 190px; overflow: auto; }
  .file-list li { display: flex; align-items: flex-start; gap: 5px; padding: 4px 6px; border-radius: 8px; background: rgba(255,255,255,0.03); font-size: 10px; min-width: 0; }
  .kind { padding: 1px 5px; border-radius: 5px; background: rgba(255,180,84,0.14); color: #ffd7a1; flex: 0 0 auto; }
  .path { flex: 1 1 0; min-width: 0; white-space: normal; overflow-wrap: anywhere; word-break: break-all; line-height: 1.45; color: var(--muted); }
  .btn.ghost { background: transparent; }
  @media (max-width: 1100px) {
    .file-cols { grid-template-columns: 1fr; }
  }
</style>
