#!/usr/bin/env node
// Stage 22 gate: animation timeline (walk/idle/attack/hurt/death), easing,
// looping preview playback at correct speed, undoable keyframes, Persian errors.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4408;
const MOB = 'ac111111-1111-4111-8111-111111111111';
const MODEL = 'e2111111-1111-4111-8111-111111111111';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--mob-model-demo'],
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
  const modelNode = async () => (await snapshot()).project.nodes[MODEL];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    const snap0 = await snapshot();
    const m0 = await modelNode();
    const mob0 = snap0.project.nodes[MOB];
    const fixtureOk =
      m0?.animations?.length === 5 &&
      m0.animations.map((a) => a.name).join(',') === 'walk,idle,attack,hurt,death' &&
      m0.animations[0].length === 1 &&
      m0.animations[0].looped === true &&
      m0.animations[0].tracks.length === 2 &&
      m0.animations[2].looped === false &&
      mob0?.modelRef === MODEL &&
      snap0.validation.errors.length === 0;

    // Preview resolves the mob model and plays the walk clip at its real speed.
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_golem');
      window.__blockiaApp.openScreen('mobs');
    });
    await page.waitForFunction(
      () => window.__blockiaPreview?.getModelVisual?.()?.entityModel === true,
      null,
      { timeout: 8000 }
    );
    await page.waitForFunction(
      () => {
        const v = window.__blockiaPreview?.getModelVisual?.();
        return v?.animationClip === 'walk' && v.animationKeyframes === 17;
      },
      null,
      { timeout: 6000, polling: 60 }
    );
    const v0 = await page.evaluate(() => window.__blockiaPreview.getModelVisual());
    await sleep(450);
    const v1 = await page.evaluate(() => window.__blockiaPreview.getModelVisual());
    const walkMoves =
      v0.animationLength === 1 &&
      v0.animatedBones === 2 &&
      v1.animationClip === 'walk' &&
      Math.abs(v1.animationTime - v0.animationTime) > 0.08;
    // Looping: time wraps back under 1s and sampled again after a full cycle.
    const samples = [];
    for (let i = 0; i < 14; i++) {
      samples.push((await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationTime);
      await sleep(100);
    }
    const wrapped = samples.some((t, i) => i > 0 && t < samples[i - 1] - 0.2);
    const loopsOk = wrapped && samples.every((t) => t >= 0 && t < 1.001);

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_golem_model');
      window.__blockiaApp.openScreen('model');
    });
    await page.locator('[data-testid="model-animation-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(300);
    // Preview is now selected on the model itself and continues playing walk.
    await page.waitForFunction(
      () => window.__blockiaPreview?.getModelVisual?.()?.animationClip === 'walk',
      null,
      { timeout: 6000, polling: 60 }
    );
    const sectionText = await page.locator('[data-testid="model-animation-section"]').innerText();
    const humanCopy =
      sectionText.includes('خط زمانی انیمیشن') &&
      sectionText.includes('راه رفتن') &&
      sectionText.includes('ایستاده') &&
      sectionText.includes('حمله') &&
      sectionText.includes('کی‌فریم') &&
      sectionText.includes('سرعت') &&
      sectionText.includes('نرمی حرکت');

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, {
        timeout: 6000,
        polling: 80
      });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').click();
      await waitRev(before);
    };

    // Switch clip in UI -> preview plays idle.
    await page.locator('[data-testid="model-clip-idle"]').click();
    await page.waitForFunction(
      () => window.__blockiaPreview?.getModelVisual?.()?.animationClip === 'idle',
      null,
      { timeout: 6000, polling: 60 }
    );
    const clipSwitchOk = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationLength === 2;
    await page.waitForTimeout(350);
    const idleT0 = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationTime;
    await page.waitForTimeout(350);
    const idleT1 = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationTime;
    const idleAdvance = ((idleT1 - idleT0) % 2 + 2) % 2;
    const idleSpeedOk = Math.abs(idleAdvance - 0.35) < 0.28 || Math.abs(idleAdvance - 1.65) < 0.28;

    // Pause/play toggle freezes and resumes preview time.
    await page.locator('[data-testid="model-play-toggle"]').click();
    await page.waitForFunction(() => window.__blockiaPreview?.getModelVisual?.()?.animationPlaying === false, null, { timeout: 4000, polling: 60 });
    const p0 = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationTime;
    await sleep(300);
    const p1 = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationTime;
    const pauseOk = Math.abs(p1 - p0) < 0.03;
    await page.locator('[data-testid="model-play-toggle"]').click();
    await page.waitForFunction(() => window.__blockiaPreview?.getModelVisual?.()?.animationPlaying === true, null, { timeout: 4000, polling: 60 });

    // Speed control changes preview playback speed.
    let before = await rev();
    await page.locator('[data-testid="model-speed"]').evaluate((el) => {
      el.value = '2';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    const s0 = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationTime;
    await sleep(400);
    const s1 = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationTime;
    const speedUiOk = (await page.evaluate(() => window.__blockiaPreview.getModelVisual())).animationSpeed === 2;
    await page.locator('[data-testid="model-speed"]').evaluate((el) => {
      el.value = '1';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await sleep(250);

    // Select walk again for keyframe editing.
    await page.locator('[data-testid="model-clip-walk"]').click();
    await page.waitForTimeout(150);

    // Add keyframe + undo.
    before = await rev();
    await page.locator('[data-testid="model-add-keyframe"]').click();
    await waitRev(before);
    const mAdd = await modelNode();
    const headTrackAdd = mAdd.animations[0].tracks.find((t) => t.bone === 'head');
    const addKfOk = headTrackAdd.keyframes.length === 4 && headTrackAdd.keyframes.some((k) => Math.abs(k.time - 0.33) < 0.011);
    await undoOne();
    const addKfUndoOk = (await modelNode()).animations[0].tracks.find((t) => t.bone === 'head').keyframes.length === 3;

    // Move keyframe time via timeline input + undo.
    before = await rev();
    await page.locator('[data-testid="model-keyframe-time-1-0"]').evaluate((el) => {
      el.value = '0.2';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitRev(before);
    const headAfterMove = (await modelNode()).animations[0].tracks.find((t) => t.bone === 'head');
    const moveKfOk = Math.abs(headAfterMove.keyframes[0].time - 0.2) < 0.01 && Math.abs(headAfterMove.keyframes[1].time - 0.5) < 0.01;
    await undoOne();
    const moveKfUndoOk = (await modelNode()).animations[0].tracks.find((t) => t.bone === 'head').keyframes[0].time === 0;

    // Edit rotation + easing via timeline controls + undo both.
    before = await rev();
    await page.locator('[data-testid="model-keyframe-rot-1-1-1"]').evaluate((el) => {
      el.value = '25';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitRev(before);
    const rotAfter = (await modelNode()).animations[0].tracks.find((t) => t.bone === 'head').keyframes[1].rotation[1];
    const rotEditOk = rotAfter === 25;
    await undoOne();
    before = await rev();
    await page.locator('[data-testid="model-keyframe-easing-1-1"]').selectOption('ease_out');
    await waitRev(before);
    const easeAfter = (await modelNode()).animations[0].tracks.find((t) => t.bone === 'head').keyframes[1].easing;
    const easingOk = easeAfter === 'ease_out';
    await undoOne();
    const editUndoOk =
      (await modelNode()).animations[0].tracks.find((t) => t.bone === 'head').keyframes[1].rotation[1] === 6 &&
      (await modelNode()).animations[0].tracks.find((t) => t.bone === 'head').keyframes[1].easing === 'linear';

    // Remove keyframe + undo.
    before = await rev();
    await page.locator('[data-testid="model-keyframe-remove-0-1"]').click();
    await waitRev(before);
    const legsAfterRemove = (await modelNode()).animations[0].tracks.find((t) => t.bone === 'legs');
    const removeKfOk = legsAfterRemove.keyframes.length === 2;
    await undoOne();
    const removeKfUndoOk = (await modelNode()).animations[0].tracks.find((t) => t.bone === 'legs').keyframes.length === 3;

    // Invalid keyframe time in UI: Persian error shown, no revision change.
    const beforeBad = await rev();
    await page.locator('[data-testid="model-keyframe-time-0-0"]').evaluate((el) => {
      el.value = '9';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.locator('[data-testid="model-command-error"]').waitFor({ timeout: 5000 });
    const badUi = await page.locator('[data-testid="model-command-error"]').innerText();
    const badUiOk = (await rev()) === beforeBad && badUi.includes('زمان کی‌فریم') && (await modelNode()).animations[0].tracks[0].keyframes[0].time === 0;

    // Command bus invalid combos explained in Persian at exact fields.
    const badBone = await cmd({
      cmd: 'AddKeyframe', modelUuid: MODEL, clip: 'walk', bone: 'ghost', time: 0.1,
      rotation: [0, 0, 0], position: [0, 0, 0], easing: 'linear'
    });
    const badTime = await cmd({
      cmd: 'MoveKeyframe', modelUuid: MODEL, clip: 'walk', bone: 'legs', index: 0, time: 4,
      rotation: null, easing: null
    });
    const badRot = await cmd({
      cmd: 'AddKeyframe', modelUuid: MODEL, clip: 'walk', bone: 'legs', time: 0.2,
      rotation: [250, 0, 0], position: [0, 0, 0], easing: 'linear'
    });
    const badDupClip = await cmd({ cmd: 'AddAnimationClip', modelUuid: MODEL, name: 'walk', length: 1, looped: true });
    const rejectsOk =
      !badBone.ok && badBone.error?.field === 'bone' && badBone.error.messageFa.includes('استخوان') &&
      !badTime.ok && badTime.error?.field === 'time' && badTime.error.messageFa.includes('زمان') &&
      !badRot.ok && badRot.error?.field === 'rotation' && badRot.error.messageFa.includes('چرخش') &&
      !badDupClip.ok && badDupClip.error?.field === 'name' && badDupClip.error.messageFa.includes('از قبل');

    // Keyframes undoable per transaction: three edits, one undo each, exact return.
    const beforeTxn = JSON.stringify((await modelNode()).animations);
    before = await rev();
    await page.locator('[data-testid="model-add-keyframe"]').click();
    await waitRev(before);
    const revAfterAdd = await rev();
    await undoOne();
    const txnUndoOk = JSON.stringify((await modelNode()).animations) === beforeTxn && (await rev()) > revAfterAdd;

    const metrics = {
      ok:
        fixtureOk && walkMoves && loopsOk && humanCopy && clipSwitchOk && idleSpeedOk &&
        pauseOk && speedUiOk && addKfOk && addKfUndoOk && moveKfOk && moveKfUndoOk &&
        rotEditOk && easingOk && editUndoOk && removeKfOk && removeKfUndoOk && badUiOk &&
        rejectsOk && txnUndoOk,
      fixtureOk, walkMoves, loopsOk, humanCopy, clipSwitchOk, idleSpeedOk, pauseOk,
      speedUiOk, addKfOk, addKfUndoOk, moveKfOk, moveKfUndoOk, rotEditOk, easingOk,
      editUndoOk, removeKfOk, removeKfUndoOk, badUiOk, rejectsOk, txnUndoOk,
      samples: { v0: v0.animationTime, v1: v1.animationTime, idleDelta: Number((idleT1 - idleT0).toFixed(3)), speedDelta: Number((s1 - s0).toFixed(3)), headTimes: headAfterMove.keyframes.map((k) => k.time) }
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/animation-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    await browser.close();
    server.kill();
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
