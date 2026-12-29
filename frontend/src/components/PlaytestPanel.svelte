<script lang="ts">
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import Icon from './Icon.svelte';

  let working = $state(false);
  let message = $state('');
  let lastOk = $state<boolean | null>(null);
  const report = $derived(app.snapshot?.playtest ?? null);
  const note = $derived(app.snapshot?.playtestNoteFa ?? '');

  async function runPlaytest() {
    if (working) return;
    working = true;
    message = '';
    try {
      const res = await api.playtestRun({ dir: null, jarPath: null });
      app.handleFocus(res.snapshot);
      lastOk = res.ok;
      message = res.messageFa;
      app.notify(res.ok ? 'ok' : 'error', res.messageFa);
    } catch (err) {
      lastOk = false;
      message = 'اجرای تست کلاینت انجام نشد؛ دوباره امتحان کن.';
      app.notify('error', message, String(err));
    } finally {
      working = false;
    }
  }
</script>

<div class="panel-body" data-testid="playtest-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="export" size={18} /></span>
      <div class="grow">
        <h3>تست کلاینت و اجرای جداگانه</h3>
        <p class="hint">
          اینجا jar خروجی با دنیای تست جدا از سیوهای واقعی‌ت بررسی می‌شه. اگه مدل یا بافت گم‌شده باشه، Missing model خطا حساب
          می‌شه و تست سبز نمی‌شه. توی CI پیش‌پرواز دارایی‌های کلاینت از روی همون jar انجام می‌شه؛ اجرای گرافیکی کامل با نصب محلی
          ماینکرفت انجام می‌شه.
        </p>
      </div>
    </div>
    <p class="hint" data-testid="playtest-note">{note}</p>
    <div class="row wrap">
      <button class="btn primary small" onclick={runPlaytest} disabled={working} data-testid="playtest-run">
        {#if working}<span class="spin tiny"></span>{:else}<Icon name="play" size={12} />{/if}
        اجرای تست کلاینت
      </button>
      {#if report}
        <span class="pill" class:ok={report.state === 'passed'} class:danger={report.state !== 'passed'} data-testid="playtest-state">
          {report.state === 'passed' ? 'آماده و سالم' : 'نیاز به رفع ایراد'}
        </span>
      {/if}
    </div>
    {#if message}
      <p class="result" class:err={lastOk === false} data-testid="playtest-message">{message}</p>
    {/if}
  </section>

  {#if report && report.checks.length > 0}
    <section class="card" data-testid="playtest-checks">
      <div class="section-title">چک‌لیست کلاینت</div>
      <div class="check-list">
        {#each report.checks as check (check.id)}
          <div class="check-row" class:bad={!check.ok} data-testid={`playtest-check-${check.id}`}>
            <span class="dot" class:ok={check.ok}></span>
            <div class="grow">
              <strong>{check.labelFa}</strong>
              <div class="detail">{check.detailFa}</div>
            </div>
          </div>
        {/each}
      </div>
    </section>
    <section class="card" data-testid="playtest-world">
      <div class="section-title">دنیای تست جدا</div>
      <div class="ltr mono path" data-testid="playtest-world-path">{report.isolatedWorldPath ?? '—'}</div>
      <div class="pills">
        <span class="pill">{report.missingModels.length} مدل گم‌شده</span>
        <span class="pill">{report.missingTextures.length} بافت گم‌شده</span>
        <span class="pill ltr mono">{report.mode}</span>
      </div>
      <p class="hint">{report.summaryFa}</p>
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
  .row { display: flex; align-items: center; gap: 6px; }
  .row.wrap { flex-wrap: wrap; }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10px; white-space: nowrap; }
  .pill.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .pill.danger { border-color: rgba(255,120,120,0.45); color: #ffb0a0; }
  .result { margin: 0; font-size: 10.8px; line-height: 1.7; color: #8ff0b4; }
  .result.err { color: #ffb0a0; }
  .section-title { font-size: 12px; font-weight: 700; }
  .check-list { display: flex; flex-direction: column; gap: 5px; }
  .check-row { display: flex; align-items: flex-start; gap: 8px; padding: 6px 7px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.07); background: rgba(0,0,0,0.16); }
  .check-row.bad { border-color: rgba(255,120,120,0.35); }
  .dot { width: 9px; height: 9px; border-radius: 50%; margin-top: 3px; background: #ff8f8f; flex: 0 0 auto; }
  .dot.ok { background: #66e0b0; }
  .check-row strong { font-size: 11px; }
  .detail { font-size: 9.8px; color: var(--muted); line-height: 1.55; }
  .path { font-size: 10px; color: var(--text); direction: ltr; text-align: left; overflow-wrap: anywhere; }
</style>
