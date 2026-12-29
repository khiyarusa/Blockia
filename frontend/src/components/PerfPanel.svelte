<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '../lib/state.svelte';
  import { api } from '../lib/bridge';
  import type { LintIssue, PerfReport } from '../lib/types';
  import Icon from './Icon.svelte';

  let report = $state<PerfReport | null>(null);
  let message = $state('');
  let loading = $state(false);
  let working = $state<string | null>(null);
  let lastOk = $state<boolean | null>(null);

  async function load() {
    loading = true;
    try {
      const res = await api.perfReport();
      report = res.report;
      message = res.messageFa;
    } catch (err) {
      message = 'گرفتن گزارش کارایی نشد؛ دوباره امتحان کن.';
      app.notify('error', message, String(err));
    } finally {
      loading = false;
    }
  }

  onMount(load);

  function fa(n: number): string {
    return Number(n).toLocaleString('fa-IR', { maximumFractionDigits: 2 });
  }

  function metricPct(value: number, budget: number): number {
    if (budget <= 0) return 0;
    return Math.min(100, Math.max(2, Math.round((value / budget) * 100)));
  }

  function metricLabel(m: { value: number; unit: string }): string {
    if (m.unit === 'KB') return `${fa(m.value / 1024)} مگابایت`;
    return `${fa(m.value)} ${m.unit}`;
  }

  async function applyLintFix(lint: LintIssue) {
    if (!lint.autoFix || working) return;
    working = lint.code;
    try {
      const outcome = await app.runTransaction(lint.autoFix.commands);
      if (!outcome) {
        lastOk = false;
        message = app.errorField?.message ?? 'اعمال پیشنهاد انجام نشد.';
        return;
      }
      const doneMsg = `پیشنهاد «${lint.autoFix.labelFa}» اعمال شد؛ با Ctrl+Z قابل برگشته.`;
      lastOk = true;
      app.notify('ok', doneMsg);
      await load();
      message = doneMsg;
    } finally {
      working = null;
    }
  }
</script>

<div class="panel-body" data-testid="perf-section">
  <section class="card">
    <div class="head-row">
      <span class="ico"><Icon name="speed" size={18} /></span>
      <div class="grow">
        <h3>کارایی، بودجه‌های سیستم ضعیف و لینت مود</h3>
        <p class="hint">
          اندازه‌گیری‌ها روی همین پروژه انجام می‌شن: زمان اعتبارسنجی، ساخت کد، اجرای فرمان، حجم فایل‌های تولیدی و زمان آخرین بوت
          واقعی سرور. هر بودجه‌ای رد بشه قرمز می‌شه و اسکریپت CI هم با شکست مواجه می‌شه. هشدارهای lint با پیشنهاد رفع فارسی و
          دکمهٔ رفع قابل برگشت میان.
        </p>
      </div>
      <button class="btn small" onclick={load} disabled={loading} data-testid="perf-refresh">
        {#if loading}<span class="spin tiny"></span>{:else}<Icon name="refresh" size={12} />{/if}
        اندازه‌گیری دوباره
      </button>
    </div>
    {#if report}
      <div class="pills" data-testid="perf-pills">
        <span class="pill ltr mono">{fa(report.projectObjects)} شیء</span>
        <span class="pill" class:ok={report.budgetOk} class:danger={!report.budgetOk} data-testid="perf-budget-pill">
          {report.budgetOk ? 'همهٔ بودجه‌ها رد شدن' : 'یه بودجه رد شده'}
        </span>
        <span class="pill" class:ok={report.lintOk} class:warn={!report.lintOk} data-testid="perf-lint-pill">
          {report.lintOk ? 'بدون هشدار lint' : `${fa(report.lint.length)} هشدار lint`}
        </span>
        {#if report.bootDurationMs}
          <span class="pill ltr mono">boot {fa(report.bootDurationMs)} ms</span>
        {/if}
      </div>
      <p class="summary" data-testid="perf-summary">{report.summaryFa}</p>
    {/if}
  </section>

  {#if report}
    <section class="card" data-testid="perf-metrics">
      <div class="section-title">بودجه‌های اندازه‌گیری‌شده</div>
      <div class="metric-list">
        {#each report.metrics as metric (metric.id)}
          <div class="metric-row" class:bad={!metric.ok} data-testid={`perf-metric-${metric.id}`}>
            <div class="metric-head">
              <strong>{metric.labelFa}</strong>
              <span class="value ltr mono" class:bad={!metric.ok}>{metricLabel(metric)}</span>
            </div>
            <div class="bar-track">
              <div class="bar" class:bad={!metric.ok} style={`width:${metricPct(metric.value, metric.budget)}%`}></div>
            </div>
            <div class="metric-foot">
              <span>بودجه: {metric.budgetLabelFa}</span>
              <span class:bad={!metric.ok}>{metric.ok ? 'رد شد' : 'از حد رد شد'}</span>
            </div>
            <small>{metric.noteFa}</small>
          </div>
        {/each}
      </div>
    </section>

    <section class="card" data-testid="perf-lint-section">
      <div class="section-title">هشدارهای lint مود ({fa(report.lint.length)})</div>
      {#if report.lint.length === 0}
        <p class="hint">هیچ تلهٔ کارایی شناخته‌شده‌ای توی این پروژه پیدا نشد.</p>
      {:else}
        <div class="lint-list">
          {#each report.lint as lint (lint.code + (lint.nodeUuid ?? ''))}
            <div class="lint-card" data-testid={`perf-lint-${lint.code}`}>
              <div class="row between">
                <div class="row">
                  <span class="pill warn">هشدار کارایی</span>
                  <strong>{lint.titleFa}</strong>
                </div>
                <span class="ltr mono faint">{lint.code}</span>
              </div>
              <p class="hint">{lint.messageFa}</p>
              <div class="fix-box">
                <div class="fix-label"><Icon name="info" size={12} /> پیشنهاد رفع:</div>
                <p>{lint.fixFa}</p>
              </div>
              {#if lint.autoFix}
                <button
                  class="btn small"
                  onclick={() => applyLintFix(lint)}
                  disabled={working !== null}
                  data-testid={`perf-fix-${lint.code}`}
                >
                  {#if working === lint.code}<span class="spin tiny"></span>{:else}<Icon name="check" size={12} />{/if}
                  {lint.autoFix.labelFa}
                </button>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
      {#if message}
        <p class="result" class:err={lastOk === false} data-testid="perf-message">{message}</p>
      {/if}
    </section>

    <section class="card" data-testid="perf-breakdown">
      <div class="section-title">ریزهٔ حجم فایل‌های تولیدی</div>
      <div class="pills">
        <span class="pill ltr mono">data {fa(report.generatedDataBytes / 1024)} KB</span>
        <span class="pill ltr mono">assets {fa(report.generatedAssetBytes / 1024)} KB</span>
        <span class="pill ltr mono">total {fa(report.totalGeneratedBytes / 1024)} KB</span>
      </div>
      <p class="hint">این عددها از خروجی واقعی codegen همین پروژه گرفته شدن، نه از حدس و تخمین.</p>
    </section>
  {/if}
</div>

<style>
  .panel-body { display: flex; flex-direction: column; gap: 10px; padding-bottom: 10px; overflow-y: auto; }
  .card { display: flex; flex-direction: column; gap: 8px; padding: 11px; border: 1px solid var(--border); border-radius: 14px; background: rgba(255,255,255,0.025); text-align: right; }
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
  .metric-list { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
  .metric-row { display: flex; flex-direction: column; gap: 4px; padding: 8px; border-radius: 10px; border: 1px solid rgba(95,220,140,0.25); background: rgba(95,220,140,0.04); }
  .metric-row.bad { border-color: rgba(255,130,110,0.45); background: rgba(255,130,110,0.06); }
  .metric-head { display: flex; justify-content: space-between; gap: 6px; align-items: baseline; }
  .metric-head strong { font-size: 10.8px; }
  .value { font-size: 10px; color: #9fe6cc; }
  .value.bad, .bad { color: #ffb0a0; }
  .bar-track { height: 6px; border-radius: 999px; background: rgba(0,0,0,0.3); overflow: hidden; }
  .bar { height: 100%; border-radius: 999px; background: linear-gradient(90deg, #5fdc8c, #9fe6cc); }
  .bar.bad { background: linear-gradient(90deg, #ff7a5a, #ffb0a0); }
  .metric-foot { display: flex; justify-content: space-between; font-size: 9px; color: var(--muted); }
  .metric-row small { font-size: 9px; color: var(--muted); line-height: 1.55; }
  .lint-list { display: flex; flex-direction: column; gap: 7px; }
  .lint-card { display: flex; flex-direction: column; gap: 6px; padding: 8px; border-radius: 10px; border: 1px solid rgba(255,198,109,0.3); background: rgba(255,198,109,0.045); }
  .row { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
  .row.between { justify-content: space-between; }
  .lint-card strong { font-size: 11px; }
  .faint { color: var(--muted); font-size: 8.5px; }
  .fix-box { padding: 6px 8px; border-radius: 8px; background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.06); }
  .fix-label { display: flex; align-items: center; gap: 4px; font-size: 9.5px; color: #b9e0ff; margin-bottom: 2px; }
  .fix-box p { margin: 0; font-size: 10px; line-height: 1.7; color: var(--muted); }
  .small { font-size: 10.5px; }
  .result { margin: 0; font-size: 10.8px; line-height: 1.7; color: #8ff0b4; }
  .result.err { color: #ffb0a0; }
  .section-title { font-size: 12px; font-weight: 700; }
  @media (max-width: 1100px) { .metric-list { grid-template-columns: 1fr; } }
</style>
