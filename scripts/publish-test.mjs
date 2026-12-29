#!/usr/bin/env node
// Stage 49 gate: publish dry-run payload validation (Modrinth/CurseForge),
// Keep a Changelog generation, OS-keyring token storage with no token leakage,
// explicit confirmation gate before upload, preview screenshot export.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4496;
const projectDir = '/tmp/blockia-publish-test-project';
const secret = 'test-publish-token-secret-987654';

async function main() {
  rmSync(projectDir, { recursive: true, force: true });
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
  const browser = await chromium.launch({
    args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--disable-background-timer-throttling']
  });
  const metrics = { ok: false };
  try {
    const snap0 = await snapshot();
    const v0 = snap0.publish;
    const mr = JSON.parse(v0.modrinthPayloadJson);
    const cf = JSON.parse(v0.curseforgePayloadJson);
    const metadataOk =
      v0.metadata.modId === 'firecraft' && v0.metadata.name === 'Firecraft' &&
      v0.metadata.version === '1.0.0' && v0.metadata.license.length > 0 &&
      v0.metadata.loaders.length === 1 && v0.metadata.loaders[0] === 'fabric' &&
      v0.metadata.gameVersions[0] === '26.4.1' &&
      v0.payloadValid === true && v0.validationErrors.length === 0 &&
      v0.validationNotes.some((n) => n.includes('jar')) && v0.jarReady === false;
    const changelogOk =
      v0.changelogMd.startsWith('# Changelog') &&
      v0.changelogMd.includes('[Keep a Changelog]') &&
      v0.changelogMd.includes('## [Unreleased]') &&
      v0.changelogMd.includes('## [1.0.0] - ') &&
      v0.changelogMd.includes('### Added') && v0.changelogMd.includes('firecraft:ember_shard');
    const payloadOk =
      mr.target === 'modrinth' && mr.project.slug === 'firecraft' &&
      mr.version.version_number === '1.0.0' && mr.version.loaders[0] === 'fabric' &&
      mr.version.game_versions[0] === '26.4.1' && mr.version.changelog.includes('Keep a Changelog') &&
      cf.target === 'curseforge' && cf.metadata.gameVersion === '26.4.1' &&
      cf.metadata.modLoader === 'fabric' && cf.metadata.changelogType === 'markdown';

    // Tokens live only in keyring and never appear in responses/logs.
    const saved = await api('/publish/token', { platform: 'modrinth', token: secret });
    const snapToken = await snapshot();
    const saveOk =
      saved.ok === true && saved.messageFa.includes('کیف کلید') &&
      saved.snapshot.publish.modrinthTokenPresent === true &&
      snapToken.publish.modrinthTokenPresent === true &&
      !JSON.stringify(saved).includes(secret) && !serverLog.includes(secret);
    const cleared = await api('/publish/token', { platform: 'modrinth', token: '' });
    const clearOk = cleared.ok === true && cleared.snapshot.publish.modrinthTokenPresent === false;
    const saved2 = await api('/publish/token', { platform: 'modrinth', token: secret });

    const dryMr = await api('/publish/dry-run', { platform: 'modrinth' });
    const dryCf = await api('/publish/dry-run', { platform: 'curseforge' });
    const dryOk =
      dryMr.ok === true && dryMr.snapshot.publish.lastDryRun.ok === true &&
      dryMr.snapshot.publish.lastDryRun.platform === 'modrinth' &&
      dryMr.snapshot.publish.lastDryRun.payloadHash.length === 16 &&
      dryMr.messageFa.includes('چک‌سام') &&
      dryCf.ok === true && dryCf.snapshot.publish.lastDryRun.platform === 'curseforge' &&
      !JSON.stringify(dryMr).includes(secret);

    const blocked = await api('/publish/upload', { platform: 'modrinth', confirm: false });
    const snapBlocked = await snapshot();
    const noConfirmOk =
      blocked.ok === false && blocked.messageFa.includes('تأیید') &&
      snapBlocked.publish.lastUpload.confirmed === false &&
      snapBlocked.publish.lastUpload.status === 'blocked' &&
      !JSON.stringify(blocked).includes(secret);
    const noJar = await api('/publish/upload', { platform: 'modrinth', confirm: true });
    const noJarOk =
      noJar.ok === false && noJar.messageFa.includes('jar') &&
      noJar.snapshot.publish.lastUpload.confirmed === true &&
      noJar.snapshot.publish.lastUpload.status === 'blocked' &&
      !JSON.stringify(noJar).includes(secret);

    // UI + real preview screenshot export.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_block');
      window.__blockiaApp.openScreen('publish');
    });
    await page.locator('[data-testid="publish-section"]').waitFor({ timeout: 6000 });
    await page.waitForFunction(() => window.__blockiaPreview?.captureScreenshot, null, { timeout: 10000 }).catch(() => {});
    await page.waitForTimeout(600);
    const sectionText = await page.locator('[data-testid="publish-section"]').innerText();
    const payloadText = await page.locator('[data-testid="publish-payload-modrinth"]').innerText();
    const changelogText = await page.locator('[data-testid="publish-changelog"]').innerText();
    const tokenInput = page.locator('[data-testid="publish-token-input"]');
    const inputType = await tokenInput.getAttribute('type');
    const uploadBtn = page.locator('[data-testid="publish-upload"]');
    const uploadDisabledBefore = await uploadBtn.isDisabled();
    await page.locator('[data-testid="publish-confirm"]').check();
    const uploadEnabledAfter = !(await uploadBtn.isDisabled());
    // Save token through UI, make sure input clears and secret never appears in DOM text.
    await page.locator('[data-testid="publish-pick-modrinth"]').click();
    await tokenInput.fill(secret);
    await page.locator('[data-testid="publish-token-clear"]').click().catch(() => {});
    await page.waitForTimeout(150);
    await tokenInput.fill(secret);
    await page.locator('[data-testid="publish-token-save"]').click();
    await page.waitForFunction(() => document.querySelector('[data-testid="publish-token-status"]')?.textContent?.includes('ذخیره شده'), null, { timeout: 6000 });
    const inputAfterSave = await tokenInput.inputValue();
    const domAfterSave = await page.locator('body').innerText();
    await page.locator('[data-testid="publish-dryrun-modrinth"]').click();
    await page.waitForFunction(() => document.querySelector('[data-testid="publish-dryrun-result"]')?.textContent?.includes('معتبر'), null, { timeout: 6000 });
    await page.locator('[data-testid="publish-screenshot"]').click();
    await page.waitForFunction(() => Boolean(document.querySelector('[data-testid="publish-screenshot-path"]')), null, { timeout: 10000 });
    const shotPath = await page.locator('[data-testid="publish-screenshot-path"]').innerText();
    const shotExists = existsSync(shotPath);
    const shotBytes = shotExists ? readFileSync(shotPath) : null;
    const screenshotOk = Boolean(
      shotExists && shotBytes && shotBytes.length > 1500 &&
      shotBytes[0] === 0x89 && shotBytes[1] === 0x50 && shotBytes[2] === 0x4e && shotBytes[3] === 0x47
    );
    const uiOk =
      sectionText.includes('انتشار در Modrinth و CurseForge') &&
      sectionText.includes('متادیتای پروژه') && sectionText.includes('پیش‌نمایش انتشار (Dry run)') &&
      sectionText.includes('چنجلاگ') && sectionText.includes('آپلود با تأیید صریح') &&
      payloadText.includes('firecraft') && payloadText.includes('26.4.1') &&
      changelogText.includes('Keep a Changelog') && changelogText.includes('ember_shard') &&
      inputType === 'password' && uploadDisabledBefore && uploadEnabledAfter &&
      inputAfterSave === '' && !domAfterSave.includes(secret) &&
      !serverLog.includes(secret) && screenshotOk;
    Object.assign(metrics, {
      metadataOk, changelogOk, payloadOk, tokenOk: saveOk && clearOk && saved2.ok === true,
      dryOk, noConfirmOk, noJarOk, uiOk,
      screenshotBytes: shotBytes?.length ?? 0,
      screenshotPath: shotPath
    });
    metrics.ok = Object.entries(metrics).filter(([k]) => !['ok', 'screenshotBytes', 'screenshotPath'].includes(k)).every(([, v]) => v === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/publish-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
