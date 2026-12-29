#!/usr/bin/env node
// Stage 50 gate: share zip/folder with inclusion preview, no keyring secrets
// in share files, original provenance-clean template gallery, template apply
// as one undoable transaction, duplicate/unknown reject, UI flow.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4497;
const projectDir = '/tmp/blockia-share-test-project';
const outDir = '/tmp/blockia-share-test-out';
const secret = 'share-test-keyring-secret-456789';
const TEMPLATES = ['ember_lantern_tpl', 'camp_bite_tpl', 'ember_tiles_tpl'];

async function main() {
  rmSync(projectDir, { recursive: true, force: true });
  rmSync(outDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--test-memory-keyring', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  server.stdout.on('data', (d) => (serverLog += String(d)));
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
  const snapshot = () => api('/snapshot');
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    await api('/publish/token', { platform: 'modrinth', token: secret });
    const snap0 = await snapshot();
    const view0 = snap0.share;
    const expectedPaths = ['project.json', 'share-manifest.json', 'README.md', 'PROVENANCE.md', '.gitignore'];
    const previewOk =
      expectedPaths.every((p) => view0.files.some((f) => f.path === p && f.size > 0 && f.hash.length === 16 && f.reasonFa.length > 5)) &&
      view0.files.length === expectedPaths.length &&
      view0.excludedNotesFa.some((n) => n.includes('کیف کلید')) &&
      view0.excludedNotesFa.some((n) => n.includes('migration-backup')) &&
      view0.summaryFa.includes('فایل');
    const templatesOk =
      view0.templates.length === 3 &&
      TEMPLATES.every((id) => view0.templates.some((t) => t.id === id && t.provenanceFa.includes('CC0') && t.provenanceFa.includes('بلاکیا') && t.nodeCount >= 2));

    const zipRes = await api('/share/export', { dir: outDir, format: 'zip' });
    const zipPath = zipRes.path;
    const zipList = spawnSync('unzip', ['-Z1', zipPath], { encoding: 'utf8' });
    const zipEntries = (zipList.stdout || '').split('\n').map((s) => s.trim()).filter(Boolean).sort();
    const zipProject = spawnSync('unzip', ['-p', zipPath, 'project.json'], { encoding: 'utf8' }).stdout || '';
    const zipManifest = spawnSync('unzip', ['-p', zipPath, 'share-manifest.json'], { encoding: 'utf8' }).stdout || '';
    const zipProvenance = spawnSync('unzip', ['-p', zipPath, 'PROVENANCE.md'], { encoding: 'utf8' }).stdout || '';
    const zipOk =
      zipRes.ok === true && existsSync(zipPath) && zipPath.endsWith('.zip') &&
      JSON.stringify(zipEntries) === JSON.stringify([...expectedPaths].sort()) &&
      zipProject.includes('"modId": "firecraft"') &&
      zipManifest.includes('"secretsIncluded": false') &&
      zipProvenance.includes('CC0-1.0') &&
      !zipProject.includes(secret) && !zipManifest.includes(secret) && !zipProvenance.includes(secret) &&
      !serverLog.includes(secret);

    const folderRes = await api('/share/export', { dir: outDir, format: 'folder' });
    const folderPath = folderRes.path;
    const folderFiles = existsSync(folderPath) ? readdirSync(folderPath).sort() : [];
    const folderOk =
      folderRes.ok === true && existsSync(folderPath) &&
      JSON.stringify(folderFiles) === JSON.stringify([...expectedPaths].sort()) &&
      folderRes.files.length === expectedPaths.length &&
      readFileSync(resolve(folderPath, 'README.md'), 'utf8').includes('firecraft') &&
      !readFileSync(resolve(folderPath, 'project.json'), 'utf8').includes(secret);

    // Template apply = one undoable transaction.
    const before = await snapshot();
    const histBefore = before.history.length;
    const applied = await api('/templates/apply', { templateId: 'camp_bite_tpl' });
    const snapApplied = await snapshot();
    const appliedNodes = Object.values(snapApplied.project.nodes).filter((n) => n.kind !== undefined && (n.id ?? '').includes('tpl_camp'));
    const applyOk =
      applied.ok === true && applied.createdIds.length >= 4 &&
      snapApplied.history.length === histBefore + 1 &&
      snapApplied.history[snapApplied.history.length - 1].labelFa.includes('قالب') &&
      snapApplied.validation.errors.length === 0 &&
      appliedNodes.some((n) => n.id === 'firecraft:tpl_camp_skewer_recipe') &&
      appliedNodes.some((n) => n.kind === 'texture' && n.id.includes('tpl_camp'));
    const duplicate = await api('/templates/apply', { templateId: 'camp_bite_tpl' });
    const dupOk = duplicate.ok === false && duplicate.messageFa.includes('از قبل');
    const unknown = await api('/templates/apply', { templateId: 'nope_template' });
    const unknownOk = unknown.ok === false && unknown.messageFa.includes('وجود نداره');
    const undo = await api('/undo', {});
    const snapUndo = await snapshot();
    const undoOk =
      undo.ok === true && snapUndo.history.length === histBefore &&
      !Object.values(snapUndo.project.nodes).some((n) => (n.id ?? '').includes('tpl_camp')) &&
      snapUndo.validation.errors.length === 0;

    // UI inclusion preview + template apply + export button.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('share'));
    await page.locator('[data-testid="share-section"]').waitFor({ timeout: 6000 });
    const sectionText = await page.locator('[data-testid="share-section"]').innerText();
    const fileRows = await page.locator('[data-testid="share-file-row"]').count();
    const tplCards = await page.locator('.template-card').count();
    await page.locator('[data-testid="share-template-apply-ember_lantern_tpl"]').click();
    await page.waitForFunction(() => window.__blockiaApp.getSnapshot().history.some((h) => h.labelFa.includes('قالب')), null, { timeout: 8000 });
    const appliedUi = await page.evaluate(() => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => (n.id ?? '').includes('tpl_ember_lantern')));
    await page.waitForTimeout(200);
    const uiMessage = await page.locator('[data-testid="share-message"]').innerText();
    const bodyText = await page.locator('body').innerText();
    await page.locator('[data-testid="share-format-zip"]').click();
    await page.locator('[data-testid="share-export-btn"]').click();
    await page.waitForFunction(() => document.querySelector('[data-testid="share-last-path"]')?.textContent?.includes('.zip'), null, { timeout: 8000 });
    const lastPath = await page.locator('[data-testid="share-last-path"]').innerText();
    const uiOk =
      sectionText.includes('اشتراک‌گذاری پروژه و قالب‌های آماده') &&
      sectionText.includes('پیش‌نمایش فایل‌های داخل بسته') &&
      sectionText.includes('چیزهایی که عمداً داخل بسته نیستن') &&
      sectionText.includes('گالری قالب‌های اصلی بلاکیا') &&
      fileRows === expectedPaths.length && tplCards === 3 &&
      appliedUi && uiMessage.includes('قالب') &&
      !bodyText.includes(secret) && lastPath.includes('share-firecraft-1.0.0.zip');

    Object.assign(metrics, {
      previewOk, templatesOk, zipOk, folderOk, applyOk, dupOk, unknownOk, undoOk, uiOk,
      zipPath, folderPath, lastPath: lastPath.trim()
    });
    metrics.ok = Object.entries(metrics).filter(([k]) => !['ok', 'zipPath', 'folderPath', 'lastPath'].includes(k)).every(([, v]) => v === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/share-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
