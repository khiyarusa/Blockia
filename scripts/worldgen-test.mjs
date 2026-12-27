#!/usr/bin/env node
// Stage 26 gate: ore wizard depth chart matches generated feature JSON,
// tree/flower features, structure template editor + placement/loot, Persian
// exact-field rejects, undo, create/duplicate, exported data + Java hooks.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4416;
const exportDir = '/tmp/blockia-worldgen-export';
const ORE = 'ae111111-1111-4111-8111-111111111111';
const TREE = 'ae222222-2222-4222-8222-222222222222';
const FLOWER = 'ae333333-3333-4333-8333-333333333333';
const RUIN = 'af111111-1111-4111-8111-111111111111';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--worldgen-demo'],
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
  const node = async (uuid = ORE) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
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
    const ore0 = snap0.project.nodes[ORE];
    const tree0 = snap0.project.nodes[TREE];
    const flower0 = snap0.project.nodes[FLOWER];
    const ruin0 = snap0.project.nodes[RUIN];
    const fixtureOk =
      ore0.kind === 'feature' &&
      ore0.featureKind === 'ore' &&
      ore0.block === 'firecraft:ember_ore_block' &&
      ore0.replace === 'minecraft:stone' &&
      ore0.minY === 0 && ore0.maxY === 48 &&
      ore0.veinsPerChunk === 4 && ore0.veinSize === 5 &&
      tree0.featureKind === 'tree' &&
      tree0.leafBlock === 'minecraft:oak_leaves' &&
      flower0.featureKind === 'flower' &&
      ruin0.kind === 'structure' &&
      ruin0.blocks.length === 4 &&
      ruin0.spacing === 32 &&
      ruin0.lootTable === 'minecraft:chests/simple_dungeon' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      Object.keys(snap0.featureJson).length === 3 &&
      Object.keys(snap0.structureJson).length === 1;

    // Ore editor: depth chart must match the generated feature/placed JSON.
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_ore');
      window.__blockiaApp.openScreen('features');
    });
    await page.locator('[data-testid="feature-depth-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(200);
    const chart = page.locator('[data-testid="ore-depth-chart"]');
    const chartData = {
      minY: Number(await chart.getAttribute('data-min-y')),
      maxY: Number(await chart.getAttribute('data-max-y')),
      veins: Number(await chart.getAttribute('data-veins')),
      size: Number(await chart.getAttribute('data-size'))
    };
    const orePreview = JSON.parse(snap0.featureJson[ORE]);
    const depthMatchesJson =
      chartData.minY === orePreview.placed.placement[2].height.min_inclusive.absolute &&
      chartData.maxY === orePreview.placed.placement[2].height.max_inclusive.absolute &&
      chartData.veins === orePreview.placed.placement[0].count &&
      chartData.size === orePreview.configured.size;
    const sectionText = await page.locator('[data-testid="feature-section"]').innerText();
    const jsonText = await page.locator('[data-testid="feature-json-preview"]').innerText();
    const humanCopy =
      sectionText.includes('نمودار عمق سنگ معدن') &&
      sectionText.includes('رگه در هر چانک') &&
      sectionText.includes('بلوک در هر رگه') &&
      sectionText.includes('این نمودار دقیقاً از همون عددهایی') &&
      sectionText.includes('بایوم‌های هدف') &&
      jsonText.includes('"type": "minecraft:ore"') &&
      jsonText.includes('"min_inclusive"') &&
      !sectionText.includes('undefined');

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

    // Ore depth / count edit updates chart + JSON preview and undoes exactly.
    await setInput('feature-min-y', -16);
    const chartMin = Number(await chart.getAttribute('data-min-y'));
    const snapEdited = await snapshot();
    const editedPreview = JSON.parse(snapEdited.featureJson[ORE]);
    const depthEditOk =
      (await node()).minY === -16 &&
      chartMin === -16 &&
      editedPreview.placed.placement[2].height.min_inclusive.absolute === -16 &&
      (await page.locator('[data-testid="feature-json-preview"]').innerText()).includes('-16');
    await undoOne();
    const depthUndoOk = (await node()).minY === 0;

    await setInput('feature-veins', 7);
    const veinsOk =
      (await node()).veinsPerChunk === 7 &&
      JSON.parse((await snapshot()).featureJson[ORE]).placed.placement[0].count === 7;
    await undoOne();
    const veinsUndoOk = (await node()).veinsPerChunk === 4;

    await setInput('feature-size', 8);
    const sizeOk = (await node()).veinSize === 8;
    await undoOne();
    const sizeUndoOk = (await node()).veinSize === 5;

    // Tree editor: height edit reflects in configured JSON; undo restores.
    await page.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_tree'));
    await page.locator('[data-testid="feature-tree-section"]').waitFor({ timeout: 5000 });
    await setInput('feature-tree-height', 6);
    const treeOk =
      (await node(TREE)).treeHeight === 6 &&
      JSON.parse((await snapshot()).featureJson[TREE]).configured.trunk_placer.base_height === 6;
    await undoOne();
    const treeUndoOk = (await node(TREE)).treeHeight === 4;

    // Flower editor: count edit + undo.
    await page.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_flower'));
    await page.locator('[data-testid="feature-flower-section"]').waitFor({ timeout: 5000 });
    await setInput('feature-veins', 12);
    const flowerOk =
      (await node(FLOWER)).veinsPerChunk === 12 &&
      JSON.parse((await snapshot()).featureJson[FLOWER]).placed.placement[0].count === 12;
    await undoOne();
    const flowerUndoOk = (await node(FLOWER)).veinsPerChunk === 6;

    // Ore dimension mismatch warning + undo (overworld biomes under nether).
    await page.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_ore'));
    await page.waitForTimeout(150);
    let before = await rev();
    await page.locator('[data-testid="feature-dimension"]').selectOption('nether');
    await waitRev(before);
    const mismatch = (await snapshot()).validation.warnings.find(
      (w) => w.code === 'feature.dimension_mismatch' && w.field === 'targetBiomes'
    );
    const mismatchOk = (await node()).dimension === 'nether' && !!mismatch && mismatch.messageFa.includes('بُعد');
    await undoOne();
    const mismatchUndoOk = (await node()).dimension === 'overworld';

    // Structure editor: placement edit/undo, block add/remove/undo, loot edit/undo.
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_ruin');
      window.__blockiaApp.openScreen('structures');
    });
    await page.locator('[data-testid="structure-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(200);
    const structureText = await page.locator('[data-testid="structure-section"]').innerText();
    const structureHumanCopy =
      structureText.includes('قالب سازه') &&
      structureText.includes('فاصلهٔ سازه‌ها') &&
      structureText.includes('فاصلهٔ جداکننده') &&
      structureText.includes('جدول لوت صندوق‌ها') &&
      structureText.includes('پیش‌نمایش سه‌بعدی') &&
      structureText.includes('ویرانهٔ اخگر') &&
      !structureText.includes('undefined');
    const blockRows = await page.locator('[data-testid="structure-template-section"] .block-row').count();
    const rowsOk = blockRows === 4;

    await setInput('structure-spacing', 40);
    const spacingOk =
      (await node(RUIN)).spacing === 40 &&
      JSON.parse((await snapshot()).structureJson[RUIN]).structure_set.placement.spacing === 40;
    await undoOne();
    const spacingUndoOk = (await node(RUIN)).spacing === 32;

    await setInput('structure-loot', 'minecraft:chests/abandoned_mineshaft');
    const lootOk =
      (await node(RUIN)).lootTable === 'minecraft:chests/abandoned_mineshaft' &&
      JSON.parse((await snapshot()).structureJson[RUIN]).template.loot_table === 'minecraft:chests/abandoned_mineshaft';
    await undoOne();
    const lootUndoOk = (await node(RUIN)).lootTable === 'minecraft:chests/simple_dungeon';

    const fillDraft = async (testId, value) => {
      const loc = page.locator(`[data-testid="${testId}"]`);
      await loc.fill(String(value));
      await loc.blur();
    };
    await fillDraft('structure-block-add-block', 'firecraft:ember_block');
    await fillDraft('structure-block-add-x', 2);
    await fillDraft('structure-block-add-y', 1);
    await fillDraft('structure-block-add-z', 1);
    before = await rev();
    await page.locator('[data-testid="structure-block-add"]').evaluate((el) => el.click());
    await waitRev(before);
    const blocksAfterAdd = (await node(RUIN)).blocks;
    const blockAddOk =
      blocksAfterAdd.length === 5 &&
      blocksAfterAdd[4].block === 'firecraft:ember_block' &&
      blocksAfterAdd[4].x === 2 &&
      blocksAfterAdd[4].y === 1 &&
      blocksAfterAdd[4].z === 1 &&
      JSON.parse((await snapshot()).structureJson[RUIN]).template.blocks.length === 5;
    before = await rev();
    await page.locator('[data-testid="structure-block-remove-4"]').evaluate((el) => el.click());
    await waitRev(before);
    const blockRemoveOk = (await node(RUIN)).blocks.length === 4;
    await undoOne();
    const blockUndoOk = (await node(RUIN)).blocks.length === 5;
    await undoOne();
    const blockAddUndoOk = (await node(RUIN)).blocks.length === 4;

    // API rejects in human Persian at exact fields.
    const rejects = await Promise.all([
      cmd({ cmd: 'SetFeatureField', uuid: ORE, update: { field: 'veinsPerChunk', value: 0 } }),
      cmd({ cmd: 'SetFeatureField', uuid: ORE, update: { field: 'minY', value: -999 } }),
      cmd({ cmd: 'SetFeatureField', uuid: ORE, update: { field: 'block', value: 'firecraft:missing_block' } }),
      cmd({ cmd: 'SetFeatureField', uuid: ORE, update: { field: 'targetBiomes', value: ['BAD BIOME'] } }),
      cmd({ cmd: 'SetStructureField', uuid: RUIN, update: { field: 'separation', value: 32 } }),
      cmd({ cmd: 'SetStructureField', uuid: RUIN, update: { field: 'size', value: 9 } }),
      cmd({ cmd: 'SetStructureField', uuid: RUIN, update: { field: 'blocks', value: [] } }),
      cmd({ cmd: 'SetStructureField', uuid: RUIN, update: { field: 'blocks', value: [{ block: 'firecraft:ember_block', x: 16, y: 0, z: 0 }] } }),
      cmd({ cmd: 'SetStructureField', uuid: RUIN, update: { field: 'lootTable', value: 'bad loot' } })
    ]);
    const rejectsOk =
      !rejects[0].ok && rejects[0].error?.field === 'veinsPerChunk' && rejects[0].error.messageFa.includes('رگه') &&
      !rejects[1].ok && rejects[1].error?.field === 'minY' && rejects[1].error.messageFa.includes('عمق') &&
      !rejects[2].ok && rejects[2].error?.field === 'block' && rejects[2].error.messageFa.includes('بلوک') &&
      !rejects[3].ok && rejects[3].error?.field === 'targetBiomes[0]' && rejects[3].error.messageFa.includes('بایوم') &&
      !rejects[4].ok && rejects[4].error?.field === 'separation' && rejects[4].error.messageFa.includes('جداکننده') &&
      !rejects[5].ok && rejects[5].error?.field === 'size' && rejects[5].error.messageFa.includes('عمق') &&
      !rejects[6].ok && rejects[6].error?.field === 'blocks' && rejects[6].error.messageFa.includes('قالب') &&
      !rejects[7].ok && rejects[7].error?.field === 'blocks[0].x' && rejects[7].error.messageFa.includes('مختصات') &&
      !rejects[8].ok && rejects[8].error?.field === 'lootTable' && rejects[8].error.messageFa.includes('لوت');

    // Create feature/structure -> duplicate refusal -> undo.
    const createdFeature = await cmd({
      cmd: 'CreateFeature', id: 'firecraft:test_feature', nameFa: 'فیچر تست', nameEn: 'Test Feature', kind: 'tree'
    });
    const featureUuid = createdFeature.outcome?.createdNodes?.[0];
    const snapCreated = await snapshot();
    const createdFeatureOk =
      createdFeature.ok &&
      snapCreated.project.nodes[featureUuid]?.featureKind === 'tree' &&
      snapCreated.project.nodes[featureUuid]?.block === 'minecraft:oak_log' &&
      !!snapCreated.featureJson[featureUuid];
    const duplicateFeature = await cmd({
      cmd: 'CreateFeature', id: 'firecraft:test_feature', nameFa: 'تکراری', nameEn: 'Dup', kind: 'ore'
    });
    const duplicateOk = !duplicateFeature.ok && duplicateFeature.error?.field === 'id' && duplicateFeature.error.messageFa.includes('شناسه');
    const createdStructure = await cmd({
      cmd: 'CreateStructure', id: 'firecraft:test_structure', nameFa: 'سازهٔ تست', nameEn: 'Test Structure', dimension: 'end'
    });
    const structureUuid = createdStructure.outcome?.createdNodes?.[0];
    const createdStructureOk =
      createdStructure.ok &&
      snapCreated.project.nodes[RUIN] &&
      (await snapshot()).project.nodes[structureUuid]?.blocks.length === 1 &&
      !!(await snapshot()).structureJson[structureUuid];
    let undoRes = await api('/undo', {});
    const undoStructureOk = undoRes.ok && !(await snapshot()).project.nodes[structureUuid];
    undoRes = await api('/undo', {});
    const undoFeatureOk = undoRes.ok && !(await snapshot()).project.nodes[featureUuid];

    // Exported files: pinned feature JSON, structure JSON/NBT, Java hooks, lang.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const read = (rel) => (existsSync(resolve(exportDir, rel)) ? readFileSync(resolve(exportDir, rel), 'utf8') : '');
    const oreCfg = read('src/main/resources/data/firecraft/worldgen/feature/ember_ore.json');
    const orePlaced = read('src/main/resources/data/firecraft/worldgen/placed_feature/ember_ore.json');
    const treeCfg = read('src/main/resources/data/firecraft/worldgen/feature/ember_tree.json');
    const flowerCfg = read('src/main/resources/data/firecraft/worldgen/feature/ember_flower.json');
    const structureJson = read('src/main/resources/data/firecraft/worldgen/structure/ember_ruin.json');
    const setJson = read('src/main/resources/data/firecraft/worldgen/structure_set/ember_ruin.json');
    const poolJson = read('src/main/resources/data/firecraft/worldgen/template_pool/ember_ruin/start.json');
    const tagJson = read('src/main/resources/data/firecraft/tags/worldgen/biome/has_structure/ember_ruin.json');
    const nbtPath = resolve(exportDir, 'src/main/resources/data/firecraft/structure/ember_ruin.nbt');
    const nbt = existsSync(nbtPath) ? readFileSync(nbtPath) : Buffer.alloc(0);
    const worldgenJava = read('src/main/java/com/blockia/firecraft/registry/ModWorldgen.java');
    const mainJava = read('src/main/java/com/blockia/firecraft/FirecraftMod.java');
    const faLang = read('src/main/resources/assets/firecraft/lang/fa_ir.json');
    const exportOk =
      exported.ok &&
      oreCfg.includes('"type": "minecraft:ore"') &&
      oreCfg.includes('"state": "firecraft:ember_ore_block"') &&
      orePlaced.includes('"count": 4') &&
      orePlaced.includes('"absolute": 48') &&
      treeCfg.includes('"type": "minecraft:tree"') &&
      treeCfg.includes('"properties"') &&
      flowerCfg.includes('"type": "minecraft:simple_block"') &&
      structureJson.includes('"type": "minecraft:jigsaw"') &&
      structureJson.includes('"#firecraft:has_structure/ember_ruin"') &&
      setJson.includes('"spacing": 32') &&
      setJson.includes('"separation": 8') &&
      poolJson.includes('minecraft:single_pool_element') &&
      tagJson.includes('"#minecraft:is_overworld"') &&
      nbt.length > 20 &&
      nbt[0] === 0x1f && nbt[1] === 0x8b &&
      nbt.toString('utf8').includes('minecraft:chests/simple_dungeon') &&
      worldgenJava.includes('BiomeModifications.addFeature(selector, GenerationStep.Decoration.UNDERGROUND_ORES, EMBER_ORE);') &&
      worldgenJava.includes('GenerationStep.Decoration.VEGETAL_DECORATION, EMBER_TREE);') &&
      worldgenJava.includes('GenerationStep.Decoration.VEGETAL_DECORATION, EMBER_FLOWER);') &&
      worldgenJava.includes('Blockia features:') &&
      worldgenJava.includes('Blockia structures:') &&
      mainJava.includes('ModWorldgen.register();') &&
      faLang.includes('feature.firecraft.ember_ore') &&
      faLang.includes('structure.firecraft.ember_ruin');
    rmSync(exportDir, { recursive: true, force: true });

    const metrics = {
      ok:
        fixtureOk && depthMatchesJson && humanCopy && depthEditOk && depthUndoOk &&
        veinsOk && veinsUndoOk && sizeOk && sizeUndoOk && treeOk && treeUndoOk &&
        flowerOk && flowerUndoOk && mismatchOk && mismatchUndoOk &&
        structureHumanCopy && rowsOk && spacingOk && spacingUndoOk && lootOk &&
        lootUndoOk && blockAddOk && blockRemoveOk && blockUndoOk && blockAddUndoOk &&
        rejectsOk && createdFeatureOk && duplicateOk && createdStructureOk &&
        undoStructureOk && undoFeatureOk && exportOk,
      fixtureOk, depthMatchesJson, humanCopy, depthEditOk, depthUndoOk,
      veinsOk, veinsUndoOk, sizeOk, sizeUndoOk, treeOk, treeUndoOk,
      flowerOk, flowerUndoOk, mismatchOk, mismatchUndoOk,
      structureHumanCopy, rowsOk, spacingOk, spacingUndoOk, lootOk,
      lootUndoOk, blockAddOk, blockRemoveOk, blockUndoOk, blockAddUndoOk,
      rejectsOk, createdFeatureOk, duplicateOk, createdStructureOk,
      undoStructureOk, undoFeatureOk, exportOk,
      chartData
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/worldgen-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
