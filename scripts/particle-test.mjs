#!/usr/bin/env node
// Stage 29 gate: particle frames/timing, motion presets, emitter binding
// validation, 3D emitter preview telemetry, Persian rejects, undo, create flow
// and exported client assets/Java.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4424;
const exportDir = '/tmp/blockia-particle-export';
const SPARKLE = 'b2111111-1111-4111-8111-111111111111';
const ASH = 'b2222222-2222-4222-8222-222222222222';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--particle-demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 60; i++) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) {
        healthy = true;
        break;
      }
    } catch {}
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
  const cmd = (command) => api('/command', { command, actor: 'user', labels: null });
  const node = async (uuid = SPARKLE) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    // Page 1: real 3D preview telemetry (no skip flag, weak mode for speed).
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_sparkle');
      window.__blockiaApp.openScreen('particles');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getParticleVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(700);
    const pv1 = await previewPage.evaluate(() => window.__blockiaPreview.getParticleVisual());
    await previewPage.waitForTimeout(900);
    const pv2 = await previewPage.evaluate(() => window.__blockiaPreview.getParticleVisual());
    const preview3dOk =
      pv1.active === true &&
      pv1.motion === 0 &&
      pv1.frameCount === 4 &&
      pv1.frameTicks === 4 &&
      pv1.totalTicks === 16 &&
      pv1.particles === 14 &&
      pv2.ageTicks > pv1.ageTicks &&
      pv2.currentFrame >= 0 &&
      pv2.currentFrame < 4;
    await previewContext.close();

    // Page 2: fast functional checks without WebGL.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    const snap0 = await snapshot();
    const sparkle0 = snap0.project.nodes[SPARKLE];
    const ash0 = snap0.project.nodes[ASH];
    const preview0 = snap0.particlePreview[SPARKLE];
    const fixtureOk =
      sparkle0.kind === 'particle' &&
      sparkle0.motion === 'rise' &&
      sparkle0.color === '#ff8a3c' &&
      sparkle0.frameCount === 4 &&
      sparkle0.frameTicks === 4 &&
      Math.abs(sparkle0.speed - 0.06) < 0.0001 &&
      sparkle0.emitterKind === 'block' &&
      sparkle0.emitterTargetUuid === '22222222-2222-4222-8222-222222222222' &&
      ash0.motion === 'spiral' &&
      ash0.frameCount === 3 &&
      ash0.frameTicks === 5 &&
      ash0.emitterKind === 'item' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      preview0.frames.length === 4 &&
      preview0.frames[0].length === 16 * 16 * 4 &&
      preview0.totalTicks === 16 &&
      preview0.frameCount === 4 &&
      preview0.frameTicks === 4 &&
      preview0.emitterValid === true &&
      preview0.emitterLabelFa.includes('firecraft:ember_block') &&
      snap0.particlePreview[ASH].totalTicks === 15 &&
      snap0.particlePreview[ASH].frames.length === 3;

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_sparkle');
      window.__blockiaApp.openScreen('particles');
    });
    await page.locator('[data-testid="particle-preview-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(200);
    const previewEl = page.locator('[data-testid="particle-frame-preview"]');
    const timingText = await page.locator('[data-testid="particle-timing-note"]').innerText();
    const sectionText = await page.locator('[data-testid="particle-section"]').innerText();
    const humanCopy =
      sectionText.includes('پیش‌نمایش فریم‌ها و زمان‌بندی') &&
      sectionText.includes('حرکت ذره') &&
      sectionText.includes('اتصال ذره به بلوک، آیتم یا موجود') &&
      timingText.includes('هر فریم ۴ تیک') &&
      timingText.includes('کل عمر ذره ۱۶ تیک') &&
      sectionText.includes('فریم ۱') &&
      sectionText.includes('فریم ۴') &&
      !sectionText.includes('undefined');

    // Frame animation timing in UI: current frame advances on frame_ticks * 50ms.
    const f0 = Number(await previewEl.getAttribute('data-current-frame'));
    const timingStart = Date.now();
    await page.waitForFunction(
      (old) => Number(document.querySelector('[data-testid="particle-frame-preview"]')?.getAttribute('data-current-frame')) !== old,
      f0,
      { timeout: 2000, polling: 30 }
    );
    const frameElapsed = Date.now() - timingStart;
    const f1 = Number(await previewEl.getAttribute('data-current-frame'));
    const frameAdvanceOk =
      f1 === (f0 + 1) % 4 &&
      frameElapsed >= 80 &&
      frameElapsed <= 800 &&
      Number(await previewEl.getAttribute('data-total-ticks')) === 16;

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').evaluate((el) => el.click());
      await waitRev(before);
    };
    const setInput = async (testId, value) => {
      const before = await rev();
      const loc = page.locator(`[data-testid="${testId}"]`);
      await loc.fill(String(value));
      await loc.blur();
      await waitRev(before);
    };

    // Motion/color/frame/ticks/speed edits + undo.
    let before = await rev();
    await page.locator('[data-testid="particle-motion"]').selectOption('burst');
    await waitRev(before);
    const motionOk = (await node()).motion === 'burst';
    await undoOne();
    const motionUndoOk = (await node()).motion === 'rise';

    await setInput('particle-color', '#00ff88');
    const colorOk = (await node()).color === '#00ff88';
    await undoOne();
    const colorUndoOk = (await node()).color === '#ff8a3c';

    await setInput('particle-frame-count', 3);
    const countOk =
      (await node()).frameCount === 3 &&
      Number(await previewEl.getAttribute('data-frame-count')) === 3 &&
      Number(await previewEl.getAttribute('data-total-ticks')) === 12;
    await undoOne();
    const countUndoOk = (await node()).frameCount === 4;

    await setInput('particle-frame-ticks', 6);
    const ticksOk =
      (await node()).frameTicks === 6 &&
      Number(await previewEl.getAttribute('data-total-ticks')) === 24 &&
      (await page.locator('[data-testid="particle-timing-note"]').innerText()).includes('۲۴ تیک');
    await undoOne();
    const ticksUndoOk = (await node()).frameTicks === 4;

    await setInput('particle-speed', 0.12);
    const speedOk = Math.abs((await node()).speed - 0.12) < 0.0001;
    await undoOne();
    const speedUndoOk = Math.abs((await node()).speed - 0.06) < 0.0001;

    // Emitter rebinding: choose mob kind then pick Ember Golem target; undo twice.
    before = await rev();
    await page.locator('[data-testid="particle-emitter-kind"]').selectOption('mob');
    await page.waitForTimeout(350);
    const afterKind = await node();
    const mobOptionValue = await page.locator('[data-testid="particle-emitter-target"] option').nth(1).getAttribute('value');
    const emitterKindOk = afterKind.emitterKind === 'mob' && afterKind.emitterTargetUuid === null && !!mobOptionValue;
    before = await rev();
    await page.locator('[data-testid="particle-emitter-target"]').selectOption(mobOptionValue);
    await waitRev(before);
    const boundClass = await page.locator('[data-testid="particle-emitter-target"]').inputValue();
    const boundParticle = snap0.project.nodes[boundClass];
    const emitterBindOk =
      (await node()).emitterKind === 'mob' &&
      (await node()).emitterTargetUuid === mobOptionValue &&
      boundParticle.kind === 'mob' &&
      (await snapshot()).particlePreview[SPARKLE].emitterValid === true;
    await undoOne();
    const emitterTargetUndoOk = (await node()).emitterTargetUuid === null;
    await undoOne();
    const emitterKindUndoOk1 = (await node()).emitterKind === 'block';
    await undoOne();
    const emitterKindUndoOk =
      emitterKindUndoOk1 &&
      (await node()).emitterKind === 'block' &&
      (await node()).emitterTargetUuid === '22222222-2222-4222-8222-222222222222';

    // API rejects exact fields in Persian.
    const rejects = await Promise.all([
      cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'color', value: 'orange' } }),
      cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'frameCount', value: 0 } }),
      cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'frameTicks', value: 0 } }),
      cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'speed', value: 9 } }),
      cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'emitterKind', value: 'mob' } }),
      cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'emitterTargetUuid', value: 'missing' } })
    ]);
    const rejectsOk =
      !rejects[0].ok && rejects[0].error?.field === 'color' && rejects[0].error.messageFa.includes('رنگ') &&
      !rejects[1].ok && rejects[1].error?.field === 'frameCount' && rejects[1].error.messageFa.includes('فریم') &&
      !rejects[2].ok && rejects[2].error?.field === 'frameTicks' && rejects[2].error.messageFa.includes('فریم') &&
      !rejects[3].ok && rejects[3].error?.field === 'speed' && rejects[3].error.messageFa.includes('سرعت') &&
      !rejects[4].ok && rejects[4].error?.field === 'emitterTargetUuid' && rejects[4].error.messageFa.includes('موجود') &&
      !rejects[5].ok && rejects[5].error?.field === 'emitterTargetUuid' && rejects[5].error.messageFa.includes('پیدا نشد');

    // Lifetime cap via API (8 frames * 20 ticks > 120).
    await cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'frameCount', value: 8 } });
    const lifeReject = await cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'frameTicks', value: 20 } });
    const lifetimeOk = !lifeReject.ok && lifeReject.error?.field === 'frameTicks' && lifeReject.error.messageFa.includes('۱۲۰');
    await api('/undo', {});
    await api('/undo', {});

    // Unbound emitter warning; then clean binding.
    await cmd({ cmd: 'SetParticleField', uuid: SPARKLE, update: { field: 'emitterTargetUuid', value: null } });
    const unboundSnap = await snapshot();
    const unboundWarn = unboundSnap.validation.warnings.find((w) => w.code === 'particle.emitter_unbound');
    const unboundOk = !!unboundWarn && unboundWarn.field === 'emitterTargetUuid' && unboundWarn.messageFa.includes('هدف');
    await api('/undo', {});

    // Create particle -> duplicate -> undo.
    const created = await cmd({
      cmd: 'CreateParticle', id: 'firecraft:test_particle', nameFa: 'ذرهٔ تست', nameEn: 'Test Particle', motion: 'fall'
    });
    const createdUuid = created.outcome?.createdNodes?.[0];
    const snapCreated = await snapshot();
    const createdOk =
      created.ok &&
      snapCreated.project.nodes[createdUuid]?.motion === 'fall' &&
      snapCreated.particlePreview[createdUuid]?.frames.length === 4 &&
      snapCreated.particlePreview[createdUuid]?.totalTicks === 16;
    const duplicate = await cmd({
      cmd: 'CreateParticle', id: 'firecraft:test_particle', nameFa: 'تکراری', nameEn: 'Dup', motion: 'rise'
    });
    const duplicateOk = !duplicate.ok && duplicate.error?.field === 'id' && duplicate.error.messageFa.includes('شناسه');
    const undoRes = await api('/undo', {});
    const createUndoOk = undoRes.ok && !(await snapshot()).project.nodes[createdUuid];

    // Export: frame assets/description, client class/provider, registry, lang.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const read = (rel) => (existsSync(resolve(exportDir, rel)) ? readFileSync(resolve(exportDir, rel), 'utf8') : '');
    const sparkleJson = read('src/main/resources/assets/firecraft/particles/ember_sparkle.json');
    const ashJson = read('src/main/resources/assets/firecraft/particles/ember_ash.json');
    const sparkleJava = read('src/client/java/com/blockia/firecraft/client/EmberSparkleParticle.java');
    const ashJava = read('src/client/java/com/blockia/firecraft/client/EmberAshParticle.java');
    const clientJava = read('src/client/java/com/blockia/firecraft/client/FirecraftClient.java');
    const modParticles = read('src/main/java/com/blockia/firecraft/registry/ModParticles.java');
    const mainJava = read('src/main/java/com/blockia/firecraft/FirecraftMod.java');
    const faLang = read('src/main/resources/assets/firecraft/lang/fa_ir.json');
    const pngOk = (rel) => {
      const p = resolve(exportDir, rel);
      if (!existsSync(p)) return false;
      const b = readFileSync(p);
      return b.length > 20 && b[0] === 0x89 && b[1] === 0x50 && b[2] === 0x4e && b[3] === 0x47;
    };
    const framePngsOk =
      [0, 1, 2, 3].every((i) => pngOk(`src/main/resources/assets/firecraft/textures/particle/ember_sparkle_${i}.png`)) &&
      [0, 1, 2].every((i) => pngOk(`src/main/resources/assets/firecraft/textures/particle/ember_ash_${i}.png`));
    const exportOk =
      exported.ok &&
      sparkleJson.includes('firecraft:ember_sparkle_0') &&
      sparkleJson.includes('firecraft:ember_sparkle_3') &&
      ashJson.includes('firecraft:ember_ash_2') &&
      framePngsOk &&
      sparkleJava.includes('FRAME_COUNT = 4') &&
      sparkleJava.includes('FRAME_TICKS = 4') &&
      sparkleJava.includes('TOTAL_TICKS = 16') &&
      sparkleJava.includes('MOTION = 0') &&
      sparkleJava.includes('this.setLifetime(TOTAL_TICKS);') &&
      sparkleJava.includes('SingleQuadParticle.Layer.TRANSLUCENT') &&
      ashJava.includes('FRAME_COUNT = 3') &&
      ashJava.includes('FRAME_TICKS = 5') &&
      ashJava.includes('TOTAL_TICKS = 15') &&
      ashJava.includes('MOTION = 2') &&
      clientJava.includes('ParticleProvider<SimpleParticleType> EMBER_SPARKLEProvider') &&
      clientJava.includes('Registry.register(BuiltInClientRegistries.PARTICLE_PROVIDER, ResourceKey.create(ClientRegistries.PARTICLE_PROVIDER, FirecraftMod.id("ember_sparkle")), EMBER_SPARKLEProvider);') &&
      modParticles.includes('new SimpleParticleType(false)') &&
      modParticles.includes('Blockia particles:') &&
      mainJava.includes('ModParticles.register();') &&
      faLang.includes('particle.firecraft.ember_sparkle') &&
      faLang.includes('جرقهٔ اخگر');
    rmSync(exportDir, { recursive: true, force: true });

    const metrics = {
      ok:
        fixtureOk && preview3dOk && humanCopy && frameAdvanceOk && motionOk && motionUndoOk &&
        colorOk && colorUndoOk && countOk && countUndoOk && ticksOk && ticksUndoOk &&
        speedOk && speedUndoOk && emitterKindOk && emitterBindOk && emitterTargetUndoOk &&
        emitterKindUndoOk && rejectsOk && lifetimeOk && unboundOk && createdOk &&
        duplicateOk && createUndoOk && exportOk,
      fixtureOk, preview3dOk, humanCopy, frameAdvanceOk, motionOk, motionUndoOk,
      colorOk, colorUndoOk, countOk, countUndoOk, ticksOk, ticksUndoOk,
      speedOk, speedUndoOk, emitterKindOk, emitterBindOk, emitterTargetUndoOk,
      emitterKindUndoOk, rejectsOk, lifetimeOk, unboundOk, createdOk,
      duplicateOk, createUndoOk, exportOk,
      frameElapsed, previewVisual1: pv1, previewVisual2: pv2
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/particle-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    await browser.close();
    server.kill();
    rmSync(exportDir, { recursive: true, force: true });
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
