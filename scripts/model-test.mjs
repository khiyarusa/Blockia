#!/usr/bin/env node
// Stage 15 gate: box element editor, per-face UV editor + atlas view, rotation
// limits, display transforms, Persian bounds validation, presets and 3D preview.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4390;
const MODEL = 'e1111111-1111-4111-8111-111111111111';
const exportDir = '/tmp/blockia-model-test-export';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--model-demo'],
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
  const modelNode = async (uuid = MODEL) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_lantern_model');
      window.__blockiaApp.openScreen('model');
    });
    await page.locator('[data-testid="model-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(320);

    const initial = await modelNode();
    const initialOk =
      initial.elements.length === 2 &&
      initial.parent === 'minecraft:item/handheld' &&
      initial.elements[1].rotation[1] === 45 &&
      initial.elements[1].origin.join(',') === '8,10,8' &&
      initial.display.hand.scale[0] < 1;
    const text = await page.locator('[data-testid="model-section"]').innerText();
    const humanCopy =
      text.includes('قالب آمادهٔ مدل') &&
      text.includes('جعبه‌های مدل') &&
      text.includes('UV هر ضلع') &&
      text.includes('اطلس بافت') &&
      text.includes('جای نمایش مدل') &&
      text.includes('فقط یک محور');
    const atlasVisible = await page.locator('[data-testid="model-atlas"]').isVisible();
    const uvRectBox = await page.locator('[data-testid="model-atlas-uv-rect"]').boundingBox();
    const atlasOk = atlasVisible && uvRectBox && uvRectBox.width > 20 && uvRectBox.height > 20;
    const visual = await page.evaluate(() => window.__blockiaPreview?.getModelVisual?.());
    const previewOk = visual && visual.selectedKind === 'model' && visual.elements === 2;

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });
    const setNumber = async (testid, value) => {
      const before = await rev();
      await page.locator(`[data-testid="${testid}"]`).evaluate((el, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      }, value);
      await waitRev(before);
    };
    // UV editor: select face, edit uv via Command Bus, atlas rect updates, undo.
    await page.locator('[data-testid="model-face-south"]').click();
    await page.waitForTimeout(120);
    const activeFaceSouth = await page.locator('[data-testid="model-face-south"]').evaluate((el) => el.getAttribute('aria-selected') === 'true');
    let before = await rev();
    await page.locator('[data-testid="model-uv-2"]').evaluate((el) => {
      el.value = '7';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitRev(before);
    const uvEditedOk = (await modelNode()).elements[0].faces.south[2] === 7;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const uvUndoOk = (await modelNode()).elements[0].faces.south[2] === 8;

    // Element bounds rejected in Persian exactly at the field.
    let beforeRev = await rev();
    await page.locator('[data-testid="model-from-0"]').evaluate((el) => {
      el.value = '-17';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForTimeout(550);
    const boundsRejected =
      (await rev()) === beforeRev &&
      (await modelNode()).elements[0].from[0] === 4 &&
      (await page.locator('.field-error').allInnerTexts()).some((t) => t.includes('-۱۶') && t.includes('شروع'));
    // Restore displayed input by re-syncing selection.
    await page.locator('[data-testid="model-element-select-0"]').click();
    await page.waitForTimeout(120);

    // Multi-axis rotation rejected; single axis 22.5 accepted; undo restores.
    await page.locator('[data-testid="model-element-select-1"]').click();
    await page.waitForTimeout(120);
    beforeRev = await rev();
    await page.locator('[data-testid="model-rotation-0"]').evaluate((el) => {
      el.value = '22.5';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForTimeout(500);
    const multiAxisRejected =
      (await rev()) === beforeRev &&
      (await modelNode()).elements[1].rotation[1] === 45 &&
      (await page.locator('.field-error').allInnerTexts()).some((t) => t.includes('یک محور'));
    await page.locator('[data-testid="model-element-select-1"]').click();
    await page.locator('[data-testid="model-element-select-0"]').click();
    await page.locator('[data-testid="model-element-select-1"]').click();
    await page.waitForTimeout(150);

    // Change single rotation axis to 22.5.
    before = await rev();
    await page.locator('[data-testid="model-rotation-1"]').evaluate((el) => {
      el.value = '22.5';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitRev(before);
    const rotationOk = (await modelNode()).elements[1].rotation[1] === 22.5;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const rotationUndoOk = (await modelNode()).elements[1].rotation[1] === 45;

    // Add element, select it, edit bounds, remove, undo restore.
    before = await rev();
    await page.locator('[data-testid="model-add-element"]').click();
    await waitRev(before);
    const addedOk = (await modelNode()).elements.length === 3;
    await page.locator('[data-testid="model-element-select-2"]').click();
    await page.waitForTimeout(120);
    await setNumber('model-to-0', 12);
    const boundsEditOk = (await modelNode()).elements[2].to[0] === 12;
    before = await rev();
    await page.locator('[data-testid="model-element-remove-2"]').click();
    await waitRev(before);
    const removedOk = (await modelNode()).elements.length === 2;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const removeUndoOk = (await modelNode()).elements.length === 3;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const addUndoOk = (await modelNode()).elements.length === 2;

    // Display transforms (hand/gui/ground): change hand scale, undo.
    await page.locator('[data-testid="model-display-tab-hand"]').click();
    await page.waitForTimeout(120);
    before = await rev();
    await page.locator('[data-testid="model-display-hand-scale-0"]').evaluate((el) => {
      el.value = '0.5';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitRev(before);
    const displayOk = Math.abs((await modelNode()).display.hand.scale[0] - 0.5) < 0.0001;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const displayUndoOk = Math.abs((await modelNode()).display.hand.scale[0] - 0.85) < 0.001;

    // Preset cross and back to handheld.
    before = await rev();
    await page.locator('[data-testid="model-preset"]').selectOption('minecraft:block/cross');
    await waitRev(before);
    const presetOk = (await modelNode()).parent === 'minecraft:block/cross';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);

    // Export custom model and verify the item model is the custom model (no missing fallback).
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const customPath = resolve(exportDir, 'src/main/resources/assets/firecraft/models/custom/ember_lantern_model.json');
    const itemModelPath = resolve(exportDir, 'src/main/resources/assets/firecraft/models/item/ember_shard.json');
    const customOk =
      exported.ok &&
      existsSync(customPath) &&
      existsSync(itemModelPath) &&
      (() => {
        const c = JSON.parse(readFileSync(customPath, 'utf8'));
        const i = JSON.parse(readFileSync(itemModelPath, 'utf8'));
        return (
          c.parent === 'minecraft:item/handheld' &&
          c.elements?.length === 2 &&
          c.elements[1].rotation.axis === 'y' &&
          c.elements[1].rotation.angle === 45 &&
          c.display?.gui?.rotation?.[1] === 45 &&
          JSON.stringify(c) === JSON.stringify(i)
        );
      })();

    // New model creation from the object browser.
    await page.evaluate(() => window.__blockiaApp.openScreen('objects'));
    before = await rev();
    await page.locator('[data-testid="new-model"]').click();
    await waitRev(before);
    const created = await page.evaluate(
      () =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
          (n) => n.kind === 'model' && n.id === 'firecraft:box_model_2'
        ) ?? null
    );
    const createOk = !!created && (await page.locator('[data-testid="model-section"]').count()) === 1;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const createUndoOk = await page.evaluate(
      () =>
        !Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'model' && n.id === 'firecraft:box_model_2'
        )
    );

    const ok =
      initialOk &&
      humanCopy &&
      atlasOk &&
      previewOk &&
      activeFaceSouth &&
      uvEditedOk &&
      uvUndoOk &&
      boundsRejected &&
      multiAxisRejected &&
      rotationOk &&
      rotationUndoOk &&
      addedOk &&
      boundsEditOk &&
      removedOk &&
      removeUndoOk &&
      addUndoOk &&
      displayOk &&
      displayUndoOk &&
      presetOk &&
      customOk &&
      createOk &&
      createUndoOk;
    const metrics = {
      ok, initialOk, humanCopy, atlasOk, previewOk, activeFaceSouth, uvEditedOk, uvUndoOk,
      boundsRejected, multiAxisRejected, rotationOk, rotationUndoOk, addedOk, boundsEditOk,
      removedOk, removeUndoOk, addUndoOk, displayOk, displayUndoOk, presetOk, customOk,
      createOk, createUndoOk, visual
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/model-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!ok) process.exitCode = 1;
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
