#!/usr/bin/env node
// Stage 08 gate: drag items in the 3x3 recipe grid, create/undo recipes,
// shaped/shapeless JSON codegen, export diff preview + confirm overwrite.
import { spawn } from 'node:child_process';
import { mkdirSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4378;
const exportDir = '/tmp/blockia-recipe-export-test';
const RECIPE = 'firecraft:ember_block_from_shards';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--project-dir', '/tmp/blockia-recipe-project'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  for (let i = 0; i < 50; i++) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) break;
    } catch {}
    await sleep(100);
  }
  const browser = await chromium.launch({
    args: [
      '--use-gl=angle',
      '--use-angle=swiftshader',
      '--enable-webgl',
      '--ignore-gpu-blocklist',
      '--disable-background-timer-throttling',
      '--disable-renderer-backgrounding',
      '--disable-backgrounding-occluded-windows'
    ]
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
  page.on('pageerror', (e) => console.error('pageerror', e.message));
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate((id) => {
    window.__blockiaApp.selectByRegistryId(id);
    window.__blockiaApp.openScreen('recipe');
  }, RECIPE);
  await page.waitForSelector('[data-testid="recipe-grid"]');

  const snap = () => page.evaluate(() => window.__blockiaApp.getSnapshot());
  const dragTo = async (sourceSel, targetSel) => {
    await page.evaluate(
      ([s, t]) => {
        const dt = new DataTransfer();
        const src = document.querySelector(s);
        const dst = document.querySelector(t);
        src.dispatchEvent(new DragEvent('dragstart', { bubbles: true, cancelable: true, dataTransfer: dt }));
        dst.dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: dt }));
        dst.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: dt }));
        src.dispatchEvent(new DragEvent('dragend', { bubbles: true, cancelable: true, dataTransfer: dt }));
      },
      [sourceSel, targetSel]
    );
  };
  const recipeUuid = await page.evaluate((id) => {
    const nodes = window.__blockiaApp.getSnapshot().project.nodes;
    return Object.values(nodes).find((n) => n.kind === 'recipe' && n.id === id)?.uuid ?? null;
  }, RECIPE);
  const before = await snap();
  const beforeGrid = before.project.nodes[recipeUuid].grid;

  // Drag item from palette into empty cell (col 2,row 2).
  const rev0 = before.revision;
  const itemUuid = Object.values(before.project.nodes).find((n) => n.kind === 'item').uuid;
  await dragTo('[data-testid="palette-item-ember_shard"]', '[data-testid="recipe-cell-2-2"]');
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    rev0,
    { timeout: 6000, polling: 100 }
  );
  await page.waitForTimeout(150);
  const afterDrag = await snap();
  const gridAfterDrag = afterDrag.project.nodes[recipeUuid].grid;
  const dropOk = gridAfterDrag[8] === itemUuid && beforeGrid[8] === null;

  // Drag occupied cell (0,0) onto empty cell (2,0) -> moves via one transaction.
  const rev1 = afterDrag.revision;
  await dragTo('[data-testid="recipe-cell-0-0"]', '[data-testid="recipe-cell-2-0"]');
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    rev1,
    { timeout: 6000, polling: 100 }
  );
  const afterSwap = await snap();
  const swapGrid = afterSwap.project.nodes[recipeUuid].grid;
  const swapOk = swapGrid[0] === null && swapGrid[2] === itemUuid && swapGrid[8] === itemUuid;

  // Clear a cell via its x button.
  const rev2 = afterSwap.revision;
  await page.locator('[data-testid="recipe-cell-2-2"]').hover();
  await page.locator('[data-testid="recipe-clear-2-2"]').click();
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    rev2,
    { timeout: 6000, polling: 100 }
  );
  const clearGrid = (await snap()).project.nodes[recipeUuid].grid;
  const clearOk = clearGrid[8] === null;

  // Create a new shaped recipe through the UI, then undo it as one step.
  await page.locator('[data-testid="new-recipe"]').click();
  await page.locator('[data-testid="new-recipe-shaped"]').click();
  const newId = await page.locator('[data-testid="new-recipe-id"]').inputValue();
  const countBeforeCreate = Object.values((await snap()).project.nodes).filter((n) => n.kind === 'recipe').length;
  await page.locator('[data-testid="create-recipe-submit"]').click();
  await page.waitForFunction(
    (n) => Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter((x) => x.kind === 'recipe').length === n + 1,
    countBeforeCreate,
    { timeout: 6000 }
  );
  const created = Object.values((await snap()).project.nodes).find((n) => n.kind === 'recipe' && n.id === newId);
  const createOk = !!created && created.recipeType === 'shaped' && created.grid.length === 9;
  await page.locator('[data-testid="undo"]').click();
  await page.waitForFunction(
    (n) => Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter((x) => x.kind === 'recipe').length === n,
    countBeforeCreate,
    { timeout: 6000 }
  );
  const undoOk = !Object.values((await snap()).project.nodes).some((n) => n.kind === 'recipe' && n.id === newId);

  // Shapeless JSON codegen via direct API transaction on a fresh recipe.
  await page.evaluate(async () => {
    await fetch('/api/demo/load', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' });
  });
  await page.reload({ waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

  const fresh = await snap();
  const itemU = Object.values(fresh.project.nodes).find((n) => n.kind === 'item').uuid;
  const blockU = Object.values(fresh.project.nodes).find((n) => n.kind === 'block').uuid;
  const createShapeless = await fetch(`http://127.0.0.1:${port}/api/transaction`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      commands: [
        {
          cmd: 'CreateRecipe',
          id: 'firecraft:ember_shard_from_block',
          result: itemU,
          resultCount: 4,
          recipeType: 'shapeless'
        }
      ],
      actor: 'user',
      labels: null
    })
  }).then((r) => r.json());
  const shaUuid = createShapeless.snapshot.project.nodes
    ? Object.values(createShapeless.snapshot.project.nodes).find(
        (n) => n.kind === 'recipe' && n.id === 'firecraft:ember_shard_from_block'
      )?.uuid
    : null;
  await fetch(`http://127.0.0.1:${port}/api/command`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      command: { cmd: 'SetRecipeCell', uuid: shaUuid, x: 0, y: 0, value: itemU },
      actor: 'user',
      labels: null
    })
  });
  await fetch(`http://127.0.0.1:${port}/api/command`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      command: { cmd: 'SetRecipeCell', uuid: shaUuid, x: 2, y: 1, value: itemU },
      actor: 'user',
      labels: null
    })
  });

  // Export preview + write to temp folder (no Gradle in this visual gate).
  const preview1 = await fetch(`http://127.0.0.1:${port}/api/export/preview`).then((r) => r.json());
  const export1 = await fetch(`http://127.0.0.1:${port}/api/export`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ dir: exportDir, build: false, confirmOverwrite: false })
  }).then((r) => r.json());
  if (!export1.ok) { console.log('export1 failed:', JSON.stringify(export1)); console.log('serverLog', serverLog); }
  const shapedPath = resolve(exportDir, 'src/main/resources/data/firecraft/recipe/ember_block_from_shards.json');
  const shapelessPath = resolve(exportDir, 'src/main/resources/data/firecraft/recipe/ember_shard_from_block.json');
  const shaped = existsSync(shapedPath) ? JSON.parse(readFileSync(shapedPath, 'utf8')) : null;
  const shapeless = existsSync(shapelessPath) ? JSON.parse(readFileSync(shapelessPath, 'utf8')) : null;
  const codegenOk =
    export1.ok &&
    shaped?.type === 'minecraft:crafting_shaped' &&
    JSON.stringify(shaped.pattern) === JSON.stringify(['AA', 'AA']) &&
    shaped.result.id === 'firecraft:ember_block' &&
    shapeless?.type === 'minecraft:crafting_shapeless' &&
    shapeless.ingredients.length === 2 &&
    shapeless.result.id === 'firecraft:ember_shard' &&
    shapeless.result.count === 4;
  const javaExists = existsSync(resolve(exportDir, 'src/main/java/com/blockia/firecraft/FirecraftMod.java'));
  const pinsOk =
    readFileSync(resolve(exportDir, 'gradle.properties'), 'utf8').includes('loom_version=1.20.2') &&
    readFileSync(resolve(exportDir, 'build.gradle'), 'utf8').includes('net.fabricmc.fabric-lo') &&
    !readFileSync(resolve(exportDir, 'build.gradle'), 'utf8').includes('-remap');

  // Change project -> preview shows diff -> overwrite requires confirmation -> confirm updates.
  await fetch(`http://127.0.0.1:${port}/api/demo/load`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' });
  await fetch(`http://127.0.0.1:${port}/api/command`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      command: { cmd: 'SetItemField', uuid: '11111111-1111-4111-8111-111111111111', update: { field: 'nameEn', value: 'Ember Shard Prime' } },
      actor: 'user',
      labels: null
    })
  });
  const preview2 = await fetch(`http://127.0.0.1:${port}/api/export/preview`).then((r) => r.json());
  const needsConfirm = preview2.summaryFa.includes('عوض') && preview2.files.some((f) => f.statusFa === 'عوض شد');
  const export2 = await fetch(`http://127.0.0.1:${port}/api/export`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ dir: exportDir, build: false, confirmOverwrite: false })
  }).then((r) => r.json());
  const confirmShown = !export2.ok && export2.snapshot.export.pendingDiff.length > 0 && export2.messageFa.includes('تأیید');
  const export3 = await fetch(`http://127.0.0.1:${port}/api/export`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ dir: exportDir, build: false, confirmOverwrite: true })
  }).then((r) => r.json());
  const langUpdated = readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/lang/en_us.json'), 'utf8').includes('Ember Shard Prime');

  const result = {
    dropOk,
    swapOk,
    clearOk,
    createOk,
    undoOk,
    previewSummaryFa: preview1.summaryFa,
    exportWritten: export1.ok,
    codegenOk,
    javaExists,
    pinsOk,
    preview2SummaryFa: preview2.summaryFa,
    needsConfirm,
    confirmShown,
    confirmApplied: export3.ok,
    langUpdated
  };
  mkdirSync(resolve(root, 'screenshots'), { recursive: true });
  writeFileSync(resolve(root, 'screenshots/recipe-export-metrics.json'), JSON.stringify(result, null, 2) + '\n');
  console.log(JSON.stringify(result, null, 2));
  await browser.close();
  server.kill();
  const ok =
    result.dropOk &&
    result.swapOk &&
    result.clearOk &&
    result.createOk &&
    result.undoOk &&
    result.exportWritten &&
    result.codegenOk &&
    result.javaExists &&
    result.pinsOk &&
    result.needsConfirm &&
    result.confirmShown &&
    result.confirmApplied &&
    result.langUpdated;
  if (!ok) {
    console.error('server log:', serverLog);
    process.exit(1);
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
