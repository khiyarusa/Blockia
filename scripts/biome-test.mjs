#!/usr/bin/env node
// Stage 25 gate: biome form (climate, colors/swatches, spawns, features,
// music/ambient), honest overworld placement limit, Persian field errors,
// per-transaction undo, create/undo, and exported 26.4.1 biome JSON + Java hooks.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4414;
const exportDir = '/tmp/blockia-biome-export';
const GROVE = 'ad111111-1111-4111-8111-111111111111';
const WASTES = 'ad222222-2222-4222-8222-222222222222';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--biome-demo'],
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
  const biomeNode = async (uuid = GROVE) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    const snap0 = await snapshot();
    const grove0 = snap0.project.nodes[GROVE];
    const wastes0 = snap0.project.nodes[WASTES];
    const fixtureOk =
      grove0.kind === 'biome' &&
      grove0.dimension === 'end' &&
      grove0.temperature === 0.5 &&
      grove0.skyColor === '#ffb36b' &&
      grove0.fogColor === '#7a3418' &&
      grove0.waterColor === '#ff8a3c' &&
      grove0.spawns.length === 1 &&
      grove0.spawns[0].mob === 'minecraft:enderman' &&
      grove0.features.length === 1 &&
      grove0.musicSound === 'minecraft:music.overworld.grove' &&
      wastes0.dimension === 'nether' &&
      wastes0.hasPrecipitation === false &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      JSON.stringify(Object.keys(snap0.biomeJson).sort()) === JSON.stringify([GROVE, WASTES].sort()) &&
      snap0.biomeJson[GROVE].includes('minecraft:visual/sky_color') &&
      snap0.biomeJson[GROVE].includes('#ffb36b');

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_grove');
      window.__blockiaApp.openScreen('biomes');
    });
    await page.locator('[data-testid="biome-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const swatchText = await page.locator('[data-testid="biome-swatches"]').innerText();
    const limitText = await page.locator('[data-testid="biome-limit-note"]').innerText();
    const jsonText = await page.locator('[data-testid="biome-json-preview"]').innerText();
    const sectionText = await page.locator('[data-testid="biome-section"]').innerText();
    const humanCopy =
      swatchText.includes('آسمان') &&
      swatchText.includes('#ffb36b') &&
      swatchText.includes('مه') &&
      swatchText.includes('#7a3418') &&
      swatchText.includes('آب') &&
      swatchText.includes('#ff8a3c') &&
      swatchText.includes('چمن') &&
      swatchText.includes('برگ') &&
      limitText.includes('پایان') &&
      sectionText.includes('آب‌وهوا و بُعد') &&
      sectionText.includes('رنگ‌های بایوم') &&
      sectionText.includes('موسیقی و صدای محیطی') === false &&
      jsonText.includes('"has_precipitation": true') &&
      jsonText.includes('"minecraft:visual/sky_color": "#ffb36b"') &&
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
    const fillDraft = async (testId, value) => {
      const loc = page.locator(`[data-testid="${testId}"]`);
      await loc.fill(String(value));
      await loc.blur();
    };
    // Climate + color edits through the form with single undo.
    await setInput('biome-temperature', 1.25);
    const tempOk = (await biomeNode()).temperature === 1.25;
    await undoOne();
    const tempUndoOk = (await biomeNode()).temperature === 0.5;

    await setInput('biome-color-sky', '#00ff88');
    const colorNode = await biomeNode();
    const swatchAfter = await page.locator('[data-testid="biome-swatches"]').innerText();
    const colorOk =
      colorNode.skyColor === '#00ff88' &&
      swatchAfter.includes('#00ff88') &&
      (await snapshot()).biomeJson[GROVE].includes('#00ff88');
    await undoOne();
    const colorUndoOk = (await biomeNode()).skyColor === '#ffb36b';

    // Dimension switch to overworld shows honest Fabric limit warning; undo restores end.
    let before = await rev();
    await page.locator('[data-testid="biome-dimension"]').selectOption('overworld');
    await waitRev(before);
    const overworldSnap = await snapshot();
    const overworldWarn = overworldSnap.validation.warnings.find(
      (w) => w.code === 'biome.placement_overworld_limit' && w.field === 'dimension'
    );
    await page.locator('[data-testid="biome-dimension-note"]').waitFor({ timeout: 4000 });
    const overworldNote = await page.locator('[data-testid="biome-dimension-note"]').innerText();
    const overworldOk =
      (await biomeNode()).dimension === 'overworld' &&
      !!overworldWarn &&
      overworldWarn.messageFa.includes('Fabric') &&
      overworldWarn.messageFa.includes('پایدار') &&
      overworldNote.includes('پایدار');
    await undoOne();
    const dimensionUndoOk = (await biomeNode()).dimension === 'end';

    await setInput('biome-placement-weight', 7.5);
    const weightOk = (await biomeNode()).placementWeight === 7.5;
    await undoOne();
    const weightUndoOk = (await biomeNode()).placementWeight === 4;
    // Spawn entry add / edit / remove with undo.
    await fillDraft('biome-spawn-add-mob', 'minecraft:bat');
    await page.locator('[data-testid="biome-spawn-add-group"]').selectOption('ambient');
    await fillDraft('biome-spawn-add-weight', 15);
    await fillDraft('biome-spawn-add-min', 2);
    await fillDraft('biome-spawn-add-max', 4);
    before = await rev();
    await page.locator('[data-testid="biome-spawn-add"]').evaluate((el) => el.click());
    await waitRev(before);
    const spawned = (await biomeNode()).spawns;
    const spawnAddOk =
      spawned.length === 2 &&
      spawned[1].mob === 'minecraft:bat' &&
      spawned[1].group === 'ambient' &&
      spawned[1].weight === 15 &&
      spawned[1].minCount === 2 &&
      spawned[1].maxCount === 4;
    await undoOne();
    const spawnAddUndoOk = (await biomeNode()).spawns.length === 1;

    // Remove existing spawn + undo.
    before = await rev();
    await page.locator('[data-testid="biome-spawn-remove-0"]').evaluate((el) => el.click());
    await waitRev(before);
    const spawnRemoveOk = (await biomeNode()).spawns.length === 0;
    await undoOne();
    const spawnRemoveUndoOk = (await biomeNode()).spawns.length === 1;
    // Feature add / remove with undo.
    await page.locator('[data-testid="biome-feature-add-step"]').selectOption('fluid_springs');
    await fillDraft('biome-feature-add-id', 'minecraft:spring_lava');
    before = await rev();
    await page.locator('[data-testid="biome-feature-add"]').evaluate((el) => el.click());
    await waitRev(before);
    const featAfter = (await biomeNode()).features;
    const featureAddOk =
      featAfter.length === 2 &&
      featAfter[1].step === 'fluid_springs' &&
      featAfter[1].id === 'minecraft:spring_lava';
    before = await rev();
    await page.locator('[data-testid="biome-feature-remove-1"]').evaluate((el) => el.click());
    await waitRev(before);
    const featureRemoveOk = (await biomeNode()).features.length === 1;
    await undoOne();
    const featureUndoOk = (await biomeNode()).features.length === 2;
    await undoOne();
    const featureAddUndoOk = (await biomeNode()).features.length === 1;
    // Advanced music + ambient edits and undo.
    await page.locator('[data-testid="biome-advanced"]').evaluate((el) => el.click());
    await page.locator('[data-testid="biome-music-section"]').waitFor({ timeout: 4000 });
    await setInput('biome-music-sound', 'minecraft:music.overworld.meadow');
    const musicOk =
      (await biomeNode()).musicSound === 'minecraft:music.overworld.meadow' &&
      (await snapshot()).biomeJson[GROVE].includes('minecraft:music.overworld.meadow');
    await undoOne();
    const musicUndoOk = (await biomeNode()).musicSound === 'minecraft:music.overworld.grove';
    await setInput('biome-music-max', 30000);
    const delayOk = (await biomeNode()).musicMaxDelay === 30000;
    await undoOne();
    const delayUndoOk = (await biomeNode()).musicMaxDelay === 24000;
    await setInput('biome-ambient-sound', 'minecraft:ambient.caves');
    const ambientOk = (await biomeNode()).ambientSound === 'minecraft:ambient.caves';
    await undoOne();
    const ambientUndoOk = (await biomeNode()).ambientSound === 'minecraft:ambient.cave';
    // API rejects invalid values in Persian at exact fields.
    const rejects = await Promise.all([
      cmd({ cmd: 'SetBiomeField', uuid: GROVE, update: { field: 'skyColor', value: 'blue' } }),
      cmd({ cmd: 'SetBiomeField', uuid: GROVE, update: { field: 'temperature', value: 9 } }),
      cmd({ cmd: 'SetBiomeField', uuid: GROVE, update: { field: 'musicSound', value: 'bad' } }),
      cmd({
        cmd: 'SetBiomeField', uuid: GROVE,
        update: { field: 'spawns', value: [{ mob: 'firecraft:missing_mob', group: 'monster', weight: 1, minCount: 1, maxCount: 1 }] }
      }),
      cmd({
        cmd: 'SetBiomeField', uuid: GROVE,
        update: { field: 'features', value: [{ step: 'lakes', id: 'BAD FEATURE' }] }
      })
    ]);
    const rejectsOk =
      !rejects[0].ok && rejects[0].error?.field === 'skyColor' && rejects[0].error.messageFa.includes('رنگ') &&
      !rejects[1].ok && rejects[1].error?.field === 'temperature' && rejects[1].error.messageFa.includes('دما') &&
      !rejects[2].ok && rejects[2].error?.field === 'musicSound' && rejects[2].error.messageFa.includes('صدا') &&
      !rejects[3].ok && rejects[3].error?.field === 'spawns[0].mob' && rejects[3].error.messageFa.includes('موجود') &&
      !rejects[4].ok && rejects[4].error?.field === 'features[0].id' && rejects[4].error.messageFa.includes('فیچر');
    // CreateBiome -> JSON view -> duplicate refusal -> undo.
    const created = await cmd({
      cmd: 'CreateBiome', id: 'firecraft:test_biome', nameFa: 'بایوم تست', nameEn: 'Test Biome', dimension: 'end'
    });
    const createdUuid = created.outcome?.createdNodes?.[0];
    const snapCreated = await snapshot();
    const createdNode = snapCreated.project.nodes[createdUuid];
    const createOk =
      created.ok &&
      createdNode?.kind === 'biome' &&
      createdNode.skyColor === '#78a7ff' &&
      snapCreated.biomeJson[createdUuid].includes('"has_precipitation": true') &&
      snapCreated.validation.errors.length === 0;
    const duplicate = await cmd({
      cmd: 'CreateBiome', id: 'firecraft:test_biome', nameFa: 'تکراری', nameEn: 'Dup', dimension: 'end'
    });
    const duplicateOk = !duplicate.ok && duplicate.error?.field === 'id' && duplicate.error.messageFa.includes('شناسه');
    const undoRes = await api('/undo', {});
    const createUndoOk = undoRes.ok && !(await snapshot()).project.nodes[createdUuid];
    // Exported files: pinned biome JSON, Java placement hooks, main hook, lang.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const grovePath = resolve(exportDir, 'src/main/resources/data/firecraft/worldgen/biome/ember_grove.json');
    const wastesPath = resolve(exportDir, 'src/main/resources/data/firecraft/worldgen/biome/ember_wastes.json');
    const biomesJavaPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/registry/ModBiomes.java');
    const mainPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/FirecraftMod.java');
    const groveJson = existsSync(grovePath) ? readFileSync(grovePath, 'utf8') : '';
    const wastesJson = existsSync(wastesPath) ? readFileSync(wastesPath, 'utf8') : '';
    const biomesJava = existsSync(biomesJavaPath) ? readFileSync(biomesJavaPath, 'utf8') : '';
    const mainJava = existsSync(mainPath) ? readFileSync(mainPath, 'utf8') : '';
    const faLang = existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/lang/fa_ir.json'))
      ? readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/lang/fa_ir.json'), 'utf8')
      : '';
    const exportOk =
      exported.ok &&
      groveJson.includes('"minecraft:visual/sky_color": "#ffb36b"') &&
      groveJson.includes('"sound": "minecraft:music.overworld.grove"') &&
      groveJson.includes('"minecraft:enderman"') &&
      groveJson.includes('"minecraft:patch_grass_plain"') &&
      wastesJson.includes('"minecraft:magma_cube"') &&
      wastesJson.includes('"minecraft:spring_lava"') &&
      biomesJava.includes('public final class ModBiomes') &&
      biomesJava.includes('TheEndBiomes.addHighlandsBiome(EMBER_GROVE, 4.00);') &&
      biomesJava.includes('NetherBiomes.addNetherBiome(EMBER_WASTES, Climate.target(0.60f, 0.00f, 0.50f, 0.50f, 0.00f, 0.00f));') &&
      biomesJava.includes('"firecraft:ember_grove|end|end_highlands:4.00|spawns:1|features:1"') &&
      biomesJava.includes('"firecraft:ember_wastes|nether|nether_climate|spawns:1|features:1"') &&
      biomesJava.includes('LOGGER.info("Blockia biomes: {}"') &&
      mainJava.includes('ModBiomes.register();') &&
      faLang.includes('biome.firecraft.ember_grove') &&
      faLang.includes('بیشهٔ اخگر');
    rmSync(exportDir, { recursive: true, force: true });

    const metrics = {
      ok:
        fixtureOk && humanCopy && tempOk && tempUndoOk && colorOk && colorUndoOk &&
        overworldOk && dimensionUndoOk && weightOk && weightUndoOk && spawnAddOk &&
        spawnAddUndoOk && spawnRemoveOk && spawnRemoveUndoOk && featureAddOk &&
        featureRemoveOk && featureUndoOk && featureAddUndoOk && musicOk && musicUndoOk &&
        delayOk && delayUndoOk && ambientOk && ambientUndoOk && rejectsOk &&
        createOk && duplicateOk && createUndoOk && exportOk,
      fixtureOk, humanCopy, tempOk, tempUndoOk, colorOk, colorUndoOk,
      overworldOk, dimensionUndoOk, weightOk, weightUndoOk, spawnAddOk,
      spawnAddUndoOk, spawnRemoveOk, spawnRemoveUndoOk, featureAddOk,
      featureRemoveOk, featureUndoOk, featureAddUndoOk, musicOk, musicUndoOk,
      delayOk, delayUndoOk, ambientOk, ambientUndoOk, rejectsOk,
      createOk, duplicateOk, createUndoOk, exportOk
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/biome-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
