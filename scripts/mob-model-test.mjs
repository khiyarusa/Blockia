#!/usr/bin/env node
// Stage 21 gate: entity box/bone model editor, UV guides aligned to 64x32
// texture resolution, .bbmodel entity import, lit idle mob model preview.
import { spawn } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4406;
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
  const modelNode = async (uuid = MODEL) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({
    args: ['--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows']
  });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_golem');
      window.__blockiaApp.openScreen('mobs');
    });
    await page.locator('[data-testid="mob-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(350);

    const snap0 = await snapshot();
    const m0 = await modelNode();
    const mob0 = snap0.project.nodes[MOB];
    const fixtureOk =
      m0?.kind === 'model' &&
      m0.entity === true &&
      m0.parent === 'minecraft:entity/entity' &&
      m0.id === 'firecraft:ember_golem_model' &&
      m0.bones?.length === 3 &&
      m0.bones.map((b) => b.name).join(',') === 'head,body,legs' &&
      m0.bones[0].parent === 'body' &&
      m0.bones[0].pivot.join(',') === '0,24,0' &&
      m0.resolution?.join(',') === '64,32' &&
      m0.elements.length === 3 &&
      m0.elements.map((e) => e.bone).join(',') === 'head,body,legs' &&
      mob0?.modelRef === MODEL &&
      snap0.validation.errors.length === 0;

    // Mob selected -> preview resolves bound entity model, lit + animated idle.
    await page.waitForFunction(() => window.__blockiaPreview?.getModelVisual?.()?.entityModel === true, null, { timeout: 8000 });
    const visual0 = await page.evaluate(() => ({
      model: window.__blockiaPreview.getModelVisual(),
      block: window.__blockiaPreview.getBlockVisual(),
      stats: window.__blockiaPreview.getSceneStats()
    }));
    const previewOk =
      visual0.model?.selectedKind === 'mob' &&
      visual0.model?.elements === 3 &&
      visual0.model?.bones === 3 &&
      visual0.model?.entityModel === true &&
      visual0.block?.lightIntensity > 0 &&
      visual0.stats?.calls >= 1;
    // Sample the live idle animation over a bounded window instead of a
    // single before/after pair (a rebuild frame can briefly reset the pose).
    const idleSample = await page.evaluate(async () => {
      const samples = [];
      for (let i = 0; i < 24; i += 1) {
        const v = window.__blockiaPreview?.getModelVisual?.();
        if (v) samples.push({ idleOffset: v.idleOffset, headYaw: v.headYaw });
        await new Promise((r) => setTimeout(r, 60));
      }
      const offsets = samples.map((s) => s.idleOffset);
      const yaws = samples.map((s) => s.headYaw);
      return {
        count: samples.length,
        initial: offsets[0] ?? 0,
        later: offsets[offsets.length - 1] ?? 0,
        offsetRange: offsets.length ? Math.max(...offsets) - Math.min(...offsets) : 0,
        yawRange: yaws.length ? Math.max(...yaws) - Math.min(...yaws) : 0
      };
    });
    const idleOk =
      idleSample.count >= 10 &&
      (idleSample.offsetRange > 0.002 || idleSample.yawRange > 0.002);

    // Open the entity model editor.
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_golem_model');
      window.__blockiaApp.openScreen('model');
    });
    await page.locator('[data-testid="model-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(300);
    const text = await page.locator('[data-testid="model-section"]').innerText();
    const humanCopy =
      text.includes('ویرایشگر مدل و استخوان موجود') &&
      text.includes('استخوان‌ها (بون‌ها)') &&
      text.includes('اندازهٔ بافت (رزولوشن)') &&
      text.includes('راهنمای UV همهٔ جعبه‌ها') &&
      text.includes('بدون والد') &&
      text.includes('استخوان این جعبه');
    const entitySection = await page.locator('[data-testid="model-entity-section"]').isVisible();
    const resolutionText = await page.locator('[data-testid="model-resolution"]').innerText();
    const resolutionOk =
      resolutionText.includes('۶۴') && resolutionText.includes('۳۲') && entitySection;

    // UV guides align with actual atlas geometry and UV data attributes.
    const atlasBox = await page.locator('[data-testid="model-atlas"]').boundingBox();
    const guideInfo = await page.evaluate(() => {
      const atlas = document.querySelector('[data-testid="model-atlas"]');
      const guides = [...document.querySelectorAll('[data-testid^="uv-guide-"]')].map((el) => {
        const r = el.getBoundingClientRect();
        return {
          testid: el.getAttribute('data-testid'),
          x: Number(el.getAttribute('data-x')),
          y: Number(el.getAttribute('data-y')),
          w: Number(el.getAttribute('data-w')),
          h: Number(el.getAttribute('data-h')),
          bone: el.getAttribute('data-bone'),
          box: { x: r.x, y: r.y, w: r.width, h: r.height }
        };
      });
      const svg = document.querySelector('[data-testid="model-uv-guides"]');
      return {
        resW: Number(atlas?.getAttribute('data-res-w')),
        resH: Number(atlas?.getAttribute('data-res-h')),
        viewW: Number(svg?.getAttribute('data-view-w')),
        viewH: Number(svg?.getAttribute('data-view-h')),
        guides
      };
    });
    const near = (a, b, tol = 2.5) => Math.abs(a - b) <= tol;
    const g0 = guideInfo.guides[0];
    const g1 = guideInfo.guides[1];
    const g2 = guideInfo.guides[2];
    const uvGuidesOk =
      guideInfo.resW === 64 &&
      guideInfo.resH === 32 &&
      guideInfo.viewW === 64 &&
      guideInfo.viewH === 32 &&
      guideInfo.guides.length === 3 &&
      g0.x === 0 && g0.y === 0 && g0.w === 8 && g0.h === 8 && g0.bone === 'head' &&
      g1.x === 16 && g1.y === 16 && g1.w === 28 && g1.h === 28 && g1.bone === 'body' &&
      g2.x === 0 && g2.y === 16 && g2.w === 10 && g2.h === 28 && g2.bone === 'legs' &&
      !!atlasBox &&
      near(g0.box.x - atlasBox.x, (0 / 64) * atlasBox.width) &&
      near(g0.box.w, (8 / 64) * atlasBox.width) &&
      near(g1.box.x - atlasBox.x, (16 / 64) * atlasBox.width) &&
      near(g1.box.y - atlasBox.y, (16 / 32) * atlasBox.height) &&
      near(g1.box.w, (12 / 64) * atlasBox.width) &&
      near(g2.box.h, (12 / 32) * atlasBox.height);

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
    const setInput = async (testid, value, wait = true) => {
      const before = await rev();
      await page.locator(`[data-testid="${testid}"]`).evaluate((el, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      }, value);
      if (wait) await waitRev(before);
    };

    // Bone add/edit/remove + exact undo.
    let before = await rev();
    await page.locator('[data-testid="model-add-bone"]').click();
    await waitRev(before);
    const afterAdd = await modelNode();
    const addBoneOk =
      afterAdd.bones.length === 4 &&
      afterAdd.bones[3].name === 'bone_4' &&
      afterAdd.bones[3].parent === 'legs';
    await undoOne();
    const addBoneUndoOk = (await modelNode()).bones.length === 3;

    await setInput('model-bone-pivot-0-1', 25);
    const boneEditOk = (await modelNode()).bones[0].pivot[1] === 25;
    await undoOne();
    const boneEditUndoOk = (await modelNode()).bones[0].pivot[1] === 24;

    before = await rev();
    await page.locator('[data-testid="model-add-bone"]').click();
    await waitRev(before);
    before = await rev();
    await page.locator('[data-testid="model-bone-remove-3"]').click();
    await waitRev(before);
    const removeBoneOk = (await modelNode()).bones.length === 3;
    await undoOne();
    const removeUndoOk = (await modelNode()).bones.length === 4;
    await undoOne();
    const removeUndoAddOk = (await modelNode()).bones.length === 3;

    // Box -> bone assignment + undo.
    await page.locator('[data-testid="model-element-select-2"]').click();
    await page.waitForTimeout(120);
    before = await rev();
    await page.locator('[data-testid="model-element-bone"]').selectOption('head');
    await waitRev(before);
    const elementBoneOk = (await modelNode()).elements[2].bone === 'head';
    await undoOne();
    const elementBoneUndoOk = (await modelNode()).elements[2].bone === 'legs';

    // Resolution change + UV overflow rejection (Persian) + undo.
    await setInput('model-res-w', 32);
    const afterResize = await modelNode();
    const resizeOk = afterResize.resolution.join(',') === '32,32';
    const atlasAfter = await page.evaluate(() => ({
      w: document.querySelector('[data-testid="model-atlas"]')?.getAttribute('data-res-w'),
      h: document.querySelector('[data-testid="model-atlas"]')?.getAttribute('data-res-h')
    }));
    const resizeGuideOk = atlasAfter.w === '32' && atlasAfter.h === '32';
    before = await rev();
    await page.locator('[data-testid="model-res-w"]').evaluate((el) => {
      el.value = '16';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.locator('[data-testid="model-command-error"]').waitFor({ timeout: 5000 });
    const overflowError = await page.locator('[data-testid="model-command-error"]').innerText();
    const overflowRejectOk =
      (await rev()) === before &&
      (await modelNode()).resolution.join(',') === '32,32' &&
      (overflowError.includes('بافت') || overflowError.includes('16')) &&
      (await page.locator('.field-error').allInnerTexts()).some((t) => t.includes('بافت'));
    await undoOne();
    const resizeUndoOk = (await modelNode()).resolution.join(',') === '64,32';

    // Import sample entity .bbmodel through the real file input.
    const samplePath = resolve(root, 'fixtures/sample-entity.bbmodel');
    before = await rev();
    await page.locator('[data-testid="model-import-file"]').setInputFiles(samplePath);
    await waitRev(before);
    await page.waitForFunction(
      () =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'model' && n.id === 'firecraft:sample_entity'
        ),
      null,
      { timeout: 6000, polling: 80 }
    );
    const imported = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
        (n) => n.kind === 'model' && n.id === 'firecraft:sample_entity'
      ) ?? null
    );
    const importOk =
      !!imported &&
      imported.entity === true &&
      imported.parent === 'minecraft:entity/entity' &&
      imported.bones?.length === 3 &&
      imported.bones.map((b) => b.name).join(',') === 'head,body,legs' &&
      imported.resolution?.join(',') === '64,32' &&
      imported.elements?.length === 3 &&
      imported.elements.map((e) => e.bone).join(',') === 'head,body,legs';
    await undoOne();
    const importUndoOk =
      !Object.values((await snapshot()).project.nodes).some(
        (n) => n.kind === 'model' && n.id === 'firecraft:sample_entity'
      );

    // Invalid .bbmodel shows Persian error and does not create a model.
    const badPath = '/tmp/blockia-bad-bbmodel.bbmodel';
    writeFileSync(
      badPath,
      '{"meta":{"model_identifier":"bad","model_format":"modded_entity"},"elements":[{"name":"huge","type":"cube","from":[0,0,0],"to":[99,4,4],"faces":{}}]}'
    );
    const countBefore = Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'model').length;
    await page.locator('[data-testid="model-import-file"]').setInputFiles(badPath);
    await page.locator('[data-testid="model-import-error"]').waitFor({ timeout: 6000 });
    const badUiError = await page.locator('[data-testid="model-import-error"]').innerText();
    const countAfter = Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'model').length;
    const badImportOk =
      badUiError.includes('مختصات') && countAfter === countBefore;
    rmSync(badPath, { force: true });

    // Command bus rejects bad bones/source with exact Persian fields.
    const apiBadBone = await cmd({
      cmd: 'SetModelField',
      uuid: MODEL,
      update: { field: 'bones', value: [{ name: 'dup', pivot: [0, 0, 0], parent: null }, { name: 'dup', pivot: [0, 0, 0], parent: null }] }
    });
    const apiBadSource = await cmd({
      cmd: 'ImportBbModel',
      id: 'firecraft:bad_api',
      nameFa: 'خراب',
      nameEn: 'Bad',
      source: '{not json',
      textureRef: null
    });
    const rejectsOk =
      !apiBadBone.ok && apiBadBone.error?.field === 'bones[1].name' &&
      !apiBadSource.ok && apiBadSource.error?.field === 'source';

    const metrics = {
      ok:
        fixtureOk && previewOk && idleOk && humanCopy && resolutionOk && uvGuidesOk &&
        addBoneOk && addBoneUndoOk && boneEditOk && boneEditUndoOk && removeBoneOk &&
        removeUndoOk && removeUndoAddOk && elementBoneOk && elementBoneUndoOk &&
        resizeOk && resizeGuideOk && overflowRejectOk && resizeUndoOk && importOk &&
        importUndoOk && badImportOk && rejectsOk,
      fixtureOk,
      previewOk,
      idleOk,
      humanCopy,
      resolutionOk,
      uvGuidesOk,
      addBoneOk,
      addBoneUndoOk,
      boneEditOk,
      boneEditUndoOk,
      removeBoneOk,
      removeUndoOk,
      removeUndoAddOk,
      elementBoneOk,
      elementBoneUndoOk,
      resizeOk,
      resizeGuideOk,
      overflowRejectOk,
      resizeUndoOk,
      importOk,
      importUndoOk,
      badImportOk,
      rejectsOk,
      idleSample
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/mob-model-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    await browser.close();
    server.kill('SIGKILL');
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
