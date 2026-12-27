#!/usr/bin/env node
// Stage 24 gate: spawn rules (dimension, biomes, weight, group, time, light),
// relative weight explanation, spawn preview table, Persian mismatched-dimension
// warning, per-transaction undo, and Fabric biome-modification export checks.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4412;
const exportDir = '/tmp/blockia-spawn-export';
const GOLEM = 'ac111111-1111-4111-8111-111111111111';
const SHEEP = 'ac222222-2222-4222-8222-222222222222';
const HOUND = 'ac333333-3333-4333-8333-333333333333';
const WRAITH = 'ac444444-4444-4444-8444-444444444444';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--spawn-demo'],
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
  const mobNode = async (uuid = GOLEM) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    const snap0 = await snapshot();
    const golem0 = snap0.project.nodes[GOLEM];
    const sheep0 = snap0.project.nodes[SHEEP];
    const hound0 = snap0.project.nodes[HOUND];
    const wraith0 = snap0.project.nodes[WRAITH];
    const preview0 = snap0.spawnPreview;
    const row = (id) => preview0.rows.find((r) => r.mobId === id);
    const fixtureOk =
      golem0.spawn.dimension === 'overworld' &&
      golem0.spawn.time === 'night' &&
      golem0.spawn.light === 'dark' &&
      golem0.spawn.weight === 8 &&
      golem0.spawn.biomes.join(',') === 'minecraft:plains,#minecraft:is_forest' &&
      sheep0.spawn.dimension === 'overworld' &&
      sheep0.spawn.time === 'day' &&
      sheep0.spawn.light === 'bright' &&
      sheep0.spawn.weight === 6 &&
      hound0.spawn.dimension === 'overworld' &&
      hound0.spawn.weight === 4 &&
      wraith0.spawn.dimension === 'nether' &&
      wraith0.spawn.biomes.join(',') === '#minecraft:is_nether' &&
      wraith0.spawn.time === 'any' &&
      wraith0.spawn.light === 'dark' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      preview0.rows.length === 4 &&
      preview0.activeEntries === 4 &&
      preview0.explanationFa.includes('شانس نسبی') &&
      Math.abs(row('firecraft:ember_golem').relativePercent - 100) < 0.01 &&
      Math.abs(row('firecraft:ember_sheep').relativePercent - 60) < 0.01 &&
      Math.abs(row('firecraft:ember_hound').relativePercent - 40) < 0.01 &&
      Math.abs(row('firecraft:ember_wraith').relativePercent - 100) < 0.01 &&
      row('firecraft:ember_wraith').dimensionSelectorJava === 'foundInTheNether()' &&
      row('firecraft:ember_golem').dimensionSelectorJava === 'foundInOverworld()';

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_golem');
      window.__blockiaApp.openScreen('mobs');
    });
    await page.locator('[data-testid="mob-spawn-section"]').waitFor({ timeout: 5000 });
    await page.locator('[data-testid="mob-spawn-section"]').scrollIntoViewIfNeeded();
    await page.waitForTimeout(250);
    const sectionText = await page.locator('[data-testid="mob-spawn-section"]').innerText();
    const weightText = await page.locator('[data-testid="mob-weight-chance"]').innerText();
    const tableText = await page.locator('[data-testid="mob-spawn-table-section"]').innerText();
    const humanCopy =
      sectionText.includes('بُعد اسپاون') &&
      sectionText.includes('ساعت اسپاون') &&
      sectionText.includes('نور اسپاون') &&
      sectionText.includes('پیش‌فرض فقط توی همین بُعد اسپاون می‌شه') &&
      sectionText.includes('نادیده گرفته می‌شه') &&
      weightText.includes('وزن یعنی شانس نسبی') &&
      weightText.includes('٪') &&
      tableText.includes('جدول اسپاون پروژه') &&
      tableText.includes('شانس نسبی') &&
      tableText.includes('گولم اخگر') &&
      tableText.includes('روح اخگری') &&
      tableText.includes('۶۰٪') &&
      tableText.includes('۴۰٪') &&
      !tableText.includes('undefined');

    const rowCount = await page.locator('[data-testid="spawn-preview-table"] tbody tr').count();
    const tableRowsOk = rowCount >= 4;

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').click();
      await waitRev(before);
    };
    const setInput = async (testId, value) => {
      const before = await rev();
      await page.locator(`[data-testid="${testId}"]`).fill(String(value));
      await page.locator(`[data-testid="${testId}"]`).blur();
      await waitRev(before);
    };

    // Dimension -> time -> light through the UI, each with a single undo.
    let before = await rev();
    await page.locator('[data-testid="mob-spawn-dimension"]').selectOption('nether');
    await waitRev(before);
    const afterNether = await mobNode();
    const netherMismatch = (await snapshot()).validation.warnings.find(
      (w) => w.code === 'spawn.dimension_mismatch' && w.field === 'spawn.biomes[0]'
    );
    await page.locator('[data-testid="mob-spawn-biome-warning"]').waitFor({ timeout: 4000 });
    const warningUi = await page.locator('[data-testid="mob-spawn-biome-warning"]').innerText();
    const dimensionOk =
      afterNether.spawn.dimension === 'nether' &&
      !!netherMismatch &&
      netherMismatch.messageFa.includes('دوزخ') &&
      netherMismatch.messageFa.includes('پیش‌فرض') &&
      warningUi.includes('پیش‌فرض');
    await undoOne();
    const dimensionUndoOk = (await mobNode()).spawn.dimension === 'overworld';

    before = await rev();
    await page.locator('[data-testid="mob-spawn-time"]').selectOption('day');
    await waitRev(before);
    const timeOk = (await mobNode()).spawn.time === 'day';
    await undoOne();
    const timeUndoOk = (await mobNode()).spawn.time === 'night';

    before = await rev();
    await page.locator('[data-testid="mob-spawn-light"]').selectOption('bright');
    await waitRev(before);
    const lightOk = (await mobNode()).spawn.light === 'bright';
    await undoOne();
    const lightUndoOk = (await mobNode()).spawn.light === 'dark';

    // Weight relative chance: select sheep, raise weight 6 -> 12; hound share 40% -> 25%.
    await page.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_sheep'));
    await page.waitForTimeout(200);
    await setInput('mob-spawn-weight', 12);
    const snapAfterWeight = await snapshot();
    const sheepRow = snapAfterWeight.spawnPreview.rows.find((r) => r.mobId === 'firecraft:ember_sheep');
    const houndRow = snapAfterWeight.spawnPreview.rows.find((r) => r.mobId === 'firecraft:ember_hound');
    const weightTextAfter = await page.locator('[data-testid="mob-weight-chance"]').innerText();
    const weightRelativeOk =
      (await mobNode(SHEEP)).spawn.weight === 12 &&
      Math.abs(sheepRow.relativePercent - 75) < 0.01 &&
      Math.abs(houndRow.relativePercent - 25) < 0.01 &&
      weightTextAfter.includes('۷۵٪');
    await undoOne();
    const weightUndoOk = (await mobNode(SHEEP)).spawn.weight === 6;

    // API rejects bad biome / weight in human Persian at exact fields.
    const rejectedBiome = await cmd({
      cmd: 'SetMobField',
      uuid: GOLEM,
      update: {
        field: 'spawn',
        value: {
          group: 'monster', weight: 8, minGroup: 1, maxGroup: 2,
          biomes: ['BAD BIOME'], dimension: 'overworld', time: 'night', light: 'dark'
        }
      }
    });
    const rejectedWeight = await cmd({
      cmd: 'SetMobField',
      uuid: GOLEM,
      update: {
        field: 'spawn',
        value: {
          group: 'monster', weight: 0, minGroup: 1, maxGroup: 2,
          biomes: ['minecraft:plains'], dimension: 'overworld', time: 'night', light: 'dark'
        }
      }
    });
    const rejectsOk =
      !rejectedBiome.ok &&
      rejectedBiome.error?.field === 'spawn.biomes[0]' &&
      rejectedBiome.error.messageFa.includes('بایوم') &&
      !rejectedWeight.ok &&
      rejectedWeight.error?.field === 'spawn.weight' &&
      rejectedWeight.error.messageFa.includes('وزن');

    // Full mismatch can only stay in the wrong dimension by changing dimension; undo restores.
    const beforeMismatch = await rev();
    const mismatchCmd = await cmd({
      cmd: 'SetMobField',
      uuid: GOLEM,
      update: {
        field: 'spawn',
        value: {
          group: 'monster', weight: 8, minGroup: 1, maxGroup: 2,
          biomes: ['minecraft:the_nether'], dimension: 'overworld', time: 'night', light: 'dark'
        }
      }
    });
    const snapMismatch = await snapshot();
    const mismatchRow = snapMismatch.spawnPreview.rows.find((r) => r.mobUuid === GOLEM);
    const mismatchWarn = snapMismatch.validation.warnings.find(
      (w) => w.code === 'spawn.dimension_mismatch' && w.field === 'spawn.biomes[0]'
    );
    const mismatchOk =
      mismatchCmd.ok &&
      mismatchRow.active === false &&
      mismatchRow.ignoredBiomes.join(',') === 'minecraft:the_nether' &&
      mismatchRow.noteFa.includes('بُعد اشتباه') &&
      !!mismatchWarn &&
      mismatchWarn.messageFa.includes('دوزخ');
    const undoRes = await api('/undo', {});
    const mismatchUndoOk =
      undoRes.ok &&
      (await snapshot()).revision > beforeMismatch &&
      (await mobNode()).spawn.biomes.join(',') === 'minecraft:plains,#minecraft:is_forest';

    // Exported Java wires Fabric biome modification + spawn placement, per dimension.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const spawnsPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/registry/ModSpawns.java');
    const mainPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/FirecraftMod.java');
    const spawnsJava = existsSync(spawnsPath) ? readFileSync(spawnsPath, 'utf8') : '';
    const mainJava = existsSync(mainPath) ? readFileSync(mainPath, 'utf8') : '';
    const exportOk =
      exported.ok &&
      spawnsJava.includes('public final class ModSpawns') &&
      spawnsJava.includes('ENTRY_COUNT = 4') &&
      spawnsJava.includes('BiomeModifications.addSpawn(selector, MobCategory.MONSTER, ModEntities.EMBER_GOLEM, 8, 1, 2);') &&
      spawnsJava.includes('BiomeModifications.addSpawn(selector, MobCategory.MONSTER, ModEntities.EMBER_WRAITH, 10, 1, 2);') &&
      spawnsJava.includes('BiomeSelectors.foundInOverworld()') &&
      spawnsJava.includes('BiomeSelectors.foundInTheNether()') &&
      spawnsJava.includes('Identifier.fromNamespaceAndPath("minecraft", "is_forest")') &&
      spawnsJava.includes('Identifier.fromNamespaceAndPath("minecraft", "is_nether")') &&
      spawnsJava.includes('SpawnPlacements.register(ModEntities.EMBER_GOLEM') &&
      spawnsJava.includes('isDarkOutside()') &&
      spawnsJava.includes('isBrightOutside()') &&
      spawnsJava.includes('getMaxLocalRawBrightness(pos) >= 8') &&
      spawnsJava.includes('getMaxLocalRawBrightness(pos) < 8') &&
      spawnsJava.includes('"firecraft:ember_golem|overworld|monster|minecraft:plains+#minecraft:is_forest|8|1-2|night|dark"') &&
      spawnsJava.includes('"firecraft:ember_wraith|nether|monster|#minecraft:is_nether|10|1-2|any|dark"') &&
      spawnsJava.includes('LOGGER.info("Blockia spawns: {}"') &&
      mainJava.includes('ModSpawns.register();');
    rmSync(exportDir, { recursive: true, force: true });

    const metrics = {
      ok:
        fixtureOk && humanCopy && tableRowsOk && dimensionOk && dimensionUndoOk &&
        timeOk && timeUndoOk && lightOk && lightUndoOk && weightRelativeOk &&
        weightUndoOk && rejectsOk && mismatchOk && mismatchUndoOk && exportOk,
      fixtureOk, humanCopy, tableRowsOk, dimensionOk, dimensionUndoOk,
      timeOk, timeUndoOk, lightOk, lightUndoOk, weightRelativeOk,
      weightUndoOk, rejectsOk, mismatchOk, mismatchUndoOk, exportOk,
      weightText, tableRows: rowCount
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/spawn-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
