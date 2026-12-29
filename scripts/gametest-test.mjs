#!/usr/bin/env node
// Stage 54 gate: GameTest-style plan for kitchen-sink mod maps failures to
// IR objects in Persian, harness generated outside user jar (asserted), UI.
import { spawn } from 'node:child_process';
import { mkdirSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4504;
const exportDir = '/tmp/blockia-gametest-export';
const projectDir = '/tmp/blockia-gametest-test-project';

function walk(dir) {
  const out = [];
  for (const e of readdirSync(dir)) {
    const p = join(dir, e);
    if (statSync(p).isDirectory()) out.push(...walk(p));
    else out.push(relative(exportDir, p));
  }
  return out;
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--gametest-demo', '--project-dir', projectDir],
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
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const res = await api('/gametest/report');
    const r = res.report;
    const kinds = new Set(r.tests.map((t) => t.nodeKind));
    const planOk =
      res.ok === true && r.total >= 4 && r.total === r.tests.length &&
      ['block', 'mob', 'machine', 'loot_table'].every((k) => kinds.has(k)) &&
      r.allPassed === false && r.passed === 0 && r.failed === r.total &&
      r.tests.every((t) => t.titleFa.length > 5 && t.assertionFa.includes(t.nodeId) &&
        t.failureFa.includes(t.nodeId) && t.failureFa.includes(t.nodeNameFa) &&
        t.failureFa.includes('رد شد')) &&
      r.harnessExcludedFromJar === true &&
      r.harnessFile === 'gametest/BlockiaGameTests.java' &&
      r.harnessSource.includes('FabricGameTest') && r.harnessSource.includes('@GameTest') &&
      r.harnessSource.includes('NOT part of the user export jar') &&
      r.harnessSource.includes('TEST_COUNT = ' + r.total) &&
      r.summaryFa.length > 10;
    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true, loader: 'fabric' });
    const files = walk(exportDir);
    const noHarnessInExport = exp.ok === true && files.length > 10 &&
      !files.some((f) => /(^|\/)gametest\/|BlockiaGameTests/i.test(f));

    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); localStorage.setItem('blockia.onboarded', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_furnace');
      window.__blockiaApp.openScreen('gametests');
    });
    await page.locator('[data-testid="gametest-tests"]').waitFor({ timeout: 8000 });
    const sectionText = await page.locator('[data-testid="gametest-section"]').innerText();
    const testCards = await page.locator('[data-testid^="gametest-test-"]').count();
    const excludedText = await page.locator('[data-testid="gametest-excluded"]').innerText();
    const sourceText = await page.locator('[data-testid="gametest-harness-source"]').innerText();
    const machineCard = await page.locator('[data-testid^="gametest-test-machine_"]').innerText();
    const uiOk =
      sectionText.includes('تست‌های درون‌دنیایی (GameTest)') &&
      sectionText.includes('تست‌ها به‌ازای شیءهای IR') &&
      testCards === r.total && excludedText.includes('حذف می‌شه') &&
      sourceText.includes('@GameTest') && sourceText.includes('NOT part of the user export jar') &&
      machineCard.includes('ماشین') && machineCard.includes('ember_furnace');
    Object.assign(metrics, { planOk, noHarnessInExport, uiOk, total: r.total, kinds: [...kinds], exportFileCount: files.length });
    metrics.ok = planOk && noHarnessInExport && uiOk;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/gametest-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
