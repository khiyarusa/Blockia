#!/usr/bin/env node
// Stage 37 gate: dimension fixture, type/sky/fog/time/portal JSON, 3D diorama,
// edits/undo, Persian field rejects, create/delete flow and API rejects.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4455;
const exportDir = '/tmp/blockia-dimension-export';
const DIM = 'c8888888-8888-4888-8888-888888888888';

function clone(v) {
  return JSON.parse(JSON.stringify(v));
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--dimension-demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  let healthy = false;
  for (let i = 0; i < 60; i += 1) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) {
        healthy = true;
        break;
      }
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

  const metrics = { ok: false };
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const snap0 = await snapshot();
    const d0 = snap0.project.nodes[DIM];
    const pv0 = snap0.dimensionPreview[DIM];
    const fixtureOk =
      d0.kind === 'dimension' &&
      d0.id === 'firecraft:ember_realm' &&
      d0.nameFa === 'قلمرو اخگر' &&
      d0.nameEn === 'Ember Realm' &&
      d0.hasSkylight === true &&
      d0.hasCeiling === false &&
      d0.hasFixedTime === false &&
      d0.coordinateScale === 1 &&
      d0.minY === 0 &&
      d0.height === 256 &&
      d0.logicalHeight === 256 &&
      d0.ambientLight === 0.2 &&
      d0.skyColor === '#6a8cff' &&
      d0.fogColor === '#b0c8ff' &&
      d0.ambientColor === '#101018' &&
      d0.generator === 'flat' &&
      d0.topBlock === 'minecraft:grass_block' &&
      d0.portalBlock === 'firecraft:ember_block' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 1 &&
      snap0.validation.warnings[0].code === 'dimension.portal_data_only' &&
      snap0.validation.warnings[0].nodeUuid === DIM &&
      pv0.dimensionId === 'firecraft:ember_realm' &&
      pv0.typeId === 'firecraft:ember_realm_type' &&
      pv0.skyColor === '#6a8cff' &&
      pv0.fogColor === '#b0c8ff' &&
      pv0.ambientColor === '#101018' &&
      pv0.portalLabelFa.includes('firecraft:ember_block') &&
      pv0.generatorLabelFa.includes('زمین تخت') &&
      pv0.advancedNoteFa.includes('تله‌پورت') &&
      pv0.warningsFa.some((w) => w.includes('تله‌پورت')) &&
      pv0.dimensionJsonPreview.includes('"type": "firecraft:ember_realm_type"') &&
      pv0.dimensionJsonPreview.includes('"type": "minecraft:flat"') &&
      pv0.dimensionJsonPreview.includes('"block": "minecraft:grass_block"') &&
      pv0.typeJsonPreview.includes('"has_skylight": true') &&
      pv0.typeJsonPreview.includes('"minecraft:visual/sky_color": "#6a8cff"') &&
      pv0.typeJsonPreview.includes('"minecraft:visual/fog_color": "#b0c8ff"') &&
      pv0.summary.includes('firecraft:ember_realm|type:firecraft:ember_realm_type|skylight:true|ceiling:false|fixedtime:false|scale:1|minY:0|height:256|logical:256|sky:#6a8cff|fog:#b0c8ff|ambient:#101018|ambientLight:0.20|gen:flat|top:minecraft:grass_block|portal:firecraft:ember_block');

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const text = (p) => readFileSync(resolve(exportDir, p), 'utf8');
      try {
        const dimJson = JSON.parse(text('src/main/resources/data/firecraft/dimension/ember_realm.json'));
        const typeJson = JSON.parse(text('src/main/resources/data/firecraft/dimension_type/ember_realm_type.json'));
        const modDim = text('src/main/java/com/blockia/firecraft/registry/ModDimensions.java');
        const main = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
        const apis = text('BLOCKIA-APIS.md');
        const jsonOk =
          dimJson.type === 'firecraft:ember_realm_type' &&
          dimJson.generator?.type === 'minecraft:flat' &&
          dimJson.generator?.settings?.biome === 'minecraft:plains' &&
          dimJson.generator?.settings?.layers?.[3]?.block === 'minecraft:grass_block' &&
          typeJson.has_skylight === true &&
          typeJson.has_ceiling === false &&
          typeJson.has_fixed_time === false &&
          typeJson.height === 256 &&
          typeJson.logical_height === 256 &&
          typeJson.min_y === 0 &&
          typeJson.coordinate_scale === 1 &&
          typeJson.ambient_light === 0.2 &&
          typeJson.attributes?.['minecraft:visual/sky_color'] === '#6a8cff' &&
          typeJson.attributes?.['minecraft:visual/fog_color'] === '#b0c8ff' &&
          typeJson.attributes?.['minecraft:visual/ambient_light_color'] === '#101018' &&
          typeJson.default_clock === 'minecraft:overworld';
        const codeOk =
          modDim.includes('Blockia dimensions:') &&
          modDim.includes('firecraft:ember_realm|type:firecraft:ember_realm_type|skylight:true|ceiling:false|fixedtime:false|scale:1|minY:0|height:256|logical:256|sky:#6a8cff|fog:#b0c8ff|ambient:#101018|ambientLight:0.20|gen:flat|top:minecraft:grass_block|portal:firecraft:ember_block') &&
          main.includes('ModDimensions.log();') &&
          apis.includes('dimension_type/<id>_type.json') &&
          apis.includes('dimension_portal/<id>.json') &&
          apis.includes('data-only metadata');
        exportFilesOk = jsonOk && codeOk;
        metrics.exportDetail = { jsonOk, codeOk };
      } catch (e) {
        metrics.exportDetail = { error: String(e) };
      }
    }

    // Page 1: 3D dimension diorama telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_realm');
      window.__blockiaApp.openScreen('dimensions');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getDimensionVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const dv = await previewPage.evaluate(() => window.__blockiaPreview.getDimensionVisual());
    const preview3dOk =
      dv.active === true &&
      dv.id === 'firecraft:ember_realm' &&
      dv.skyColor === '#6a8cff' &&
      dv.fogColor === '#b0c8ff' &&
      dv.skylight === true &&
      dv.ceiling === false &&
      dv.fixedTime === false &&
      dv.scale === 1 &&
      dv.portal === 'firecraft:ember_block' &&
      dv.generator === 'flat' &&
      dv.parts >= 8;
    await previewContext.close();

    // Page 2: functional checks without WebGL.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_realm');
      window.__blockiaApp.openScreen('dimensions');
    });
    await page.locator('[data-testid="dimension-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const node = async (uuid = DIM) => (await snapshot()).project.nodes[uuid];
    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 60 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').evaluate((el) => el.click());
      await waitRev(before);
    };
    const fillChange = async (testId, value) => {
      const before = await rev();
      const loc = page.locator(`[data-testid="${testId}"]`);
      await loc.fill(String(value));
      await loc.dispatchEvent('change');
      await waitRev(before);
    };
    const selectChange = async (testId, value) => {
      const before = await rev();
      await page.locator(`[data-testid="${testId}"]`).selectOption(value);
      await waitRev(before);
    };
    const clickToggle = async (testId) => {
      const before = await rev();
      await page.locator(`[data-testid="${testId}"]`).click();
      await waitRev(before);
    };
    const bumpUndo = async () => {
      await fillChange('dimension-ambient-light', 0.3);
      await undoOne();
    };

    const sectionText = await page.locator('[data-testid="dimension-section"]').innerText();
    const warnText = await page.locator('[data-testid="dimension-warnings"]').innerText();
    const syncText = await page.locator('[data-testid="dimension-sync-note"]').innerText();
    const exportText = await page.locator('[data-testid="dimension-export-section"]').innerText();
    const dimJsonText = await page.locator('[data-testid="dimension-json-preview"]').innerText();
    const typeJsonText = await page.locator('[data-testid="dimension-type-json-preview"]').innerText();
    const humanCopy =
      sectionText.includes('عنوان بعد') &&
      sectionText.includes('آسمان، زمان و ارتفاع') &&
      sectionText.includes('تولید زمین و بلوک پورتال') &&
      sectionText.includes('نکته‌های مهم و محدودیت‌ها') &&
      sectionText.includes('فایل‌های خروجی این بعد') &&
      warnText.includes('تله‌پورت') &&
      warnText.includes('پورتال') &&
      syncText.includes('سرور') &&
      syncText.includes('بازیکن') &&
      syncText.includes('dimension_type') &&
      syncText.includes('JSON') &&
      exportText.includes('data/firecraft/dimension/ember_realm.json') &&
      exportText.includes('data/firecraft/dimension_type/ember_realm_type.json') &&
      exportText.includes('ModDimensions.java') &&
      dimJsonText.includes('"type": "minecraft:flat"') &&
      typeJsonText.includes('"minecraft:visual/sky_color": "#6a8cff"') &&
      !sectionText.includes('undefined');
    const previewDomOk =
      (await page.locator('[data-testid="dimension-json-preview"]').count()) === 1 &&
      (await page.locator('[data-testid="dimension-type-json-preview"]').count()) === 1 &&
      (await page.locator('[data-testid="dimension-warnings"] li').count()) >= 1 &&
      warnText.includes('firecraft:ember_block');

    // Title, colors, flags and numeric edits with undo.
    await fillChange('dimension-name-fa', 'قلمرو آزمون');
    const titleOk = (await node()).nameFa === 'قلمرو آزمون' && (await page.locator('[data-testid="dimension-preview-section"]').innerText()).includes('قلمرو آزمون');
    await undoOne();
    const titleUndoOk = (await node()).nameFa === 'قلمرو اخگر';
    await fillChange('dimension-name-en', 'Test Realm');
    const titleEnOk = (await node()).nameEn === 'Test Realm';
    await undoOne();
    await fillChange('dimension-sky-color', '#123456');
    const skyOk = (await node()).skyColor === '#123456' && (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"minecraft:visual/sky_color": "#123456"');
    await undoOne();
    const skyUndoOk = (await node()).skyColor === '#6a8cff';
    await fillChange('dimension-fog-color', '#223344');
    const fogOk = (await node()).fogColor === '#223344' && (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"minecraft:visual/fog_color": "#223344"');
    await undoOne();
    const fogUndoOk = (await node()).fogColor === '#b0c8ff';
    await fillChange('dimension-ambient-color', '#050505');
    const ambientColorOk = (await node()).ambientColor === '#050505';
    await undoOne();
    const ambientColorUndoOk = (await node()).ambientColor === '#101018';
    await clickToggle('dimension-ceiling');
    const ceilingOk =
      (await node()).hasCeiling === true &&
      (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"has_ceiling": true') &&
      (await page.locator('[data-testid="dimension-preview-section"]').innerText()).includes('سقف: دارد');
    await undoOne();
    const ceilingUndoOk = (await node()).hasCeiling === false;
    await clickToggle('dimension-fixed-time');
    const fixedOk =
      (await node()).hasFixedTime === true &&
      (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"has_fixed_time": true') &&
      (await page.locator('[data-testid="dimension-preview-section"]').innerText()).includes('زمان ثابت');
    await undoOne();
    const fixedUndoOk = (await node()).hasFixedTime === false;
    await clickToggle('dimension-skylight');
    const skylightOk =
      (await node()).hasSkylight === false &&
      (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"has_skylight": false') &&
      (await page.locator('[data-testid="dimension-preview-section"]').innerText()).includes('آسمان و نور خورشید: ندارد');
    await undoOne();
    const skylightUndoOk = (await node()).hasSkylight === true;
    await fillChange('dimension-ambient-light', 0.5);
    const ambientLightOk = (await node()).ambientLight === 0.5 && (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"ambient_light"');
    await undoOne();
    const ambientLightUndoOk = (await node()).ambientLight === 0.2;
    await fillChange('dimension-coordinate-scale', 8);
    const scaleOk = (await node()).coordinateScale === 8 && (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"coordinate_scale": 8');
    await undoOne();
    const scaleUndoOk = (await node()).coordinateScale === 1;
    await fillChange('dimension-min-y', -32);
    const minYOk = (await node()).minY === -32;
    await undoOne();
    const minYUndoOk = (await node()).minY === 0;
    await fillChange('dimension-logical-height', 128);
    await fillChange('dimension-height', 128);
    const heightOk =
      (await node()).logicalHeight === 128 &&
      (await node()).height === 128 &&
      (await snapshot()).dimensionPreview[DIM].typeJsonPreview.includes('"height": 128');
    await undoOne();
    await undoOne();
    const heightUndoOk = (await node()).height === 256 && (await node()).logicalHeight === 256;

    // Generator, top block and portal link edits with warnings.
    await selectChange('dimension-generator', 'noise');
    const noiseOk =
      (await node()).generator === 'noise' &&
      (await snapshot()).dimensionPreview[DIM].dimensionJsonPreview.includes('"type": "minecraft:noise"') &&
      (await snapshot()).validation.warnings.some((w) => w.code === 'dimension.noise_heavy' && w.nodeUuid === DIM) &&
      (await page.locator('[data-testid="dimension-generator-issue"]').innerText()).includes('نویزی');
    await undoOne();
    const noiseUndoOk = (await node()).generator === 'flat' && (await snapshot()).validation.warnings.length === 1;
    await fillChange('dimension-top-block', 'minecraft:stone');
    const topBlockOk =
      (await node()).topBlock === 'minecraft:stone' &&
      (await snapshot()).dimensionPreview[DIM].dimensionJsonPreview.includes('"block": "minecraft:stone"');
    await undoOne();
    const topBlockUndoOk = (await node()).topBlock === 'minecraft:grass_block';
    await selectChange('dimension-portal', '');
    const noPortalOk =
      (await node()).portalBlock === '' &&
      (await snapshot()).dimensionPreview[DIM].portalLabelFa.includes('بدون بلوک پورتال') &&
      (await snapshot()).validation.warnings.some((w) => w.code === 'dimension.portal_not_linked') &&
      (await page.locator('[data-testid="dimension-portal-issue"]').innerText()).includes('پورتال');
    await undoOne();
    const portalUndoOk =
      (await node()).portalBlock === 'firecraft:ember_block' &&
      (await snapshot()).validation.warnings.some((w) => w.code === 'dimension.portal_data_only');

    // UI rejected edits show Persian field errors and keep the dimension intact.
    await page.locator('[data-testid="dimension-sky-color"]').fill('blue');
    await page.locator('[data-testid="dimension-sky-color"]').dispatchEvent('change');
    await page.locator('[data-testid="dimension-sky-color-issue"]').waitFor({ timeout: 4000 });
    const uiSky = await page.locator('[data-testid="dimension-sky-color-issue"]').innerText();
    const uiSkyOk = uiSky.includes('#6a8cff') && (await node()).skyColor === '#6a8cff';
    await bumpUndo();
    await page.locator('[data-testid="dimension-height"]').fill('250');
    await page.locator('[data-testid="dimension-height"]').dispatchEvent('change');
    await page.locator('[data-testid="dimension-height-issue"]').waitFor({ timeout: 4000 });
    const uiHeight = await page.locator('[data-testid="dimension-height-issue"]').innerText();
    const uiHeightOk = uiHeight.includes('مضربی از ۱۶') && (await node()).height === 256;
    await bumpUndo();
    await page.locator('[data-testid="dimension-logical-height"]').fill('500');
    await page.locator('[data-testid="dimension-logical-height"]').dispatchEvent('change');
    await page.locator('[data-testid="dimension-logical-height-issue"]').waitFor({ timeout: 4000 });
    const uiLogical = await page.locator('[data-testid="dimension-logical-height-issue"]').innerText();
    const uiLogicalOk = uiLogical.includes('بیشتر نباشه') && (await node()).logicalHeight === 256;
    await bumpUndo();
    await page.locator('[data-testid="dimension-top-block"]').fill('firecraft:nope');
    await page.locator('[data-testid="dimension-top-block"]').dispatchEvent('change');
    await page.locator('[data-testid="dimension-top-block-issue"]').waitFor({ timeout: 4000 });
    const uiTop = await page.locator('[data-testid="dimension-top-block-issue"]').innerText();
    const uiTopOk = uiTop.includes('ساخته نشده') && (await node()).topBlock === 'minecraft:grass_block';
    await bumpUndo();

    // Create flow via UI: duplicate error, valid defaults + portal warning, delete + undo.
    await page.locator('[data-testid="dimension-new"]').click();
    await page.locator('[data-testid="dimension-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-dimension-fa"]').fill('بعد تست');
    await page.locator('[data-testid="new-dimension-en"]').fill('Test Dimension');
    await page.locator('[data-testid="new-dimension-id"]').fill('firecraft:ember_realm');
    await page.locator('[data-testid="create-dimension-submit"]').click();
    await page.locator('[data-testid="dimension-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="dimension-create-error"]').innerText();
    const dupUiOk =
      (dupText.includes('قبلاً') || dupText.includes('از قبل')) &&
      Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'dimension').length === 1;
    await page.locator('[data-testid="new-dimension-id"]').fill('firecraft:test_dimension');
    await page.locator('[data-testid="create-dimension-submit"]').click();
    await page.waitForFunction(
      () =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'dimension' && n.id === 'firecraft:test_dimension'
        ),
      null,
      { timeout: 5000, polling: 60 }
    );
    const mini = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'dimension' && n.id === 'firecraft:test_dimension');
    const miniPreview = (await snapshot()).dimensionPreview[mini.uuid];
    const createOk =
      mini.nameFa === 'بعد تست' &&
      mini.nameEn === 'Test Dimension' &&
      mini.hasSkylight === true &&
      mini.hasCeiling === false &&
      mini.hasFixedTime === false &&
      mini.coordinateScale === 1 &&
      mini.minY === 0 &&
      mini.height === 256 &&
      mini.logicalHeight === 256 &&
      mini.ambientLight === 0.2 &&
      mini.skyColor === '#78a7ff' &&
      mini.fogColor === '#c0d8ff' &&
      mini.ambientColor === '#0a0a0a' &&
      mini.generator === 'flat' &&
      mini.topBlock === 'minecraft:grass_block' &&
      mini.portalBlock === '' &&
      miniPreview.typeId === 'firecraft:test_dimension_type' &&
      miniPreview.warningsFa.some((w) => w.includes('پورتال'));
    const beforeDel = await rev();
    await page.locator('[data-testid="dimension-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:test_dimension');
    const createFlowOk = dupUiOk && createOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across dimension fields and create.
    const rejects = [];
    const expectReject = async (command, field, mustContain) => {
      const res = await cmd(command);
      const ok =
        !res.ok &&
        res.error?.field === field &&
        (!mustContain || res.error.messageFa.includes(mustContain)) &&
        /[\u0600-\u06FF]/.test(res.error?.messageFa ?? '');
      rejects.push({ cmd: command.cmd, field, ok, gotField: res.error?.field ?? null, msg: res.error?.messageFa ?? null });
      return ok;
    };
    const set = (update) => ({ cmd: 'SetDimensionField', uuid: DIM, update });
    let rejectsOk = true;
    rejectsOk = (await expectReject(set({ field: 'skyColor', value: 'blue' }), 'skyColor', '#6a8cff')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'fogColor', value: '#xyz' }), 'fogColor', '#b0c8ff')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'ambientColor', value: '#12' }), 'ambientColor', '#101018')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'ambientLight', value: 2 }), 'ambientLight', 'بین ۰ تا ۱')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'coordinateScale', value: 0 }), 'coordinateScale', 'بین ۰.۱ تا ۱۶')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'minY', value: -100 }), 'minY', 'بین ۱-۶۴ تا ۰')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'height', value: 250 }), 'height', 'مضربی از ۱۶')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'logicalHeight', value: 500 }), 'logicalHeight', 'بیشتر نباشه')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'topBlock', value: 'firecraft:nope' }), 'topBlock', 'ساخته نشده')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'topBlock', value: 'not valid' }), 'topBlock', 'شناسهٔ درستی')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'portalBlock', value: 'firecraft:nope' }), 'portalBlock', 'پیدا نشد')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateDimension', id: 'firecraft:ember_realm', nameFa: 'تکراری', nameEn: 'Dup' }, 'id', 'قبلاً')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateDimension', id: 'other:bad', nameFa: 'بد', nameEn: 'Bad' }, 'id', 'firecraft')) && rejectsOk;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      previewDomOk,
      titleOk,
      titleUndoOk,
      titleEnOk,
      skyOk,
      skyUndoOk,
      fogOk,
      fogUndoOk,
      ambientColorOk,
      ambientColorUndoOk,
      ceilingOk,
      ceilingUndoOk,
      fixedOk,
      fixedUndoOk,
      skylightOk,
      skylightUndoOk,
      ambientLightOk,
      ambientLightUndoOk,
      scaleOk,
      scaleUndoOk,
      minYOk,
      minYUndoOk,
      heightOk,
      heightUndoOk,
      noiseOk,
      noiseUndoOk,
      topBlockOk,
      topBlockUndoOk,
      noPortalOk,
      portalUndoOk,
      uiSkyOk,
      uiHeightOk,
      uiLogicalOk,
      uiTopOk,
      createFlowOk,
      rejectsOk,
      rejects
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'previewDomOk',
      'titleOk', 'titleUndoOk', 'titleEnOk', 'skyOk', 'skyUndoOk', 'fogOk', 'fogUndoOk',
      'ambientColorOk', 'ambientColorUndoOk', 'ceilingOk', 'ceilingUndoOk', 'fixedOk', 'fixedUndoOk',
      'skylightOk', 'skylightUndoOk', 'ambientLightOk', 'ambientLightUndoOk', 'scaleOk', 'scaleUndoOk',
      'minYOk', 'minYUndoOk', 'heightOk', 'heightUndoOk', 'noiseOk', 'noiseUndoOk',
      'topBlockOk', 'topBlockUndoOk', 'noPortalOk', 'portalUndoOk', 'uiSkyOk', 'uiHeightOk',
      'uiLogicalOk', 'uiTopOk', 'createFlowOk', 'rejectsOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/dimension-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
