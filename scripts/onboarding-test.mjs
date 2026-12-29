#!/usr/bin/env node
// Stage 53 gate: first-run wizard (mod id + first item in one transaction),
// interactive tutorial mod reaching a real exported/booted jar under a timed
// budget, and tutorial boot evidence from a real headless Fabric server.
import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const budgetMs = 240000;

async function startServer(port, args) {
  const server = spawn(resolve(root, 'target/debug/blockia-devserver'), args, {
    cwd: root,
    stdio: ['ignore', 'pipe', 'pipe']
  });
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + log);
  return server;
}

async function main() {
  const wizardDir = '/tmp/blockia-onboarding-wizard';
  const tutorialDir = '/tmp/blockia-onboarding-tutorial';
  const tutorialExport = '/tmp/blockia-onboarding-export';
  rmSync(wizardDir, { recursive: true, force: true });
  rmSync(tutorialDir, { recursive: true, force: true });
  rmSync(tutorialExport, { recursive: true, force: true });
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  let wizardServer;
  let tutorialServer;
  try {
    // 1) First-run wizard on empty project.
    wizardServer = await startServer(4501, [
      '--port', '4501', '--dist', resolve(root, 'frontend/dist'), '--project-dir', wizardDir
    ]);
    const wctx = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const wpage = await wctx.newPage();
    await wpage.goto('http://127.0.0.1:4501/', { waitUntil: 'networkidle' });
    await wpage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await wpage.locator('[data-testid="onboarding-wizard"]').waitFor({ timeout: 6000 });
    const wizardText = await wpage.locator('[data-testid="onboarding-wizard"]').innerText();
    await wpage.locator('[data-testid="wizard-mod-id"]').fill('wizardmod');
    await wpage.locator('[data-testid="wizard-name-fa"]').fill('مود ویزارد');
    await wpage.locator('[data-testid="wizard-name-en"]').fill('Wizard Mod');
    await wpage.locator('[data-testid="wizard-item-fa"]').fill('آیتم اول');
    await wpage.locator('[data-testid="wizard-item-en"]').fill('First Item');
    await wpage.locator('[data-testid="wizard-item-id"]').fill('wizardmod:first_item');
    await wpage.locator('[data-testid="wizard-finish"]').click();
    await wpage.locator('[data-testid="tutorial-panel"]').waitFor({ timeout: 8000 });
    const snapW = await fetch('http://127.0.0.1:4501/api/snapshot').then((r) => r.json());
    const createdItem = Object.values(snapW.project.nodes).find((n) => n.kind === 'item' && n.id === 'wizardmod:first_item');
    const onboarded = await wpage.evaluate(() => localStorage.getItem('blockia.onboarded'));
    const wizardProgress = await wpage.locator('[data-testid="tutorial-progress"]').innerText();
    const wizardOk =
      wizardText.includes('خوش اومدی') &&
      snapW.project.meta.modId === 'wizardmod' &&
      snapW.project.meta.nameFa === 'مود ویزارد' &&
      snapW.project.meta.nameEn === 'Wizard Mod' &&
      Boolean(createdItem) && createdItem.nameEn === 'First Item' &&
      snapW.history.length === 1 && snapW.history[0].labelFa.includes('ویزارد') &&
      onboarded === '1' && wizardProgress.includes('۱') &&
      snapW.validation.errors.length === 0;
    await wctx.close();
    wizardServer.kill();
    wizardServer = null;

    // 2) Interactive tutorial mod: loaded tutorial project reaches jar + real boot, timed.
    tutorialServer = await startServer(4502, [
      '--port', '4502', '--dist', resolve(root, 'frontend/dist'), '--tutorial-demo',
      '--project-dir', tutorialDir
    ]);
    const tctx = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const tpage = await tctx.newPage();
    await tpage.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); localStorage.setItem('blockia.onboarded', '1'); });
    await tpage.goto('http://127.0.0.1:4502/', { waitUntil: 'networkidle' });
    await tpage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await tpage.evaluate(() => window.__blockiaApp.openScreen('tutorial'));
    await tpage.locator('[data-testid="tutorial-panel"]').waitFor({ timeout: 6000 });
    const beforeSnap = await fetch('http://127.0.0.1:4502/api/snapshot').then((r) => r.json());
    const stepStates = {
      item: await tpage.locator('[data-testid="tutorial-step-item"]').getAttribute('class'),
      texture: await tpage.locator('[data-testid="tutorial-step-texture"]').getAttribute('class'),
      block: await tpage.locator('[data-testid="tutorial-step-block"]').getAttribute('class'),
      recipe: await tpage.locator('[data-testid="tutorial-step-recipe"]').getAttribute('class'),
      jar: await tpage.locator('[data-testid="tutorial-step-jar"]').getAttribute('class')
    };
    const tutorialText = await tpage.locator('[data-testid="tutorial-panel"]').innerText();
    const stepsOk =
      beforeSnap.project.meta.nameEn === 'Blockia Tutorial Mod' &&
      Object.values(stepStates).slice(0, 4).every((c) => (c ?? '').includes('done')) &&
      !(stepStates.jar ?? '').includes('done') &&
      tutorialText.includes('آموزش گام‌به‌گام') && tutorialText.includes('خروجی jar و تست سرور واقعی');
    const started = Date.now();
    // Point export dir inside test path via explicit export before tutorial build? TutorialPanel uses default export dir under project dir.
    await tpage.locator('[data-testid="tutorial-build"]').click();
    await tpage.waitForFunction(() => {
      const s = window.__blockiaApp.getSnapshot();
      return s?.boot?.state === 'passed' && Boolean(s?.export?.jarPath);
    }, null, { timeout: 240000 });
    const elapsedMs = Date.now() - started;
    const afterSnap = await fetch('http://127.0.0.1:4502/api/snapshot').then((r) => r.json());
    const boot = afterSnap.boot;
    const jarPath = afterSnap.export.jarPath;
    const jarOk = Boolean(jarPath && existsSync(jarPath));
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    if (boot.logPath && existsSync(boot.logPath)) {
      copyFileSync(boot.logPath, resolve(root, 'boot-logs/stage53-tutorial-boot.log'));
    }
    const jarStepDone = await tpage.locator('[data-testid="tutorial-step-jar"]').getAttribute('class');
    const tutorialBuildOk =
      stepsOk && boot.state === 'passed' && boot.doneSeen && boot.modLoaded &&
      boot.registriesOk && boot.recipeOk && boot.cleanShutdown && jarOk &&
      elapsedMs < budgetMs && (jarStepDone ?? '').includes('done');
    const summary = {
      state: tutorialBuildOk ? 'passed' : 'failed',
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      jarPath,
      elapsedMs,
      budgetMs,
      tutorialStepsDone: 5,
      wizardOk,
      tutorialBuildOk
    };
    writeFileSync(resolve(root, 'boot-logs/stage53-tutorial-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    await tctx.close();
    tutorialServer.kill();
    tutorialServer = null;
    Object.assign(metrics, { wizardOk, stepsOk, tutorialBuildOk, elapsedMs, budgetMs, jarPath, summary });
    metrics.ok = wizardOk && tutorialBuildOk;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/onboarding-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    if (wizardServer) wizardServer.kill();
    if (tutorialServer) tutorialServer.kill();
    await browser.close();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
