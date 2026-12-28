#!/usr/bin/env node
// Stage 34 gate: fluid fixture, animated still/flow strip + mcmeta export,
// bucket item, LiquidBlock wiring, client renderer registration, viscosity
// mapping, edits/undo, honest limits copy, Persian rejects and create flow.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4442;
const exportDir = '/tmp/blockia-fluid-export';
const FLUID = 'c5555555-5555-4555-8555-555555555555';

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--fluid-demo'],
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
    const f0 = snap0.project.nodes[FLUID];
    const pv0 = snap0.fluidPreview[FLUID];
    const fixtureOk =
      f0.kind === 'fluid' &&
      f0.id === 'firecraft:ember_fluid' &&
      f0.nameFa === 'آب اخگر' &&
      f0.nameEn === 'Ember Fluid' &&
      f0.color === '#3aa6e0' &&
      f0.viscosity === 4 &&
      f0.frames === 8 &&
      f0.frameTicks === 2 &&
      f0.bucketItem === 'firecraft:ember_bucket' &&
      f0.blockForm === true &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      pv0.frames === 8 &&
      pv0.frameTicks === 2 &&
      pv0.stillFrames.length === 8 &&
      pv0.flowFrames.length === 8 &&
      pv0.stillFrames.every((f) => f.length === 16 * 16 * 4) &&
      pv0.flowFrames.every((f) => f.length === 32 * 32 * 4) &&
      pv0.stillFrames[0].join(',') !== pv0.stillFrames[1].join(',') &&
      pv0.flowFrames[0].join(',') !== pv0.flowFrames[1].join(',') &&
      pv0.bucketPixels.length === 16 * 16 * 4 &&
      pv0.color === '#3aa6e0' &&
      pv0.viscosityLabelFa.includes('ویسکوزیته 4 از ۱۰') &&
      pv0.viscosityLabelFa.includes('تأخیر پخش 8') &&
      pv0.flowLabelFa.includes('افت پخش 1') &&
      pv0.flowLabelFa.includes('فاصلهٔ جست‌وجوی شیب 3 بلوک') &&
      pv0.flowLabelFa.includes('کشش موجودات 0.80') &&
      pv0.bucketLabelFa.includes('firecraft:ember_bucket') &&
      pv0.blockLabelFa.includes('بلوک مایع') &&
      pv0.animationLabelFa.includes('8 فریم') &&
      pv0.animationLabelFa.includes('2 تیک') &&
      pv0.limitsFa.length === 4 &&
      pv0.limitsFa.some((l) => l.includes('FlowingFluid')) &&
      pv0.limitsFa.some((l) => l.includes('minecraft:water')) &&
      pv0.mcmetaJson.includes('"frametime": 2') &&
      pv0.stillTexturePath.includes('ember_fluid_still.png') &&
      pv0.flowTexturePath.includes('ember_fluid_flow.png') &&
      pv0.summary.includes('firecraft:ember_fluid|color:#3aa6e0|viscosity:4|frames:8|ticks:2|bucket:firecraft:ember_bucket|block:true|delay:8|dropoff:1|slope:3');

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const read = (p) => readFileSync(resolve(exportDir, p));
      const text = (p) => read(p).toString('utf8');
      const fluidJava = text('src/main/java/com/blockia/firecraft/block/EmberFluid.java');
      const blockJava = text('src/main/java/com/blockia/firecraft/block/EmberFluidBlock.java');
      const modFluids = text('src/main/java/com/blockia/firecraft/registry/ModFluids.java');
      const modBlocks = text('src/main/java/com/blockia/firecraft/registry/ModFluidBlocks.java');
      const modItems = text('src/main/java/com/blockia/firecraft/registry/ModItems.java');
      const mainJava = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
      const client = text('src/client/java/com/blockia/firecraft/client/FirecraftClient.java');
      const bs = JSON.parse(text('src/main/resources/assets/firecraft/blockstates/ember_fluid.json'));
      const blockModel = JSON.parse(text('src/main/resources/assets/firecraft/models/block/ember_fluid.json'));
      const stillMeta = JSON.parse(text('src/main/resources/assets/firecraft/textures/block/ember_fluid_still.png.mcmeta'));
      const flowMeta = JSON.parse(text('src/main/resources/assets/firecraft/textures/block/ember_fluid_flow.png.mcmeta'));
      const bucketModel = JSON.parse(text('src/main/resources/assets/firecraft/models/item/ember_bucket.json'));
      const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
      const apis = text('BLOCKIA-APIS.md');
      const stillSize = pngSize(read('src/main/resources/assets/firecraft/textures/block/ember_fluid_still.png'));
      const flowSize = pngSize(read('src/main/resources/assets/firecraft/textures/block/ember_fluid_flow.png'));
      const bucketSize = pngSize(read('src/main/resources/assets/firecraft/textures/item/ember_bucket.png'));
      const fluidOk =
        fluidJava.includes('public class EmberFluid extends FlowingFluid') &&
        fluidJava.includes('FLOW_DELAY = 8;') &&
        fluidJava.includes('DROP_OFF = 1;') &&
        fluidJava.includes('SLOPE_FIND_DISTANCE = 3;') &&
        fluidJava.includes('canConvertToSource') &&
        fluidJava.includes('FluidTags.WATER') &&
        fluidJava.includes('ModFluidBlocks.EMBER_FLUID_BLOCK.defaultBlockState().setValue(LiquidBlock.LEVEL, getLegacyLevel(state))');
      const blockOk =
        blockJava.includes('public class EmberFluidBlock extends LiquidBlock') &&
        modBlocks.includes('public static final EmberFluidBlock EMBER_FLUID_BLOCK') &&
        modBlocks.includes('BlockSoundSets.STONE');
      const registryOk =
        modFluids.includes('public static final EmberFluid EMBER_FLUID') &&
        modFluids.includes('Blockia fluids:') &&
        modFluids.includes('.drag(0.80F)') &&
        modFluids.includes('ResourceKey.create(Registries.ITEM, FirecraftMod.id("ember_bucket"))') &&
        modItems.includes('public static final Item EMBER_BUCKET = register("ember_bucket", new BucketItem(ModFluids.EMBER_FLUID, new Item.Properties().stacksTo(1).dispensed(DispenseBehaviorIds.FILLED_BUCKET)') &&
        mainJava.includes('ModFluids.register();') &&
        mainJava.includes('ModFluidBlocks.register();');
      const clientOk =
        client.includes('FluidRenderingRegistry.register(ModFluids.EMBER_FLUID, new FluidModel.Unbaked(') &&
        client.includes('new Material(FirecraftMod.id("block/ember_fluid_still")).withForceTranslucent(true)') &&
        client.includes('new Material(FirecraftMod.id("block/ember_fluid_flow")).withForceTranslucent(true)');
      const assetsOk =
        stillSize?.width === 16 && stillSize?.height === 128 &&
        flowSize?.width === 32 && flowSize?.height === 256 &&
        bucketSize?.width === 16 && bucketSize?.height === 16 &&
        stillMeta.animation?.frametime === 2 &&
        flowMeta.animation?.frametime === 2 &&
        Object.keys(bs.variants ?? {}).length === 16 &&
        bs.variants['level=0'].model === 'firecraft:block/ember_fluid' &&
        blockModel.textures?.all === 'firecraft:block/ember_fluid_still' &&
        bucketModel.textures?.layer0 === 'firecraft:item/ember_bucket' &&
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/textures/block/ember_fluid_still.png.mcmeta')) &&
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/textures/block/ember_fluid_flow.png.mcmeta'));
      const langOk =
        fa['block.firecraft.ember_fluid'] === 'آب اخگر' &&
        fa['fluid_type.firecraft.ember_fluid'] === 'آب اخگر' &&
        fa['item.firecraft.ember_bucket'] === 'سطل آب اخگر' &&
        en['item.firecraft.ember_bucket'] === 'Ember Fluid Bucket' &&
        apis.includes('FlowingFluid') &&
        apis.includes('FluidRenderingRegistry') &&
        apis.includes('FluidModel');
      exportFilesOk = fluidOk && blockOk && registryOk && clientOk && assetsOk && langOk;
      metrics.exportDetail = { fluidOk, blockOk, registryOk, clientOk, assetsOk, langOk };
    }

    // Page 1: 3D fluid scene telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_fluid');
      window.__blockiaApp.openScreen('fluids');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getFluidVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const fv = await previewPage.evaluate(() => window.__blockiaPreview.getFluidVisual());
    const preview3dOk =
      fv.active === true &&
      fv.color === '#3aa6e0' &&
      fv.viscosity === 4 &&
      fv.frames === 8 &&
      fv.frameTicks === 2 &&
      fv.blockForm === true &&
      fv.bucket === 'firecraft:ember_bucket' &&
      fv.waves === 5 &&
      fv.wavePhase > 0;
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
      window.__blockiaApp.selectByRegistryId('firecraft:ember_fluid');
      window.__blockiaApp.openScreen('fluids');
    });
    await page.locator('[data-testid="fluid-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const node = async (uuid = FLUID) => (await snapshot()).project.nodes[uuid];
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

    const sectionText = await page.locator('[data-testid="fluid-section"]').innerText();
    const limitsText = await page.locator('[data-testid="fluid-limits"]').innerText();
    const syncText = await page.locator('[data-testid="fluid-sync-note"]').innerText();
    const frameNote = await page.locator('[data-testid="fluid-frame-note"]').innerText();
    const framePaths = await page.locator('[data-testid="fluid-frame-paths"]').innerText();
    const exportText = await page.locator('[data-testid="fluid-export-section"]').innerText();
    const humanCopy =
      sectionText.includes('بافت متحرک ثابت و جاری') &&
      sectionText.includes('رنگ و ویسکوزیته') &&
      sectionText.includes('انیمیشن بافت') &&
      sectionText.includes('سطل و حالت بلوک') &&
      sectionText.includes('این مرحله چی می‌سازه و چی نمی‌سازه') &&
      sectionText.includes('فایل‌های خروجی این مایع') &&
      limitsText.includes('FlowingFluid') &&
      limitsText.includes('minecraft:water') &&
      limitsText.includes('ویسکوزیته') &&
      limitsText.includes('فیزیک و فشار سیال دلخواه') &&
      syncText.includes('سرور') &&
      syncText.includes('بازیکن') &&
      syncText.includes('FluidRenderingRegistry') &&
      syncText.includes('translucent') &&
      syncText.includes('mcmeta') &&
      frameNote.includes('فریم') &&
      frameNote.includes('mcmeta') &&
      framePaths.includes('ember_fluid_still.png') &&
      framePaths.includes('ember_fluid_flow.png') &&
      exportText.includes('block/EmberFluid.java') &&
      exportText.includes('block/EmberFluidBlock.java') &&
      exportText.includes('registry/ModFluidBlocks.java') &&
      exportText.includes('registry/ModFluids.java') &&
      exportText.includes('textures/block/ember_fluid_still.png') &&
      exportText.includes('textures/item/ember_bucket.png') &&
      exportText.includes('client/FirecraftClient.java') &&
      !sectionText.includes('undefined');
    const animAttr = (attr) =>
      page.locator('[data-testid="fluid-animation"]').evaluate((el, a) => el.getAttribute(a), attr);
    const frame0 = Number(await animAttr('data-frame'));
    await page.waitForFunction(
      (f0) => Number(document.querySelector('[data-testid="fluid-animation"]')?.getAttribute('data-frame')) !== f0,
      frame0,
      { timeout: 2500, polling: 50 }
    );
    const frame1 = Number(await animAttr('data-frame'));
    const previewDomOk =
      (await animAttr('data-frames')) === '8' &&
      frame0 >= 0 && frame0 <= 7 &&
      frame1 >= 0 && frame1 <= 7 &&
      frame1 !== frame0 &&
      (await page.locator('[data-testid="fluid-preview-section"] canvas').count()) === 3;

    // Viscosity edits + presets + undo.
    await fillChange('fluid-viscosity', 8);
    await page.waitForFunction(
      () => document.querySelector('[data-testid="fluid-preview-section"]')?.textContent?.includes('تأخیر پخش 16'),
      null,
      { timeout: 4000 }
    );
    const visc8 = await node();
    const visc8Text = await page.locator('[data-testid="fluid-preview-section"]').innerText();
    const viscosityOk =
      visc8.viscosity === 8 &&
      visc8Text.includes('افت پخش 2') &&
      visc8Text.includes('فاصلهٔ جست‌وجوی شیب 2 بلوک') &&
      visc8Text.includes('کشش موجودات 0.60');
    await undoOne();
    const viscosityUndoOk = (await node()).viscosity === 4;
    const beforePreset = await rev();
    await page.locator('[data-testid="fluid-viscosity-preset-2"]').click();
    await waitRev(beforePreset);
    const presetOk = (await node()).viscosity === 2 && (await page.locator('[data-testid="fluid-preview-section"]').innerText()).includes('تأخیر پخش 4');
    await undoOne();
    const presetUndoOk = (await node()).viscosity === 4;

    // Color changes fluid frames + undo.
    const stillBefore = (await snapshot()).fluidPreview[FLUID].stillFrames[0].join(',');
    await fillChange('fluid-color', '#ff5522');
    const stillAfter = (await snapshot()).fluidPreview[FLUID].stillFrames[0].join(',');
    const colorOk = (await node()).color === '#ff5522' && stillAfter !== stillBefore;
    await undoOne();
    const colorUndoOk = (await node()).color === '#3aa6e0';

    // Animation frame count/ticks + undo.
    await fillChange('fluid-frames', 12);
    const framesAfter = await snapshot();
    const framesOk =
      (await node()).frames === 12 &&
      framesAfter.fluidPreview[FLUID].stillFrames.length === 12 &&
      framesAfter.fluidPreview[FLUID].flowFrames.length === 12 &&
      (await animAttr('data-frames')) === '12';
    await undoOne();
    const framesUndoOk = (await node()).frames === 8;
    await fillChange('fluid-frame-ticks', 4);
    const ticksOk =
      (await node()).frameTicks === 4 &&
      (await snapshot()).fluidPreview[FLUID].mcmetaJson.includes('"frametime": 4');
    await undoOne();
    const ticksUndoOk = (await node()).frameTicks === 2;

    // Title edits + undo.
    await fillChange('fluid-name-fa', 'آب آزمون');
    const titleOk = (await node()).nameFa === 'آب آزمون';
    await undoOne();
    const titleUndoOk = (await node()).nameFa === 'آب اخگر';
    await fillChange('fluid-name-en', 'Test Fluid');
    const titleEnOk = (await node()).nameEn === 'Test Fluid';
    await undoOne();

    // Bucket id edit + undo.
    await fillChange('fluid-bucket-item', 'firecraft:ember_bucket_2');
    const bucketOk =
      (await node()).bucketItem === 'firecraft:ember_bucket_2' &&
      (await page.locator('[data-testid="fluid-preview-section"]').innerText()).includes('firecraft:ember_bucket_2') &&
      (await page.locator('[data-testid="fluid-export-section"]').innerText()).includes('ember_bucket_2.png');
    await undoOne();
    const bucketUndoOk = (await node()).bucketItem === 'firecraft:ember_bucket';

    // Block form toggle: warning + export list without block files + undo.
    const beforeBlock = await rev();
    await page.locator('[data-testid="fluid-block-form"]').click();
    await waitRev(beforeBlock);
    const noBlock = await node();
    const noBlockSnap = await snapshot();
    const noBlockExport = await page.locator('[data-testid="fluid-export-section"]').innerText();
    const blockFormOk =
      noBlock.blockForm === false &&
      noBlockSnap.validation.warnings.some((w) => w.code === 'fluid.block_form_off' && w.nodeUuid === FLUID) &&
      (await page.locator('[data-testid="fluid-block-form-issue"]').innerText()).includes('حالت بلوک خاموشه') &&
      (await page.locator('[data-testid="fluid-preview-section"]').innerText()).includes('گذاشته نمی‌شه') &&
      !noBlockExport.includes('EmberFluidBlock.java') &&
      !noBlockExport.includes('ModFluidBlocks.java') &&
      !noBlockExport.includes('blockstates/ember_fluid.json');
    await undoOne();
    const blockFormUndoOk =
      (await node()).blockForm === true &&
      (await snapshot()).validation.warnings.length === 0 &&
      (await page.locator('[data-testid="fluid-export-section"]').innerText()).includes('EmberFluidBlock.java');

    // UI rejected edits show Persian field errors and clear on next valid edit.
    await page.locator('[data-testid="fluid-viscosity"]').fill('0');
    await page.locator('[data-testid="fluid-viscosity"]').dispatchEvent('change');
    await page.locator('[data-testid="fluid-viscosity-issue"]').waitFor({ timeout: 4000 });
    const uiVisc = await page.locator('[data-testid="fluid-viscosity-issue"]').innerText();
    const uiViscOk = uiVisc.includes('بین ۱ تا ۱۰') && (await node()).viscosity === 4;
    await fillChange('fluid-color', '#22aa66');
    await undoOne();
    await page.locator('[data-testid="fluid-frames"]').fill('1');
    await page.locator('[data-testid="fluid-frames"]').dispatchEvent('change');
    await page.locator('[data-testid="fluid-frames-issue"]').waitFor({ timeout: 4000 });
    const uiFrames = await page.locator('[data-testid="fluid-frames-issue"]').innerText();
    const uiFramesOk = uiFrames.includes('بین ۲ تا ۱۶') && (await node()).frames === 8;
    await fillChange('fluid-color', '#22aa66');
    await undoOne();
    await page.locator('[data-testid="fluid-color"]').fill('blue');
    await page.locator('[data-testid="fluid-color"]').dispatchEvent('change');
    await page.locator('[data-testid="fluid-color-issue"]').waitFor({ timeout: 4000 });
    const uiColor = await page.locator('[data-testid="fluid-color-issue"]').innerText();
    const uiColorOk = uiColor.includes('#3aa6e0') && (await node()).color === '#3aa6e0';
    await fillChange('fluid-color', '#22aa66');
    await undoOne();
    await page.locator('[data-testid="fluid-bucket-item"]').fill('firecraft:ember_shard');
    await page.locator('[data-testid="fluid-bucket-item"]').dispatchEvent('change');
    await page.locator('[data-testid="fluid-bucket-issue"]').waitFor({ timeout: 4000 });
    const uiBucket = await page.locator('[data-testid="fluid-bucket-issue"]').innerText();
    const uiBucketOk = uiBucket.includes('از قبل وجود داره') && (await node()).bucketItem === 'firecraft:ember_bucket';
    await fillChange('fluid-color', '#22aa66');
    await undoOne();

    // Create flow via UI: duplicate error, valid fluid, delete + undo, undo create.
    await page.locator('[data-testid="fluid-new"]').click();
    await page.locator('[data-testid="fluid-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-fluid-fa"]').fill('مایع تست');
    await page.locator('[data-testid="new-fluid-en"]').fill('Test Fluid');
    await page.locator('[data-testid="new-fluid-id"]').fill('firecraft:ember_fluid');
    await page.locator('[data-testid="create-fluid-submit"]').click();
    await page.locator('[data-testid="fluid-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="fluid-create-error"]').innerText();
    const dupUiOk = dupText.includes('قبلاً') && Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'fluid').length === 1;
    await page.locator('[data-testid="new-fluid-id"]').fill('firecraft:test_fluid');
    await page.locator('[data-testid="create-fluid-submit"]').click();
    await page.waitForFunction(
      () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => n.kind === 'fluid' && n.id === 'firecraft:test_fluid'),
      null,
      { timeout: 5000, polling: 60 }
    );
    const mini = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'fluid' && n.id === 'firecraft:test_fluid');
    const createOk =
      mini.color === '#3aa6e0' &&
      mini.viscosity === 4 &&
      mini.frames === 8 &&
      mini.frameTicks === 2 &&
      mini.bucketItem === 'firecraft:test_bucket' &&
      mini.blockForm === true &&
      (await page.locator('[data-testid="fluid-animation"]').getAttribute('data-frames')) === '8';
    const beforeDel = await rev();
    await page.locator('[data-testid="fluid-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:test_fluid');
    const createFlowOk = dupUiOk && createOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across all fluid fields.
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
    const set = (update) => ({ cmd: 'SetFluidField', uuid: FLUID, update });
    let rejectsOk = true;
    rejectsOk = (await expectReject(set({ field: 'viscosity', value: 0 }), 'viscosity', 'بین ۱ تا ۱۰')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'viscosity', value: 11 }), 'viscosity')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'frames', value: 1 }), 'frames', 'بین ۲ تا ۱۶')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'frames', value: 17 }), 'frames')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'frameTicks', value: 0 }), 'frameTicks', 'بین ۱ تا ۱۰')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'frameTicks', value: 11 }), 'frameTicks')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'color', value: 'blue' }), 'color', '#3aa6e0')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'bucketItem', value: 'other:bucket' }), 'bucketItem', 'firecraft')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'bucketItem', value: 'firecraft:ember_shard' }), 'bucketItem', 'از قبل وجود داره')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'bucketItem', value: 'firecraft:ember_fluid' }), 'bucketItem', 'یکی باشه')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateFluid', id: 'firecraft:ember_fluid', nameFa: 'تکراری', nameEn: 'Dup', color: null, viscosity: null }, 'id', 'قبلاً')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateFluid', id: 'firecraft:bad_fluid', nameFa: 'بد', nameEn: 'Bad', color: null, viscosity: 20 }, 'viscosity', 'بین ۱ تا ۱۰')) && rejectsOk;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      previewDomOk,
      viscosityOk,
      viscosityUndoOk,
      presetOk,
      presetUndoOk,
      colorOk,
      colorUndoOk,
      framesOk,
      framesUndoOk,
      ticksOk,
      ticksUndoOk,
      titleOk,
      titleUndoOk,
      titleEnOk,
      bucketOk,
      bucketUndoOk,
      blockFormOk,
      blockFormUndoOk,
      uiViscOk,
      uiFramesOk,
      uiColorOk,
      uiBucketOk,
      createFlowOk,
      rejectsOk,
      rejects
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'previewDomOk',
      'viscosityOk', 'viscosityUndoOk', 'presetOk', 'presetUndoOk', 'colorOk', 'colorUndoOk',
      'framesOk', 'framesUndoOk', 'ticksOk', 'ticksUndoOk', 'titleOk', 'titleUndoOk',
      'titleEnOk', 'bucketOk', 'bucketUndoOk', 'blockFormOk', 'blockFormUndoOk',
      'uiViscOk', 'uiFramesOk', 'uiColorOk', 'uiBucketOk', 'createFlowOk', 'rejectsOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/fluid-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
