#!/usr/bin/env node
// Stage 55 gate: golden crash logs classified correctly in Persian, safe fix
// button only for safe validation-backed fixes (undoable), no safe fix for
// dependency/java/OOM/asset crashes, sanitized report bundle with no secrets
// or absolute paths, UI analyze/upload/fix/export flow.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4507;
const projectDir = '/tmp/blockia-crash-test-project';
const bundleDir = '/tmp/blockia-crash-test-out';
const fixtures = {
  missing_dependency: ['crash.missing_dependency', false],
  java_version: ['crash.java_version', false],
  out_of_memory: ['crash.out_of_memory', false],
  mod_init: ['crash.mod_init_exception', false],
  missing_asset: ['crash.missing_asset', false],
  map_color: ['crash.block_data', true]
};

async function main() {
  rmSync(projectDir, { recursive: true, force: true });
  rmSync(bundleDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--crash-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + log);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const snap0 = await snapshot();
    const a0 = snap0.crashAnalysis;
    const mapCause = a0?.causes.find((c) => c.id === 'crash.safe_fix_numeric.map_color');
    const fixtureSeedOk =
      Boolean(a0) && a0.kind === 'log' &&
      a0.causes.some((c) => c.id === 'crash.block_data') &&
      Boolean(mapCause && mapCause.safeFix && mapCause.matchedNodeLabelFa.includes('ember_block')) &&
      a0.safeFixCount >= 1 && a0.redactionCount >= 1 && a0.pathRedactionCount >= 1 &&
      a0.bundlePreview.includes('<REDACTED>') && a0.bundlePreview.includes('<PATH>') &&
      !a0.bundlePreview.includes('/home/amin') && !a0.bundlePreview.includes('sk-secret') &&
      !a0.bundlePreview.includes('ghp_') && !a0.bundlePreview.includes('/home/');

    let classificationsOk = true;
    const classified = {};
    for (const [name, [expected, hasFix]] of Object.entries(fixtures)) {
      const content = readFileSync(resolve(root, 'fixtures/crash', `${name}.log`), 'utf8');
      const res = await api('/crash/analyze', { fileName: `${name}.log`, content });
      const a = res.analysis;
      const cause = a?.causes.find((c) => c.id === expected);
      const ok = res.ok === true && Boolean(cause) && cause.titleFa.length > 5 &&
        cause.explanationFa.length > 20 && cause.guidanceFa.length >= 2 &&
        a.safeFixCount === (hasFix ? 1 : 0) &&
        a.causes.every((c) => hasFix ? true : c.safeFix === null) &&
        !a.bundlePreview.includes('sk-secret') && !a.bundlePreview.includes('/home/amin');
      classified[name] = Boolean(ok);
      if (!ok) classificationsOk = false;
    }
    const unknown = await api('/crash/analyze', { fileName: 'odd.log', content: 'unexpected widget exploded' });
    const unknownOk = unknown.ok === true && unknown.analysis.causes.some((c) => c.id === 'crash.unknown');
    const emptyReject = await api('/crash/analyze', { fileName: 'empty.log', content: '   ' });
    const bigReject = await api('/crash/analyze', { fileName: 'huge.log', content: 'x'.repeat(600 * 1024) });
    const rejectsOk = emptyReject.ok === false && bigReject.ok === false &&
      emptyReject.messageFa.includes('لاگ') && bigReject.messageFa.includes('۵۱۲');

    // Analyze map_color again, apply safe fix through Command Bus, undo restores.
    const mapLog = readFileSync(resolve(root, 'fixtures/crash/map_color.log'), 'utf8');
    const mapRes = await api('/crash/analyze', { fileName: 'map_color.log', content: mapLog });
    const mapFix = mapRes.analysis.causes.find((c) => c.safeFix)?.safeFix;
    const applied = await api('/transaction', { commands: mapFix.commands, actor: 'user', labels: null });
    const snapFixed = await snapshot();
    const blockFixed = Object.values(snapFixed.project.nodes).find((n) => n.id === 'firecraft:ember_block');
    const fixedOk = applied.ok === true && blockFixed.mapColor === 'stone' &&
      !snapFixed.validation.warnings.some((w) => w.code === 'numeric.map_color');
    const undone = await api('/undo', {});
    const snapUndone = await snapshot();
    const blockUndone = Object.values(snapUndone.project.nodes).find((n) => n.id === 'firecraft:ember_block');
    const undoOk = undone.ok === true && blockUndone.mapColor === 'weirdcolor' &&
      snapUndone.validation.warnings.some((w) => w.code === 'numeric.map_color');

    const bundleRes = await api('/crash/export', { dir: bundleDir });
    const bundleText = bundleRes.ok ? readFileSync(bundleRes.path, 'utf8') : '';
    const bundleOk =
      bundleRes.ok === true && existsSync(bundleRes.path) &&
      bundleRes.path.endsWith('crash-report.txt') &&
      bundleText.includes('# Blockia problem report') &&
      bundleText.includes('## Diagnoses') && bundleText.includes('## Sanitized log excerpt') &&
      bundleText.includes('<REDACTED>') && bundleText.includes('<PATH>') &&
      !bundleText.includes('sk-secret') && !bundleText.includes('ghp_') &&
      !bundleText.includes('/home/amin') && !bundleText.includes('/home/');

    // UI: preloaded crash-demo analysis, file upload analyze, safe fix button, bundle preview.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); localStorage.setItem('blockia.onboarded', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('crash'));
    await page.locator('[data-testid="crash-analysis"]').waitFor({ timeout: 8000 });
    const sectionText = await page.locator('[data-testid="crash-section"]').innerText();
    const causeCount = await page.locator('[data-testid^="crash-cause-"]').count();
    const bundlePreview = await page.locator('[data-testid="crash-bundle-preview"]').innerText();
    const fixBtn = page.locator('[data-testid="crash-fix-crash.safe_fix_numeric.map_color"]');
    const fixPresent = (await fixBtn.count()) > 0;
    await fixBtn.click();
    await page.waitForFunction(() => {
      const snap = window.__blockiaApp.getSnapshot();
      const block = Object.values(snap.project.nodes).find((n) => n.id === 'firecraft:ember_block');
      return block?.mapColor === 'stone';
    }, null, { timeout: 6000 });
    const fixMessage = await page.locator('[data-testid="crash-message"]').innerText();
    await api('/undo', {});
    // Upload a golden file through the real file input and analyze.
    await page.locator('[data-testid="crash-file"]').setInputFiles(resolve(root, 'fixtures/crash/out_of_memory.log'));
    await page.waitForFunction(() => document.querySelector('[data-testid="crash-input"]')?.value.includes('OutOfMemoryError'), null, { timeout: 4000 });
    await page.locator('[data-testid="crash-analyze"]').click();
    await page.waitForFunction(() => Boolean(document.querySelector('[data-testid="crash-cause-crash.out_of_memory"]')), null, { timeout: 6000 });
    const pathReject = await page.evaluate(() => !document.body.innerText.includes('/home/amin') && !document.body.innerText.includes('sk-secret'));
    const uiOk =
      sectionText.includes('تحلیل کرش و گزارش مشکل') &&
      sectionText.includes('پیش‌نمایش گزارش مشکل') &&
      causeCount >= 2 && fixPresent && fixMessage.includes('قابل برگشت') &&
      bundlePreview.includes('<REDACTED>') && bundlePreview.includes('<PATH>') &&
      pathReject && !log.includes('sk-secret');
    Object.assign(metrics, {
      fixtureSeedOk, classificationsOk, unknownOk, rejectsOk, fixedOk, undoOk, bundleOk, uiOk,
      classified, causeCount
    });
    metrics.ok = Object.entries(metrics)
      .filter(([k]) => !['ok', 'classified', 'causeCount'].includes(k))
      .every(([, v]) => v === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/crash-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
