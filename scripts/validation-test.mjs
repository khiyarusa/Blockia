#!/usr/bin/env node
// Stage 10 gate: validation panel grouped by object, Persian explanations,
// field links focus the exact field, fix-it buttons apply undoable commands.
import { spawn } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4379;
const BLOCK = '22222222-2222-4222-8222-222222222222';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let up = false;
  for (let i = 0; i < 60; i++) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) {
        up = true;
        break;
      }
    } catch {}
    await sleep(100);
  }
  if (!up) throw new Error('devserver did not start: ' + log);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const cmd = (command) => api('/command', { command, actor: 'user', labels: null });

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

  // 1. Clean project shows the tidy empty validation state.
  const snap0 = await api('/snapshot');
  await page.evaluate(() => window.__blockiaApp.openScreen('validation'));
  await page.locator('[data-testid="validation-clean"]').waitFor({ timeout: 4000 });
  const cleanShown = (await page.locator('[data-testid="validation-clean"]').innerText()).includes('همه‌چیز مرتبه');

  // 2. Inject two safe-to-fix warnings through the Command Bus.
  await cmd({ cmd: 'SetBlockField', uuid: BLOCK, update: { field: 'hardness', value: 40 } });
  await cmd({ cmd: 'SetBlockField', uuid: BLOCK, update: { field: 'mapColor', value: 'weirdcolor' } });
  const snapWarn = await api('/snapshot');
  const warnings = snapWarn.validation.warnings;
  const groupedSingleObject =
    warnings.length === 2 && warnings.every((w) => w.nodeUuid === BLOCK && w.field && w.messageFa);

  await page.reload({ waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate(() => window.__blockiaApp.openScreen('validation'));
  await page.locator('[data-testid="validation-group"]').first().waitFor({ timeout: 4000 });
  const groups = await page.locator('[data-testid="validation-group"]').count();
  const issueCount = await page.locator('[data-testid="validation-issue"]').count();
  const fixCount = await page.locator('[data-testid="issue-fix"]').count();
  const summaryText = await page.locator('[data-testid="validation-summary"]').innerText();

  // 3. Field link jumps to the object editor and focuses the exact field.
  await page.locator('[data-testid="issue-field-link"]').first().click();
  await page.waitForTimeout(650);
  const focused = await page.evaluate(() => ({
    screen: window.__blockiaApp.getSnapshot ? document.querySelector('.panel-title')?.textContent?.trim() : null,
    activeField: document.activeElement?.getAttribute('data-field') ?? null,
    selected: window.__blockiaApp.getSnapshot().project.nodes['22222222-2222-4222-8222-222222222222']?.id ?? null
  }));
  const fieldLinked = focused.screen?.includes('بلوک') && ['hardness', 'mapColor'].includes(focused.activeField);

  // 4. Single fix button applies an undoable transaction, undo restores it.
  await page.evaluate(() => window.__blockiaApp.openScreen('validation'));
  await page.waitForTimeout(250);
  const revBefore = await page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
  await page.locator('[data-testid="issue-fix"]').first().click();
  await page.waitForFunction(
    (old) => window.__blockiaApp.getSnapshot().revision > old,
    revBefore,
    { timeout: 5000, polling: 100 }
  );
  const afterFix = await api('/snapshot');
  const oneWarningLeft = afterFix.validation.warnings.length === 1;
  await page.locator('[data-testid="undo"]').click();
  await page.waitForFunction(
    (old) => window.__blockiaApp.getSnapshot().revision > old,
    revBefore + 1,
    { timeout: 5000, polling: 100 }
  );
  const afterUndo = await api('/snapshot');
  const undoRestored = afterUndo.validation.warnings.length === 2;

  // 5. Fix-all applies every safe fix in the group.
  await page.reload({ waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate(() => window.__blockiaApp.openScreen('validation'));
  await page.locator('[data-testid="validation-fix-all"]').click();
  await page.waitForFunction(
    () => window.__blockiaApp.getSnapshot().validation.warnings.length === 0,
    null,
    { timeout: 6000, polling: 100 }
  );
  const fixedAll = (await api('/snapshot')).validation.warnings.length === 0;
  const block = (await api('/snapshot')).project.nodes[BLOCK];
  const valuesRestored = block.hardness === 5 && block.mapColor === 'stone';

  await browser.close();
  server.kill();
  const ok =
    cleanShown &&
    groupedSingleObject &&
    groups === 1 &&
    issueCount === 2 &&
    fixCount === 2 &&
    summaryText.includes('هشدار') &&
    fieldLinked &&
    oneWarningLeft &&
    undoRestored &&
    fixedAll &&
    valuesRestored &&
    snap0.validation.errors.length === 0;
  const metrics = {
    ok,
    initialClean: snap0.validation.errors.length === 0,
    cleanShown,
    warningsInjected: warnings.length,
    groupedSingleObject,
    groups,
    issueCount,
    fixCount,
    fieldLinked,
    focused,
    oneWarningLeft,
    undoRestored,
    fixedAll,
    valuesRestored
  };
  writeFileSync(resolve(root, 'screenshots/validation-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
  console.log(JSON.stringify(metrics, null, 2));
  if (!ok) process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
