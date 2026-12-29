#!/usr/bin/env node
// Stage 51 gate: kitchen-sink perf report (500+ objects) measured from real
// validation/codegen/command latency + generated sizes, budgets enforced
// (regression fails CI), Persian perf lint warnings with undoable auto-fixes.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4499;
const projectDir = '/tmp/blockia-perf-test-project';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--perf-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + serverLog);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const res = await api('/perf/report');
    const report = res.report;
    const expectedMetricIds = ['validation', 'codegen', 'command', 'generated', 'boot'];
    const reportOk =
      res.ok === true && report.projectObjects >= 500 &&
      report.metrics.length === expectedMetricIds.length &&
      expectedMetricIds.every((id) => report.metrics.some((m) => m.id === id && m.labelFa.length > 3 && m.budget > 0)) &&
      report.metrics.every((m) => m.ok === true) &&
      report.budgetOk === true &&
      report.codegenMs > 0 && report.validationMs > 0 && report.commandApplyMs > 0 &&
      report.totalGeneratedBytes > 1000 &&
      report.selectedMetric === undefined;
    // Budget regression gate: fail CI immediately if any metric is over budget.
    if (!report.budgetOk) {
      console.error('perf budget regression:', JSON.stringify(report.metrics.filter((m) => !m.ok), null, 2));
    }
    const lintOk =
      report.lint.length >= 2 &&
      report.lintOk === false &&
      report.lint.some((l) => l.code === 'perf.lint_oversized_texture' && l.fixFa.includes('۱۶') && l.autoFix === null) &&
      report.lint.some((l) => l.code === 'perf.lint_large_loot_table' && l.fixFa.includes('Ctrl+Z') && l.autoFix && l.autoFix.commands.length === 1) &&
      report.lint.every((l) => l.titleFa.length > 3 && l.messageFa.includes('«') && l.fixFa.length > 15);
    const lootLint = report.lint.find((l) => l.code === 'perf.lint_large_loot_table');
    const fixOutcome = await api('/transaction', {
      commands: lootLint.autoFix.commands,
      actor: 'user',
      labels: null
    });
    const afterFix = await api('/perf/report');
    const fixOk =
      fixOutcome.ok === true &&
      !afterFix.report.lint.some((l) => l.code === 'perf.lint_large_loot_table') &&
      afterFix.report.lint.length === report.lint.length - 1 &&
      afterFix.report.budgetOk === true;
    const undo = await api('/undo', {});
    const afterUndo = await api('/perf/report');
    const undoOk =
      undo.ok === true &&
      afterUndo.report.lint.some((l) => l.code === 'perf.lint_large_loot_table') &&
      afterUndo.report.lint.length === report.lint.length;

    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('perf'));
    await page.locator('[data-testid="perf-metrics"]').waitFor({ timeout: 8000 });
    const sectionText = await page.locator('[data-testid="perf-section"]').innerText();
    const metricRows = await page.locator('[data-testid^="perf-metric-"]').count();
    const lintCards = await page.locator('[data-testid^="perf-lint-perf."]').count();
    const budgetPill = await page.locator('[data-testid="perf-budget-pill"]').innerText();
    const lootCardText = await page.locator('[data-testid="perf-lint-perf.lint_large_loot_table"]').innerText();
    const fixBtn = page.locator('[data-testid="perf-fix-perf.lint_large_loot_table"]');
    if (await fixBtn.count()) {
      await fixBtn.click();
      await page.waitForFunction(() => !document.querySelector('[data-testid="perf-lint-perf.lint_large_loot_table"]'), null, { timeout: 8000 });
    }
    const messageText = await page.locator('[data-testid="perf-message"]').innerText();
    const uiOk =
      sectionText.includes('کارایی، بودجه‌های سیستم ضعیف و لینت مود') &&
      sectionText.includes('بودجه‌های اندازه‌گیری‌شده') &&
      sectionText.includes('پیشنهاد رفع') &&
      metricRows === expectedMetricIds.length && lintCards === report.lint.length &&
      budgetPill.includes('رد شدن') &&
      lootCardText.includes('Ctrl+Z') && lootCardText.includes('پیشنهاد رفع') &&
      messageText.includes('قابل برگشت');
    Object.assign(metrics, {
      reportOk, lintOk, fixOk, undoOk, uiOk,
      projectObjects: report.projectObjects,
      validationMs: report.validationMs,
      codegenMs: report.codegenMs,
      commandApplyMs: report.commandApplyMs,
      totalGeneratedBytes: report.totalGeneratedBytes,
      lintCount: report.lint.length,
      metrics: report.metrics
    });
    metrics.ok = Object.entries(metrics).filter(([k]) => !['ok', 'projectObjects', 'validationMs', 'codegenMs', 'commandApplyMs', 'totalGeneratedBytes', 'lintCount', 'metrics'].includes(k)).every(([, v]) => v === true) && report.budgetOk;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/perf-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok || !report.budgetOk) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
