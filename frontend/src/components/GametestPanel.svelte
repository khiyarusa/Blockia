<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { GameTestReport } from '../lib/types';
  import Icon from './Icon.svelte';

  let report = $state<GameTestReport | null>(null);
  let loading = $state(false);
  let message = $state('');

  async function load() {
    loading = true;
    try {
      const res = await api.gametestReport();
      report = res.report;
      message = res.messageFa;
    } catch (err) {
      message = 'گرفتن گزارش تست درون‌دنیایی نشد؛ دوباره امتحان کن.';
      app.notify('error', message, String(err));
    } finally {
      loading = false;
    }
  }
  onMount(load);

  function fa(n: number): string {
    return n.toLocaleString('fa-IR');
  }
  const kindLabel: Record<string, string> = {
    block: 'بلوک',
    mob: 'موجود',
    machine: 'ماشین',
    loot_table: 'جدول لوت'
  };
  function stateLabel(t: { passed: boolean }): string {
    if (t.passed) return 'قبول شد';
    if (!app.snapshot?.boot || app.snapshot.boot.state === 'idle') return 'در انتظار تست سرور';
    return 'رد شد';
  }
</script>

<div class="panel-body" data-testid="gametest-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="gametest" size={18} /></span>
      <div class="grow">
        <h3>تست‌های درون‌دنیایی (GameTest)</h3>
        <p class="hint">
          برای هر بلوک، موجود، ماشین و جدول لوت یه تست واقعی توی دنیا برنامه‌ریزی می‌شه: گذاشتن بلوک، احضار موجود، اجرای ماشین و
          بررسی لوت. هارنس تست جدا ساخته می‌شه و هیچ‌وقت داخل jar خروجی کاربر نمی‌ره؛ اگه تستی رد بشه، خطا به همون شیء IR با اسم
          فارسی وصل می‌شه.
        </p>
      </div>
      <button class="btn small" onclick={load} disabled={loading} data-testid="gametest-refresh">
        {#if loading}<span class="spin tiny"></span>{:else}<Icon name="refresh" size={12} />{/if}
        تازه‌سازی نتیجه‌ها
      </button>
    </div>
    {#if report}
      <div class="pills" data-testid="gametest-pills">
        <span class="pill ltr mono">{fa(report.total)} تست</span>
        <span class="pill ok">{fa(report.passed)} قبول</span>
        <span class="pill" class:danger={report.failed > 0} class:warn={report.failed === 0 && !report.allPassed}>{fa(report.failed)} رد</span>
        <span class="pill ok" data-testid="gametest-excluded">
          {report.harnessExcludedFromJar ? 'هارنس از jar خروجی حذف می‌شه' : 'هشدار: هارنس داخل jar'}
        </span>
      </div>
      <p class="summary" data-testid="gametest-summary">{report.summaryFa}</p>
    {/if}
  </section>

  {#if report}
    <section class="card" data-testid="gametest-tests">
      <div class="section-title">تست‌ها به‌ازای شیءهای IR ({fa(report.total)})</div>
      {#if report.tests.length === 0}
        <p class="hint">این پروژه بلوک، موجود، ماشین یا جدول لوت نداره که تست درون‌دنیایی بسازه.</p>
      {:else}
        <div class="test-list">
          {#each report.tests as t (t.id)}
            <div class="test-card" class:pass={t.passed} data-testid={`gametest-test-${t.id}`}>
              <div class="row between">
                <div class="row">
                  <span class="pill">{kindLabel[t.nodeKind] ?? t.nodeKind}</span>
                  <strong>{t.titleFa}</strong>
                </div>
                <span class="pill" class:ok={t.passed} class:danger={!t.passed && app.snapshot?.boot?.state !== 'idle'}>
                  {stateLabel(t)}
                </span>
              </div>
              <div class="ltr mono meta">{t.nodeId} · {t.id}</div>
              <p class="hint">{t.assertionFa}</p>
              {#if !t.passed && app.snapshot?.boot && app.snapshot.boot.state !== 'idle'}
                <div class="failure" data-testid={`gametest-failure-${t.id}`}>
                  <Icon name="warning" size={12} /> {t.failureFa}
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
      {#if message}
        <p class="hint" data-testid="gametest-message">{message}</p>
      {/if}
    </section>

    <section class="card" data-testid="gametest-harness">
      <div class="row between">
        <div>
          <div class="section-title">فایل هارنس تولیدشده</div>
          <span class="ltr mono meta">{report.harnessFile}</span>
        </div>
        <span class="pill ok">فقط برای CI و بوت — بیرون از jar</span>
      </div>
      <pre class="source ltr mono" data-testid="gametest-harness-source">{report.harnessSource}</pre>
    </section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: start; }
  .head-row { display: flex; align-items: center; gap: 10px; }
  .ico { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: rgba(140,220,190,0.14); color: #9fe6cc; flex: 0 0 auto; }
  .grow { flex: 1 1 auto; min-width: 0; }
  h3 { margin: 0 0 3px; font-size: 14px; }
  .hint { margin: 0; font-size: 10.8px; line-height: 1.7; color: var(--muted); }
  .summary { margin: 0; font-size: 11px; line-height: 1.75; color: var(--text); }
  .pills { display: flex; flex-wrap: wrap; gap: 5px; }
  .pill { padding: 3px 8px; border-radius: 999px; border: 1px solid var(--border); background: rgba(255,255,255,0.04); font-size: 10px; white-space: nowrap; }
  .pill.ok { border-color: rgba(95,220,140,0.4); color: #8ff0b4; }
  .pill.warn { border-color: rgba(255,198,109,0.4); color: #ffc98a; }
  .pill.danger { border-color: rgba(255,130,110,0.45); color: #ffb0a0; }
  .test-list { display: flex; flex-direction: column; gap: 6px; }
  .test-card { display: flex; flex-direction: column; gap: 4px; padding: 8px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.16); }
  .test-card.pass { border-color: rgba(95,220,140,0.28); }
  .row { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .row.between { justify-content: space-between; }
  .test-card strong { font-size: 10.8px; }
  .meta { font-size: 8.8px; color: var(--muted); direction: ltr; text-align: left; overflow-wrap: anywhere; }
  .failure { display: flex; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,110,110,0.4); background: rgba(255,110,110,0.08); color: #ffb0a0; font-size: 10px; line-height: 1.6; }
  .source { margin: 0; padding: 8px; border-radius: 9px; background: rgba(0,0,0,0.28); border: 1px solid rgba(255,255,255,0.06); font-size: 8.5px; line-height: 1.55; max-height: 210px; overflow: auto; white-space: pre-wrap; direction: ltr; text-align: left; }
  .small { font-size: 10.5px; }
  .section-title { font-size: 12px; font-weight: 700; }
</style>
