#!/usr/bin/env node
// Stage 39 gate: direct Java editor CRUD, diff gate, golden broken file line
// mapping, lazy CodeMirror chunk exclusion, inert custom/ preservation.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4465;
const exportDir = '/tmp/blockia-java-export';
const JAVA = 'caaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--java-demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  let healthy = false;
  for (let i = 0; i < 60; i += 1) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; }
    } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + serverLog);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const cmd = (command) => api('/command', { command, actor: 'user', labels: null });
  const broken = readFileSync(resolve(root, 'fixtures/broken/DirectJavaBroken.java'), 'utf8');
  const metrics = { ok: false };
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const snap0 = await snapshot();
    const f0 = snap0.project.nodes[JAVA];
    const pv0 = snap0.directJavaPreview[JAVA];
    const fixtureOk =
      f0.kind === 'direct_java' &&
      f0.className === 'EmberHelper' &&
      f0.packageName === 'custom' &&
      f0.boundaryMarker.includes('BLOCKIA-CUSTOM') &&
      f0.source.startsWith('// BLOCKIA-CUSTOM') &&
      snap0.validation.errors.length === 0 &&
      pv0.path === 'src/main/java/com/blockia/firecraft/custom/EmberHelper.java' &&
      pv0.fullPackage === 'com.blockia.firecraft.custom' &&
      pv0.boundaryOk === true &&
      pv0.diagnostics.length === 0 &&
      pv0.summary.includes('boundary:true');
    // Golden broken file diagnostics mapped to lines in Persian.
    const diag = await api('/java/diagnose', { source: broken });
    const diagErrors = (diag.diagnostics ?? []).filter((d) => d.severity === 'error');
    const goldenBrokenOk =
      diag.ok === false &&
      diagErrors.some((d) => d.code === 'java.missing_semicolon' && d.line === 8) &&
      diagErrors.some((d) => d.code === 'java.unclosed_brace') &&
      diagErrors.every((d) => /[\u0600-\u06FF]/.test(d.messageFa));
    metrics.diagnostics = diagErrors;
    // Export file verbatim + APIS boundary.
    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    let exportFilesOk = false;
    if (exp.ok) {
      const file = readFileSync(resolve(exportDir, 'src/main/java/com/blockia/firecraft/custom/EmberHelper.java'), 'utf8');
      const apis = readFileSync(resolve(exportDir, 'BLOCKIA-APIS.md'), 'utf8');
      exportFilesOk =
        file === f0.source &&
        file.startsWith('// BLOCKIA-CUSTOM') &&
        apis.includes('custom/` package boundary') &&
        apis.includes('never overwritten by codegen');
    }
    // Lazy chunk proof: startup bundle has no CodeMirror runtime; editor chunk exists.
    const assetsDir = resolve(root, 'frontend/dist/assets');
    const assets = readdirSync(assetsDir);
    const indexFiles = assets.filter((f) => /^index-.*\.js$/.test(f));
    const editorChunks = assets.filter((f) => /^javaEditor-.*\.js$/.test(f));
    const startupText = indexFiles.map((f) => readFileSync(resolve(assetsDir, f), 'utf8')).join('\n');
    const editorText = editorChunks.map((f) => readFileSync(resolve(assetsDir, f), 'utf8')).join('\n');
    const lazyChunkOk =
      indexFiles.length > 0 &&
      editorChunks.length > 0 &&
      !startupText.includes('cm-scroller') &&
      !startupText.includes('@codemirror') &&
      editorText.includes('cm-scroller') &&
      editorText.includes('@codemirror');

    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    const lazyBeforeOpen =
      (await page.evaluate(() => Boolean(window.__blockiaJavaEditor))) === false &&
      (await page.evaluate(() => performance.getEntriesByType('resource').some((r) => String(r.name).includes('javaEditor-')))) === false;
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('EmberHelper');
      window.__blockiaApp.openScreen('java');
    });
    await page.locator('[data-testid="java-section"]').waitFor({ timeout: 5000 });
    await page.waitForFunction(() => Boolean(window.__blockiaJavaEditor), null, { timeout: 10000 });
    await page.locator('.cm-editor').first().waitFor({ timeout: 8000 });
    const lazyAfterOpen = await page.evaluate(() =>
      performance.getEntriesByType('resource').some((r) => String(r.name).includes('javaEditor-'))
    );
    const node = async (uuid = JAVA) => (await snapshot()).project.nodes[uuid];
    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) => page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 60 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').evaluate((el) => el.click());
      await waitRev(before);
    };
    const sectionText = await page.locator('[data-testid="java-section"]').innerText();
    const humanCopy =
      sectionText.includes('ویرایشگر جاوا') &&
      sectionText.includes('فایل‌های دست‌ساز') &&
      sectionText.includes('خطاهای جاوا با شمارهٔ خط') &&
      sectionText.includes('مرز کد:') &&
      sectionText.includes('BLOCKIA-CUSTOM') &&
      (await page.locator('[data-testid="java-no-errors"]').innerText()).includes('خطای شناخته‌شده‌ای پیدا نشد');
    const lazyProofOk = lazyBeforeOpen && lazyAfterOpen && lazyChunkOk;

    // Broken source through real CodeMirror: Persian diagnostics + blocked save.
    await page.evaluate((source) => window.__blockiaJavaEditor.setSource(source), broken);
    await page.waitForFunction(
      () => Array.from(document.querySelectorAll('[data-testid="java-diagnostic"]')).some((el) => el.getAttribute('data-line') === '8'),
      null,
      { timeout: 5000, polling: 80 }
    );
    const diagText = await page.locator('[data-testid="java-diagnostic"]').allInnerTexts();
    const liveDiagOk =
      diagText.some((t) => t.includes('خط 8') && t.includes('نقطه‌ویرگول')) &&
      (await page.locator('[data-testid="java-diff-summary"]').innerText()).includes('خط اضافه');
    const uiBroken = f0.source.replace('return "EmberHelper";', 'return "EmberHelper"');
    await page.evaluate((source) => window.__blockiaJavaEditor.setSource(source), uiBroken);
    await page.waitForFunction(
      () => Array.from(document.querySelectorAll('[data-testid="java-diagnostic"]')).some((el) => el.textContent?.includes('نقطه‌ویرگول')),
      null,
      { timeout: 5000, polling: 80 }
    );
    await page.locator('[data-testid="java-save"]').click();
    await page.locator('[data-testid="java-save-error"]').waitFor({ timeout: 4000 });
    const saveErr = await page.locator('[data-testid="java-save-error"]').innerText();
    const blockedSaveOk = saveErr.includes('خط') && saveErr.includes('نقطه‌ویرگول') && (await node()).source === f0.source;

    // Valid edit through CodeMirror + save + undo.
    const edited = f0.source.replace('return "EmberHelper";', 'return "EmberHelper v2";');
    await page.evaluate((source) => window.__blockiaJavaEditor.setSource(source), edited);
    await page.waitForFunction(
      () => !document.querySelector('[data-testid="java-diagnostic"]'),
      null,
      { timeout: 5000, polling: 80 }
    );
    await page.locator('[data-testid="java-save"]').click();
    await page.waitForFunction((old) => window.__blockiaApp.getSnapshot().project.nodes['caaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'].source.includes('EmberHelper v2'), null, { timeout: 5000, polling: 60 });
    const savedOk = (await node()).source.includes('EmberHelper v2') && (await snapshot()).directJavaPreview[JAVA].diagnostics.length === 0;
    await undoOne();
    const saveUndoOk = (await node()).source === f0.source;

    // Stale-base diff gate (another writer changes the file while editor is open).
    const apiEdited = f0.source.replace('return "EmberHelper";', 'return "EmberHelper API";');
    const writeRes = await cmd({ cmd: 'WriteDirectJava', uuid: JAVA, source: apiEdited, baseSource: f0.source });
    const staleEdit = f0.source.replace('return "EmberHelper";', 'return "EmberHelper stale";');
    await page.evaluate((source) => window.__blockiaJavaEditor.setSource(source), staleEdit);
    await page.waitForTimeout(200);
    await page.locator('[data-testid="java-save"]').click();
    await page.locator('[data-testid="java-save-error"]').waitFor({ timeout: 4000 });
    const staleErr = await page.locator('[data-testid="java-save-error"]').innerText();
    const staleGateOk = writeRes.ok === true && staleErr.includes('عوض شده') && (await node()).source === apiEdited;
    // Sync editor from fresh snapshot after undo via API command? Use UI undo twice to restore.
    await undoOne();
    await page.evaluate((source) => window.__blockiaJavaEditor.setSource(source), f0.source);
    await page.waitForTimeout(150);

    // Create flow via UI: duplicate error, valid file, delete + undo.
    await page.locator('[data-testid="java-new"]').click();
    await page.locator('[data-testid="java-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-java-class"]').fill('EmberHelper');
    await page.locator('[data-testid="new-java-package"]').fill('custom');
    await page.locator('[data-testid="create-java-submit"]').click();
    await page.locator('[data-testid="java-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="java-create-error"]').innerText();
    const dupOk = dupText.includes('از قبل') && Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'direct_java').length === 1;
    await page.locator('[data-testid="new-java-class"]').fill('OtherHelper');
    await page.locator('[data-testid="create-java-submit"]').click();
    await page.waitForFunction(
      () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => n.kind === 'direct_java' && n.className === 'OtherHelper'),
      null,
      { timeout: 5000, polling: 60 }
    );
    const other = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'direct_java' && n.className === 'OtherHelper');
    const otherPv = (await snapshot()).directJavaPreview[other.uuid];
    const createOk =
      other.packageName === 'custom' &&
      other.source.includes('package com.blockia.firecraft.custom;') &&
      other.source.includes('public final class OtherHelper') &&
      other.source.startsWith('// BLOCKIA-CUSTOM') &&
      otherPv.diagnostics.length === 0 &&
      otherPv.path.endsWith('/custom/OtherHelper.java');
    const beforeDel = await rev();
    await page.locator('[data-testid="java-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[other.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[other.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.className === 'OtherHelper');
    const createFlowOk = dupOk && createOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across direct Java fields.
    const rejects = [];
    const expectReject = async (command, field, mustContain) => {
      const res = await cmd(command);
      const ok = !res.ok && res.error?.field === field &&
        (!mustContain || res.error.messageFa.includes(mustContain)) &&
        /[\u0600-\u06FF]/.test(res.error?.messageFa ?? '');
      rejects.push({ cmd: command.cmd, field, ok, gotField: res.error?.field ?? null, msg: res.error?.messageFa ?? null });
      return ok;
    };
    const src = (mutate) => mutate(f0.source);
    let rejectsOk = true;
    rejectsOk = (await expectReject({ cmd: 'CreateDirectJava', className: 'bad_class', packageName: 'custom', source: null }, 'className', 'حرف بزرگ')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateDirectJava', className: 'BadPkg', packageName: 'Bad-Pkg', source: null }, 'packageName', 'اسم پکیج')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateDirectJava', className: 'EmberHelper', packageName: 'custom', source: null }, 'className', 'از قبل')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'WriteDirectJava', uuid: JAVA, source: src((s) => s.replace('// BLOCKIA-CUSTOM', '// removed')), baseSource: f0.source }, 'source', 'مرز')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'WriteDirectJava', uuid: JAVA, source: src((s) => s + '\nimport net.minecraft.client.Minecraft;\n'), baseSource: f0.source }, 'source', 'net.minecraft.client')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'WriteDirectJava', uuid: JAVA, source: src((s) => s.replace('package com.blockia.firecraft.custom;', 'package com.blockia.firecraft.other;')), baseSource: f0.source }, 'source', 'package')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'WriteDirectJava', uuid: JAVA, source: src((s) => s.replace('class EmberHelper', 'class RenamedHelper')), baseSource: f0.source }, 'source', 'کلاسی')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'WriteDirectJava', uuid: JAVA, source: src((s) => s.replace('return "EmberHelper";', 'return "EmberHelper"')), baseSource: f0.source }, 'source', 'نقطه‌ویرگول')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'WriteDirectJava', uuid: JAVA, source: edited, baseSource: 'stale' }, 'baseSource', 'عوض شده')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'WriteDirectJava', uuid: 'missing-uuid', source: edited, baseSource: f0.source }, null, '')) && rejectsOk;

    Object.assign(metrics, {
      fixtureOk,
      goldenBrokenOk,
      exportFilesOk,
      lazyProofOk,
      humanCopy,
      liveDiagOk,
      blockedSaveOk,
      savedOk,
      saveUndoOk,
      staleGateOk,
      createFlowOk,
      rejectsOk,
      rejects
    });
    const keys = ['fixtureOk', 'goldenBrokenOk', 'exportFilesOk', 'lazyProofOk', 'humanCopy', 'liveDiagOk', 'blockedSaveOk', 'savedOk', 'saveUndoOk', 'staleGateOk', 'createFlowOk', 'rejectsOk'];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/java-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
