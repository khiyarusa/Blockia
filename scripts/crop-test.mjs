#!/usr/bin/env node
// Stage 33 gate: crop fixture, stage textures/blockstates/loot export, growth
// field edits, light/farmland/bonemeal rules, colors, per-stage drops, Persian
// rejects, create/delete/undo and 3D crop preview telemetry.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4441;
const exportDir = '/tmp/blockia-crop-export';
const CROP = 'c4444444-4444-4444-8444-444444444444';

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--crop-demo'],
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
    const c0 = snap0.project.nodes[CROP];
    const pv0 = snap0.cropPreview[CROP];
    const fixtureOk =
      c0.kind === 'crop' &&
      c0.id === 'firecraft:ember_crop' &&
      c0.stages === 4 &&
      c0.growthSpeed === 6 &&
      c0.lightNeed === 9 &&
      c0.farmlandRequired === true &&
      c0.farmlandBlock === 'minecraft:farmland' &&
      c0.bonemeal === true &&
      c0.bonemealStages === 2 &&
      c0.seedItem === 'firecraft:ember_seeds' &&
      c0.leafColor === '#4c9a53' &&
      c0.fruitColor === '#ff8a3c' &&
      c0.drops.length === 3 &&
      c0.drops[0].stage === 0 &&
      c0.drops[0].item === 'firecraft:ember_seeds' &&
      c0.drops[1].stage === 3 &&
      c0.drops[1].item === 'firecraft:ember_shard' &&
      c0.drops[1].min === 1 &&
      c0.drops[1].max === 2 &&
      c0.drops[2].stage === 3 &&
      c0.drops[2].item === 'firecraft:ember_seeds' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      pv0.stages === 4 &&
      pv0.stageStrip.length === 4 &&
      pv0.stageStrip[0].age === 0 &&
      pv0.stageStrip[3].age === 3 &&
      pv0.stageStrip[3].mature === true &&
      pv0.stageStrip[0].mature === false &&
      pv0.stageStrip.every((s) => s.pixels.length === 16 * 16 * 4) &&
      pv0.stageStrip[0].texturePath.includes('ember_crop_stage0.png') &&
      pv0.stageStrip[3].modelPath.includes('ember_crop_stage3.json') &&
      pv0.seedPixels.length === 16 * 16 * 4 &&
      pv0.growthLabelFa.includes('6') &&
      pv0.lightLabelFa.includes('9') &&
      pv0.farmlandLabelFa.includes('minecraft:farmland') &&
      pv0.bonemealLabelFa.includes('2') &&
      pv0.seedLabelFa.includes('firecraft:ember_seeds') &&
      pv0.dropLabelsFa.length === 3 &&
      pv0.blockstateJson.includes('"age=3"') &&
      pv0.lootJson.includes('minecraft:match_block');

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const read = (p) => readFileSync(resolve(exportDir, p));
      const text = (p) => read(p).toString('utf8');
      const block = text('src/main/java/com/blockia/firecraft/block/EmberCropBlock.java');
      const crops = text('src/main/java/com/blockia/firecraft/registry/ModCrops.java');
      const items = text('src/main/java/com/blockia/firecraft/registry/ModItems.java');
      const mainJava = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
      const bs = JSON.parse(text('src/main/resources/assets/firecraft/blockstates/ember_crop.json'));
      const loot = JSON.parse(text('src/main/resources/data/firecraft/loot_table/blocks/ember_crop.json'));
      const seedModel = JSON.parse(text('src/main/resources/assets/firecraft/models/item/ember_seeds.json'));
      const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
      const apis = text('BLOCKIA-APIS.md');
      const blockOk =
        block.includes('public class EmberCropBlock extends CropBlock') &&
        block.includes('IntegerProperty.create("age", 0, 3)') &&
        block.includes('GROWTH_SPEED = 6') &&
        block.includes('LIGHT_NEED = 9') &&
        block.includes('FARMLAND_REQUIRED = true') &&
        block.includes('BONEMEAL_ENABLED = true') &&
        block.includes('BONEMEAL_STAGES = 2') &&
        block.includes('return ModItems.EMBER_SEEDS;') &&
        block.includes('performBonemeal(ServerLevel level') &&
        block.includes('level.getRawBrightness(pos, 0) < LIGHT_NEED');
      const registryOk =
        crops.includes('Blockia crops:') &&
        crops.includes('Registry.register(BuiltInRegistries.BLOCK, FirecraftMod.id("ember_crop"), new EmberCropBlock(') &&
        items.includes('public static final Item EMBER_SEEDS = register("ember_seeds", new BlockItem(ModCrops.EMBER_CROP') &&
        mainJava.includes('ModCrops.register();');
      const bsOk =
        Object.keys(bs.variants ?? {}).length === 4 &&
        bs.variants['age=0'].model === 'firecraft:block/ember_crop_stage0' &&
        bs.variants['age=3'].model === 'firecraft:block/ember_crop_stage3';
      const stagesOk = [0, 1, 2, 3].every((age) => {
        const model = JSON.parse(text(`src/main/resources/assets/firecraft/models/block/ember_crop_stage${age}.json`));
        const png = pngSize(read(`src/main/resources/assets/firecraft/textures/block/ember_crop_stage${age}.png`));
        return (
          model.parent === 'minecraft:block/crop' &&
          model.textures.crop === `firecraft:block/ember_crop_stage${age}` &&
          png?.width === 16 &&
          png?.height === 16
        );
      });
      const seedOk =
        seedModel.parent === 'minecraft:item/generated' &&
        seedModel.textures.layer0 === 'firecraft:item/ember_seeds' &&
        pngSize(read('src/main/resources/assets/firecraft/textures/item/ember_seeds.png'))?.width === 16;
      const lootOk =
        (loot.pools ?? []).length === 3 &&
        loot.pools[1].condition?.type === 'minecraft:match_block' &&
        loot.pools[1].condition?.state?.age === '3' &&
        loot.pools[1].entries[0].name === 'firecraft:ember_shard' &&
        loot.pools[0].condition?.state?.age === '0';
      const langOk =
        fa['block.firecraft.ember_crop'] === 'گیاه اخگر' &&
        fa['item.firecraft.ember_seeds'] === 'دانهٔ گیاه اخگر' &&
        en['block.firecraft.ember_crop'] === 'Ember Crop' &&
        apis.includes('CropBlock') &&
        apis.includes('BonemealableBlock');
      const existsOk =
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/models/item/ember_seeds.json')) &&
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/textures/item/ember_seeds.png'));
      exportFilesOk = blockOk && registryOk && bsOk && stagesOk && seedOk && lootOk && langOk && existsOk;
      metrics.exportDetail = { blockOk, registryOk, bsOk, stagesOk, seedOk, lootOk, langOk, existsOk };
    }

    // Page 1: 3D crop scene telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_crop');
      window.__blockiaApp.openScreen('crops');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getCropVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(500);
    const cv = await previewPage.evaluate(() => window.__blockiaPreview.getCropVisual());
    const preview3dOk =
      cv.active === true &&
      cv.stages === 4 &&
      cv.growthSpeed === 6 &&
      cv.lightNeed === 9 &&
      cv.bonemeal === true &&
      cv.drops === 3 &&
      cv.age >= 0 &&
      cv.age <= cv.maxAge &&
      cv.maxAge === 3;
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
      window.__blockiaApp.selectByRegistryId('firecraft:ember_crop');
      window.__blockiaApp.openScreen('crops');
    });
    await page.locator('[data-testid="crop-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const node = async (uuid = CROP) => (await snapshot()).project.nodes[uuid];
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
    const clickChange = async (testId) => {
      const before = await rev();
      await page.locator(`[data-testid="${testId}"]`).click();
      await waitRev(before);
    };

    const sectionText = await page.locator('[data-testid="crop-section"]').innerText();
    const syncText = await page.locator('[data-testid="crop-sync-note"]').innerText();
    const growthNote = await page.locator('[data-testid="crop-growth-note"]').innerText();
    const exportText = await page.locator('[data-testid="crop-export-section"]').innerText();
    const dropPreview = await page.locator('[data-testid="crop-drop-preview"]').innerText();
    const stageChips = await page.locator('[data-testid="crop-stage-chip"]').evaluateAll((els) =>
      els.map((e) => ({ age: e.getAttribute('data-age'), mature: e.getAttribute('data-mature') }))
    );
    const humanCopy =
      sectionText.includes('مرحله‌های رشد و بافت‌ها') &&
      sectionText.includes('رشد، نور و خاک') &&
      sectionText.includes('کود استخوانی و دانه') &&
      sectionText.includes('رنگ برگ و میوه') &&
      sectionText.includes('جایزهٔ هر مرحله') &&
      sectionText.includes('رشد سمت سرور، نمایش سمت بازیکن') &&
      syncText.includes('سرور') &&
      syncText.includes('بازیکن') &&
      syncText.includes('blockstate') &&
      syncText.includes('لوت') &&
      growthNote.includes('farmland') &&
      growthNote.includes('تیک تصادفی') &&
      dropPreview.includes('firecraft:ember_shard') &&
      dropPreview.includes('firecraft:ember_seeds') &&
      exportText.includes('block/EmberCropBlock.java') &&
      exportText.includes('registry/ModCrops.java') &&
      exportText.includes('ember_crop_stage0') &&
      exportText.includes('ember_seeds.png') &&
      !sectionText.includes('undefined');
    const previewDomOk =
      stageChips.length === 4 &&
      stageChips[0].age === '0' &&
      stageChips[0].mature === 'false' &&
      stageChips[3].age === '3' &&
      stageChips[3].mature === 'true' &&
      (await page.locator('[data-testid="crop-preview-section"] canvas').count()) === 5;

    // Growth fields + undo.
    await fillChange('crop-growth', 8);
    await page.waitForFunction(() => document.querySelector('[data-testid="crop-preview-section"]')?.textContent?.includes('سرعت رشد 8'), null, { timeout: 4000 });
    const growthOk = (await node()).growthSpeed === 8;
    await undoOne();
    const growthUndoOk = (await node()).growthSpeed === 6;
    await fillChange('crop-light', 12);
    await page.waitForFunction(() => document.querySelector('[data-testid="crop-preview-section"]')?.textContent?.includes('حداقل نور 12'), null, { timeout: 4000 });
    const lightOk = (await node()).lightNeed === 12;
    await undoOne();
    const lightUndoOk = (await node()).lightNeed === 9;
    await fillChange('crop-stages', 6);
    const stagesOk = (await node()).stages === 6 && (await page.locator('[data-testid="crop-stage-chip"]').count()) === 6;
    await undoOne();
    const stagesUndoOk = (await node()).stages === 4 && (await page.locator('[data-testid="crop-stage-chip"]').count()) === 4;

    // Farmland + bonemeal + undo.
    await clickChange('crop-farmland-required');
    const noFarm = await node();
    const noFarmOk =
      noFarm.farmlandRequired === false &&
      (await page.locator('[data-testid="crop-preview-section"]').innerText()).includes('نیاز نداره') &&
      (await page.locator('[data-testid="crop-farmland-block"]').count()) === 0;
    await undoOne();
    const farmUndoOk = (await node()).farmlandRequired === true && (await page.locator('[data-testid="crop-farmland-block"]').count()) === 1;
    await fillChange('crop-farmland-block', 'minecraft:soul_soil');
    const farmBlockOk = (await node()).farmlandBlock === 'minecraft:soul_soil' && (await page.locator('[data-testid="crop-preview-section"]').innerText()).includes('minecraft:soul_soil');
    await undoOne();
    await clickChange('crop-bonemeal');
    const noBone = await node();
    const noBoneOk =
      noBone.bonemeal === false &&
      noBone.bonemealStages === 2 &&
      (await page.locator('[data-testid="crop-preview-section"]').innerText()).includes('اثر نداره');
    await undoOne();
    const boneUndoOk = (await node()).bonemeal === true;
    await fillChange('crop-bonemeal-stages', 3);
    await page.waitForFunction(() => document.querySelector('[data-testid="crop-preview-section"]')?.textContent?.includes('3 مرحله'), null, { timeout: 4000 });
    const boneStagesOk = (await node()).bonemealStages === 3;
    await undoOne();

    // Colors + stage preview pixels + undo.
    const leafBefore = (await snapshot()).cropPreview[CROP].stageStrip[0].pixels.join(',');
    await fillChange('crop-leaf-color', '#22aa66');
    const leafAfter = (await snapshot()).cropPreview[CROP].stageStrip[0].pixels.join(',');
    const leafOk = (await node()).leafColor === '#22aa66' && leafAfter !== leafBefore;
    await undoOne();
    const leafUndoOk = (await node()).leafColor === '#4c9a53';
    const fruitBefore = (await snapshot()).cropPreview[CROP].stageStrip[3].pixels.join(',');
    await fillChange('crop-fruit-color', '#ffcc00');
    const fruitAfter = (await snapshot()).cropPreview[CROP].stageStrip[3].pixels.join(',');
    const fruitOk = (await node()).fruitColor === '#ffcc00' && fruitAfter !== fruitBefore;
    await undoOne();
    const fruitUndoOk = (await node()).fruitColor === '#ff8a3c';

    // Title + seed edits + undo.
    await fillChange('crop-name-fa', 'گیاه آزمون');
    const titleOk = (await node()).nameFa === 'گیاه آزمون';
    await undoOne();
    const titleUndoOk = (await node()).nameFa === 'گیاه اخگر';
    await fillChange('crop-seed-item', 'firecraft:ember_seeds_2');
    const seedOk2 = (await node()).seedItem === 'firecraft:ember_seeds_2' && (await page.locator('[data-testid="crop-preview-section"]').innerText()).includes('firecraft:ember_seeds_2');
    await undoOne();
    const seedUndoOk = (await node()).seedItem === 'firecraft:ember_seeds';

    // Drops: edit fields, add suggestion, remove, no-mature warning + undo.
    await fillChange('crop-drop-1-min', 2);
    const dropMinOk = (await node()).drops[1].min === 2;
    await undoOne();
    await fillChange('crop-drop-1-max', 4);
    const dropMaxOk = (await node()).drops[1].max === 4;
    await undoOne();
    await fillChange('crop-drop-1-chance', 0.5);
    const dropChanceOk = (await node()).drops[1].chance === 0.5;
    await undoOne();
    await fillChange('crop-drop-0-item', 'minecraft:wheat_seeds');
    const dropItemOk = (await node()).drops[0].item === 'minecraft:wheat_seeds';
    await undoOne();
    const beforeAdd = await rev();
    await page.locator('[data-testid="crop-drop-add"]').click();
    await waitRev(beforeAdd);
    const added = await node();
    const addOk = added.drops.length === 4 && added.drops[3].stage === 3 && added.drops[3].item === 'minecraft:wheat';
    await undoOne();
    const beforeRemove = await rev();
    await page.locator('[data-testid="crop-drop-remove-2"]').click();
    await waitRev(beforeRemove);
    const removeOk = (await node()).drops.length === 2;
    await undoOne();
    const removeUndoOk = (await node()).drops.length === 3;
    // Remove all drops -> Persian no-mature warning.
    for (let i = 0; i < 3; i += 1) {
      const before = await rev();
      await page.locator('[data-testid="crop-drop-remove-0"]').click();
      await waitRev(before);
    }
    const emptySnap = await snapshot();
    const emptyWarningOk =
      (await node()).drops.length === 0 &&
      emptySnap.validation.warnings.some((w) => w.code === 'crop.no_mature_drop' && w.nodeUuid === CROP) &&
      (await page.locator('[data-testid="crop-drop-issue"]').innerText()).includes('مرحلهٔ آخر');
    await undoOne();
    await undoOne();
    await undoOne();
    const dropsBackOk = (await node()).drops.length === 3 && (await snapshot()).validation.warnings.length === 0;

    // UI rejected edits show Persian field error without changing the node.
    await page.locator('[data-testid="crop-drop-2-stage"]').fill('9');
    await page.locator('[data-testid="crop-drop-2-stage"]').dispatchEvent('change');
    await page.locator('[data-testid="crop-drop-issue"]').waitFor({ timeout: 4000 });
    await page.waitForTimeout(120);
    const badStage = await node();
    const badStageIssue = await page.locator('[data-testid="crop-drop-issue"]').innerText();
    const badStageOk = badStage.drops[2].stage === 3 && badStageIssue.includes('بیشتره');
    await fillChange('crop-leaf-color', '#3f8f4a');
    await undoOne();
    const clearedOk = (await node()).leafColor === '#4c9a53';
    await page.locator('[data-testid="crop-seed-item"]').fill('firecraft:ember_shard');
    await page.locator('[data-testid="crop-seed-item"]').dispatchEvent('change');
    await page.locator('[data-testid="crop-seed-issue"]').waitFor({ timeout: 4000 });
    await page.waitForTimeout(120);
    const badSeed = await node();
    const badSeedIssue = await page.locator('[data-testid="crop-seed-issue"]').innerText();
    const badSeedOk = badSeed.seedItem === 'firecraft:ember_seeds' && badSeedIssue.includes('از قبل وجود داره');
    await fillChange('crop-leaf-color', '#3f8f4a');
    await undoOne();
    const badStagesRes = await (async () => {
      const before = await rev();
      await page.locator('[data-testid="crop-stages"]').fill('1');
      await page.locator('[data-testid="crop-stages"]').dispatchEvent('change');
      await page.locator('[data-testid="crop-stages-issue"]').waitFor({ timeout: 3000 });
      const text = await page.locator('[data-testid="crop-stages-issue"]').innerText();
      await page.locator('[data-testid="crop-stages"]').fill('4');
      await page.locator('[data-testid="crop-stages"]').dispatchEvent('change');
      await page.waitForTimeout(200);
      void before;
      return text;
    })();
    const uiStageRejectOk = badStagesRes.includes('بین ۲ تا ۸') && (await node()).stages === 4;

    // Create flow via UI: duplicate error, valid crop, delete + undo, undo create.
    await page.locator('[data-testid="crop-new"]').click();
    await page.locator('[data-testid="crop-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-crop-fa"]').fill('گیاه تست');
    await page.locator('[data-testid="new-crop-en"]').fill('Test Crop');
    await page.locator('[data-testid="new-crop-id"]').fill('firecraft:ember_crop');
    await page.locator('[data-testid="create-crop-submit"]').click();
    await page.locator('[data-testid="crop-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="crop-create-error"]').innerText();
    const dupUiOk = dupText.includes('قبلاً') && Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'crop').length === 1;
    await page.locator('[data-testid="new-crop-id"]').fill('firecraft:test_crop');
    await page.locator('[data-testid="new-crop-stages"]').fill('6');
    await page.locator('[data-testid="create-crop-submit"]').click();
    await page.waitForFunction(
      () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => n.kind === 'crop' && n.id === 'firecraft:test_crop'),
      null,
      { timeout: 5000, polling: 60 }
    );
    const mini = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'crop' && n.id === 'firecraft:test_crop');
    const createOk =
      mini.id === 'firecraft:test_crop' &&
      mini.stages === 6 &&
      mini.seedItem === 'firecraft:test_crop_seeds' &&
      mini.farmlandBlock === 'minecraft:farmland' &&
      mini.drops.length === 2 &&
      (await page.locator('[data-testid="crop-stage-chip"]').count()) === 6;
    const beforeDel = await rev();
    await page.locator('[data-testid="crop-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:test_crop');
    const createFlowOk = dupUiOk && createOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across all crop fields.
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
    const set = (update) => ({ cmd: 'SetCropField', uuid: CROP, update });
    const p = (stage, item, min, max, chance) => ({ stage, item, min, max, chance });
    let rejectsOk = true;
    rejectsOk = (await expectReject(set({ field: 'stages', value: 1 }), 'stages', 'بین ۲ تا ۸')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'stages', value: 9 }), 'stages')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'growthSpeed', value: 0 }), 'growthSpeed', 'بین ۱ تا ۱۰')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'growthSpeed', value: 11 }), 'growthSpeed')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'lightNeed', value: 16 }), 'lightNeed', 'بین ۰ تا ۱۵')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'farmlandBlock', value: 'bad' }), 'farmlandBlock', 'minecraft:farmland')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'bonemealStages', value: 5 }), 'bonemealStages', 'بین ۱ تا ۴')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'seedItem', value: 'other:seeds' }), 'seedItem', 'firecraft')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'seedItem', value: 'firecraft:ember_shard' }), 'seedItem', 'از قبل وجود داره')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'leafColor', value: 'green' }), 'leafColor', '#3f8f4a')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'fruitColor', value: 'orange' }), 'fruitColor', '#ff8a3c')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'drops', value: [p(5, 'minecraft:wheat', 1, 1, 1)] }), 'drops[0].stage', 'بیشتره')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'drops', value: [p(3, 'bad item', 1, 1, 1)] }), 'drops[0].item', 'minecraft:wheat')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'drops', value: [p(3, 'minecraft:wheat', 0, 1, 1)] }), 'drops[0].min', '۱ تا ۶۴')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'drops', value: [p(3, 'minecraft:wheat', 5, 2, 1)] }), 'drops[0].min')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'drops', value: [p(3, 'minecraft:wheat', 1, 1, 0.01)] }), 'drops[0].chance', '۰٫۰۵ تا ۱')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateCrop', id: 'firecraft:ember_crop', nameFa: 'تکراری', nameEn: 'Dup', stages: 4 }, 'id', 'قبلاً')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateCrop', id: 'firecraft:bad_crop', nameFa: 'بد', nameEn: 'Bad', stages: 9 }, 'stages', 'بین ۲ تا ۸')) && rejectsOk;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      previewDomOk,
      growthOk,
      growthUndoOk,
      lightOk,
      lightUndoOk,
      stagesOk,
      stagesUndoOk,
      noFarmOk,
      farmUndoOk,
      farmBlockOk,
      noBoneOk,
      boneUndoOk,
      boneStagesOk,
      leafOk,
      leafUndoOk,
      fruitOk,
      fruitUndoOk,
      titleOk,
      titleUndoOk,
      seedOk2,
      seedUndoOk,
      dropMinOk,
      dropMaxOk,
      dropChanceOk,
      dropItemOk,
      addOk,
      removeOk,
      removeUndoOk,
      emptyWarningOk,
      dropsBackOk,
      badStageOk,
      clearedOk,
      badSeedOk,
      uiStageRejectOk,
      createFlowOk,
      rejectsOk,
      rejects
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'previewDomOk',
      'growthOk', 'growthUndoOk', 'lightOk', 'lightUndoOk', 'stagesOk', 'stagesUndoOk',
      'noFarmOk', 'farmUndoOk', 'farmBlockOk', 'noBoneOk', 'boneUndoOk', 'boneStagesOk',
      'leafOk', 'leafUndoOk', 'fruitOk', 'fruitUndoOk', 'titleOk', 'titleUndoOk',
      'seedOk2', 'seedUndoOk', 'dropMinOk', 'dropMaxOk', 'dropChanceOk', 'dropItemOk',
      'addOk', 'removeOk', 'removeUndoOk', 'emptyWarningOk', 'dropsBackOk', 'badStageOk',
      'clearedOk', 'badSeedOk', 'uiStageRejectOk', 'createFlowOk', 'rejectsOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/crop-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
