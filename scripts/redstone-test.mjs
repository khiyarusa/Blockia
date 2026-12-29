#!/usr/bin/env node
// Stage 44 gate: redstone presets (lever/lamp/button/observer), 0-15 power
// validation in Persian, comparator/wire preview math, command undo, export
// Java/assets, 3D preview telemetry and UI wiring panel.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4484;
const exportDir = '/tmp/blockia-redstone-export';
const projectDir = '/tmp/blockia-redstone-project';
const LEVER = 'c4400001-1111-4111-8111-111111111111';
const LAMP = 'c4400002-1111-4111-8111-111111111111';
const BUTTON = 'c4400003-1111-4111-8111-111111111111';
const OBSERVER = 'c4400004-1111-4111-8111-111111111111';
const MACHINE = 'c3333333-3333-4333-8333-333333333333';

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--redstone-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; }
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
  const setField = (uuid, update) => cmd({ cmd: 'SetRedstoneField', uuid, update });

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const snap0 = await snapshot();
    const n = snap0.project.nodes;
    const lever = n[LEVER];
    const lamp = n[LAMP];
    const button = n[BUTTON];
    const observer = n[OBSERVER];
    const pvLever = snap0.redstonePreview[LEVER];
    const pvLamp = snap0.redstonePreview[LAMP];
    const pvButton = snap0.redstonePreview[BUTTON];
    const pvObserver = snap0.redstonePreview[OBSERVER];
    const fixtureOk =
      lever.kind === 'redstone' && lever.preset === 'lever' && lever.power === 15 && lever.pulseTicks === 4 &&
      lever.threshold === 0 && lever.pistonMovable === true && lever.behaviorSentence.includes('راست‌کلیک') &&
      lamp.kind === 'redstone' && lamp.preset === 'lamp' && lamp.power === 0 && lamp.threshold === 1 &&
      button.preset === 'button' && button.power === 15 && button.pulseTicks === 20 &&
      observer.preset === 'observer' && observer.power === 15 && observer.pulseTicks === 4 &&
      snap0.validation.errors.length === 0 &&
      pvLever.presetLabelFa.includes('اهرم') &&
      pvLever.sourceOutput === 15 &&
      pvLever.comparatorCompareOut === 15 &&
      pvLever.comparatorSubtractOut === 15 &&
      pvLever.wirePoints.length === 16 &&
      pvLever.wirePoints[0].strength === 15 &&
      pvLever.wirePoints[15].strength === 0 &&
      pvLever.texturePixels.length === 16 * 16 * 4 &&
      pvLever.behaviorSentence.includes('سیگنال 15') &&
      pvLamp.sourceOutput === 0 && pvLamp.threshold === 1 &&
      pvLamp.powerLabelFa.includes('مصرف‌کننده') &&
      pvButton.behaviorSentence.includes('20 تیک') &&
      pvObserver.behaviorSentence.includes('عوض بشه');

    // Persian 0..15 validation via Command Bus + preview math edits + undo.
    const rejectPower = await setField(LEVER, { field: 'power', value: 16 });
    const rejectThreshold = await setField(LAMP, { field: 'threshold', value: 16 });
    const rejectPulse = await setField(BUTTON, { field: 'pulseTicks', value: 0 });
    const rejectSide = await setField(LEVER, { field: 'sideStrength', value: 16 });
    const rejectsOk =
      rejectPower.ok === false && rejectPower.error?.messageFa?.includes('۰ تا ۱۵') && rejectPower.error?.field === 'power' &&
      rejectThreshold.ok === false && rejectThreshold.error?.messageFa?.includes('۰ تا ۱۵') &&
      rejectPulse.ok === false && rejectPulse.error?.messageFa?.includes('۱ تا ۲۰۰') &&
      rejectSide.ok === false && rejectSide.error?.messageFa?.includes('۰ تا ۱۵');
    const power9 = await setField(LEVER, { field: 'power', value: 9 });
    const side4 = await setField(LEVER, { field: 'sideStrength', value: 4 });
    const subtract = await setField(LEVER, { field: 'comparatorMode', value: 'subtract' });
    const snapEdit = await snapshot();
    const pvEdit = snapEdit.redstonePreview[LEVER];
    const previewEditOk =
      power9.ok === true && side4.ok === true && subtract.ok === true &&
      snapEdit.project.nodes[LEVER].power === 9 &&
      snapEdit.project.nodes[LEVER].sideStrength === 4 &&
      snapEdit.project.nodes[LEVER].comparatorMode === 'subtract' &&
      pvEdit.sourceOutput === 9 &&
      pvEdit.comparatorCompareOut === 9 &&
      pvEdit.comparatorSubtractOut === 5 &&
      pvEdit.comparatorActiveOut === 5 &&
      pvEdit.wirePoints[9].strength === 0;
    const undo1 = await api('/undo', {});
    const undo2 = await api('/undo', {});
    const undo3 = await api('/undo', {});
    const snapUndo = await snapshot();
    const undoOk =
      undo1.ok === true && undo2.ok === true && undo3.ok === true &&
      snapUndo.project.nodes[LEVER].power === 15 &&
      snapUndo.project.nodes[LEVER].sideStrength === 0 &&
      snapUndo.project.nodes[LEVER].comparatorMode === 'compare';
    const sentence = await setField(LEVER, { field: 'behaviorSentence', value: 'با کلیک، برق همه‌جا رو روشن می‌کنه.' });
    const piston = await setField(LEVER, { field: 'pistonMovable', value: false });
    const snapSp = await snapshot();
    const sentenceOk =
      sentence.ok === true && piston.ok === true &&
      snapSp.project.nodes[LEVER].behaviorSentence === 'با کلیک، برق همه‌جا رو روشن می‌کنه.' &&
      snapSp.project.nodes[LEVER].pistonMovable === false;
    await api('/undo', {});
    await api('/undo', {});
    const presetSwitch = await setField(LEVER, { field: 'preset', value: 'button' });
    const snapPreset = await snapshot();
    const presetOk =
      presetSwitch.ok === true &&
      snapPreset.project.nodes[LEVER].preset === 'button' &&
      snapPreset.project.nodes[LEVER].pulseTicks === 20;
    await api('/undo', {});
    const createRes = await cmd({
      cmd: 'CreateRedstone',
      id: 'firecraft:test_observer',
      nameFa: 'ناظر تست',
      nameEn: 'Test Observer',
      preset: 'observer'
    });
    const snapCreated = await snapshot();
    const created = Object.values(snapCreated.project.nodes).find((x) => x.kind === 'redstone' && x.id === 'firecraft:test_observer');
    const dupReject = await cmd({ cmd: 'CreateRedstone', id: 'firecraft:test_observer', nameFa: 'تکراری', nameEn: 'Dup', preset: 'lever' });
    const createOk =
      createRes.ok === true && Boolean(created) && created.preset === 'observer' && created.power === 15 &&
      dupReject.ok === false && dupReject.error?.messageFa?.includes('شناسه');
    const deleted = await cmd({ cmd: 'DeleteNode', uuid: created.uuid });
    const restored = await api('/undo', {});
    const deleteUndoOk =
      deleted.ok === true && restored.ok === true &&
      Boolean(Object.values(restored.snapshot.project.nodes).find((x) => x.kind === 'redstone' && x.id === 'firecraft:test_observer'));
    // Clean up the created test observer before exporting the golden demo.
    await api('/undo', {});

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const text = (p) => readFileSync(resolve(exportDir, p), 'utf8');
    let exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const leverJava = text('src/main/java/com/blockia/firecraft/block/EmberLeverBlock.java');
      const lampJava = text('src/main/java/com/blockia/firecraft/block/EmberLampBlock.java');
      const buttonJava = text('src/main/java/com/blockia/firecraft/block/EmberButtonBlock.java');
      const observerJava = text('src/main/java/com/blockia/firecraft/block/EmberObserverBlock.java');
      const reg = text('src/main/java/com/blockia/firecraft/registry/ModRedstoneBlocks.java');
      const mainJava = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
      const items = text('src/main/java/com/blockia/firecraft/registry/ModItems.java');
      const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
      const png = pngSize(readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/textures/block/ember_lever.png')));
      const bs = JSON.parse(text('src/main/resources/assets/firecraft/blockstates/ember_lever.json'));
      const lampBs = JSON.parse(text('src/main/resources/assets/firecraft/blockstates/ember_lamp.json'));
      exportFilesOk =
        leverJava.includes('extends LeverBlock') && leverJava.includes('SIGNAL_STRENGTH = 15') &&
        leverJava.includes('ownSignal') &&
        lampJava.includes('THRESHOLD = 1') && lampJava.includes('getBestNeighborSignal') && lampJava.includes('BooleanProperty LIT') &&
        buttonJava.includes('extends ButtonBlock') && buttonJava.includes('BlockSetType.DEFAULT_WOOD, 20') &&
        observerJava.includes('extends ObserverBlock') && observerJava.includes('DirectionalBlock.FACING') &&
        reg.includes('Blockia redstone:') && reg.includes('pushReaction(PushReaction.PUSH_PULL)') &&
        reg.includes('state.getValue(EmberLampBlock.LIT) ? 15 : 0') &&
        mainJava.includes('ModRedstoneBlocks.register();') &&
        items.includes('BlockItem(ModRedstoneBlocks.EMBER_LEVER') &&
        fa['block.firecraft.ember_lever'] === 'اهرم اخگر' &&
        en['block.firecraft.ember_lamp'] === 'Ember Lamp' &&
        png?.width === 16 && png?.height === 16 &&
        Object.keys(bs.variants).length === 24 &&
        Boolean(lampBs.variants['lit=true']) && Boolean(lampBs.variants['lit=false']) &&
        existsSync(resolve(exportDir, 'src/main/resources/data/firecraft/loot_table/blocks/ember_button.json')) &&
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/models/block/ember_observer.json'));
    }

    // 3D preview telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_lever');
      window.__blockiaApp.openScreen('redstone');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getRedstoneVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(500);
    const rv = await previewPage.evaluate(() => window.__blockiaPreview.getRedstoneVisual());
    const preview3dOk = rv.active === true && rv.preset === 'lever' && rv.power === 15 && rv.lit === true && rv.parts >= 6 && rv.wires === 5;
    await previewContext.close();

    // UI checks + Persian field error.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_lever');
      window.__blockiaApp.openScreen('redstone');
    });
    await page.locator('[data-testid="redstone-preview"]').waitFor({ timeout: 6000 });
    const sectionText = await page.locator('[data-testid="redstone-section"]').innerText();
    const previewText = await page.locator('[data-testid="redstone-preview"]').innerText();
    const wireText = await page.locator('[data-testid="redstone-wire"]').innerText();
    const compText = await page.locator('[data-testid="redstone-comparator-values"]').innerText();
    const powerInput = page.locator('[data-testid="redstone-power"]');
    await powerInput.fill('16');
    await powerInput.dispatchEvent('change');
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-testid="redstone-info"]');
      return document.querySelector('[data-testid="redstone-issues"]')?.textContent?.includes('۰ تا ۱۵') ||
        document.body.innerText.includes('قدرت سیگنال باید بین ۰ تا ۱۵');
    }, null, { timeout: 6000 }).catch(() => {});
    const errorText = await page.locator('body').innerText();
    await powerInput.fill('15');
    await powerInput.dispatchEvent('change');
    await page.waitForTimeout(300);
    const uiOk =
      sectionText.includes('قطعه‌های ردستون و سیم‌کشی') &&
      previewText.includes('اهرم') && previewText.includes('خروجی فعال') &&
      previewText.includes('آستانه') && previewText.includes('پیستون') &&
      wireText.includes('افت سیگنال') && compText.includes('مقایسه') && compText.includes('تفریق') &&
      errorText.includes('۰ تا ۱۵');
    // Wiring preview threshold via API updates is covered above; verify lamp preview text in UI by selecting it.
    await page.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_lamp'));
    await page.waitForTimeout(300);
    const lampText = await page.locator('[data-testid="redstone-preview"]').innerText();
    const lampUiOk = lampText.includes('چراغ ردستون') && lampText.includes('مصرف‌کننده');

    Object.assign(metrics, {
      fixtureOk, rejectsOk, previewEditOk, undoOk, sentenceOk, presetOk, createOk, deleteUndoOk,
      exportOk, exportFilesOk, preview3dOk, uiOk, lampUiOk,
      preview3d: rv,
      machineComparatorSourcePresent: Boolean(snap0.project.nodes[MACHINE]) && snap0.project.nodes[MACHINE].comparator === true
    });
    metrics.ok = Object.entries(metrics)
      .filter(([k]) => k !== 'ok' && k !== 'preview3d' && k !== 'machineComparatorSourcePresent')
      .every(([, v]) => v === true) && metrics.machineComparatorSourcePresent;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/redstone-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
