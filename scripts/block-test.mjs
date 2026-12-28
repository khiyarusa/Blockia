#!/usr/bin/env node
// Stage 07 gate: block form edits, preview reacts to light/hardness,
// mineable tags follow tool+tier, Persian validation + id collision, undo.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4376;
const BLOCK = '22222222-2222-4222-8222-222222222222';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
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
  const page = await browser.newPage({
    viewport: { width: 1280, height: 800 },
    locale: 'fa-IR',
    reducedMotion: 'reduce'
  });
  page.on('pageerror', (e) => console.error('pageerror', e.message));
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate(() => {
    window.__blockiaApp.selectByRegistryId('firecraft:ember_block');
    window.__blockiaApp.openScreen('block');
  });
  await page.waitForTimeout(800);
  const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
  const waitRev = (r) =>
    page.waitForFunction((old) => window.__blockiaApp.getSnapshot().revision > old, r, {
      timeout: 6000,
      polling: 100
    });

  const visualBefore = await page.evaluate(() => window.__blockiaPreview.getBlockVisual());

  // Hardness change -> preview material reacts.
  let r = await rev();
  await page.locator('[data-testid="block-hardness"]').fill('8');
  await page.locator('[data-testid="block-hardness"]').blur();
  await waitRev(r);
  await page.waitForTimeout(200);
  const afterHardness = await page.evaluate((id) => ({
    node: window.__blockiaApp.getSnapshot().project.nodes[id],
    visual: window.__blockiaPreview.getBlockVisual(),
    revision: window.__blockiaApp.getSnapshot().revision
  }), BLOCK);

  // Light change -> emissive + point light react.
  r = afterHardness.revision;
  await page.locator('[data-testid="block-light"]').evaluate((el) => {
    el.value = '15';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await waitRev(r);
  await page.waitForTimeout(250);
  const afterLight = await page.evaluate((id) => ({
    node: window.__blockiaApp.getSnapshot().project.nodes[id],
    visual: window.__blockiaPreview.getBlockVisual(),
    revision: window.__blockiaApp.getSnapshot().revision,
    stageChip: document.querySelector('.stage-chip')?.textContent ?? ''
  }), BLOCK);

  // Tool + tier -> effective tags and UI chips.
  r = afterLight.revision;
  await page.locator('[data-testid="block-tool"]').selectOption('axe');
  await waitRev(r);
  r = await rev();
  await page.locator('[data-testid="block-tier"]').selectOption('diamond');
  await waitRev(r);
  await page.waitForTimeout(150);
  const afterTool = await page.evaluate((id) => ({
    tags: window.__blockiaApp.getSnapshot().blockTags[id],
    tagsDom: [...document.querySelectorAll('.tag-pill')].map((el) => el.textContent?.trim()),
    tool: window.__blockiaApp.getSnapshot().project.nodes[id].tool,
    tier: window.__blockiaApp.getSnapshot().project.nodes[id].toolTier,
    revision: window.__blockiaApp.getSnapshot().revision
  }), BLOCK);

  // Out-of-range hardness shows a human Persian error at the field, IR unchanged.
  r = afterTool.revision;
  await page.locator('[data-testid="block-hardness"]').fill('200');
  await page.locator('[data-testid="block-hardness"]').blur();
  await page.locator('.field-error').first().waitFor({ timeout: 5000 });
  const validationError = await page.locator('.field-error').first().innerText();
  const hardnessAfterInvalid = await page.evaluate(
    (id) => window.__blockiaApp.getSnapshot().project.nodes[id].hardness,
    BLOCK
  );
  const persianRangeError =
    validationError.includes('سختی') &&
    validationError.includes('۰ تا ۱۰۰') &&
    hardnessAfterInvalid === 8;

  // Undo one step restores tier stone/iron before? undo tier -> iron.
  await page.locator('[data-testid="undo"]').click();
  await page.waitForFunction(
    (old) => window.__blockiaApp.getSnapshot().revision > old,
    r,
    { timeout: 5000, polling: 100 }
  );
  const tierAfterUndo = await page.evaluate(
    (id) => window.__blockiaApp.getSnapshot().project.nodes[id].toolTier,
    BLOCK
  );

  // Id collision in create form explained in Persian.
  await page.locator('[data-testid="new-block"]').click();
  await page.locator('[data-testid="block-create-card"]').waitFor({ timeout: 8000 });
  await page.locator('[data-testid="new-block-fa"]').fill('بلوک دوم');
  await page.waitForFunction(
    () => {
      const el = document.querySelector('[data-testid="new-block-id"]');
      return Boolean(el && el.value && el.value !== 'firecraft:ember_block');
    },
    null,
    { timeout: 8000, polling: 50 }
  );
  await page.locator('[data-testid="new-block-id"]').fill('firecraft:ember_block');
  await page.waitForFunction(
    () => document.querySelector('[data-testid="new-block-id"]')?.value === 'firecraft:ember_block',
    null,
    { timeout: 10000, polling: 50 }
  );
  await page.waitForTimeout(120);
  await page.locator('[data-testid="create-block-submit"]').click();
  const err = page.locator('[data-testid="block-create-card"] .field-error').first();
  await err.waitFor({ timeout: 5000 });
  const collisionMessage = await err.innerText();
  const blockCount = await page.evaluate(
    () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter((n) => n.kind === 'block').length
  );

  const result = {
    hardness: afterHardness.node.hardness,
    roughnessBefore: visualBefore.roughness,
    roughnessAfter: afterHardness.visual.roughness,
    previewReactsToHardness:
      afterHardness.visual.roughness < visualBefore.roughness &&
      afterHardness.visual.metalness > visualBefore.metalness,
    light: afterLight.node.light,
    emissiveAfter: afterLight.visual.emissiveIntensity,
    lightIntensityBefore: visualBefore.lightIntensity,
    lightIntensityAfter: afterLight.visual.lightIntensity,
    previewReactsToLight:
      afterLight.visual.emissiveIntensity > 0 &&
      afterLight.visual.lightIntensity > visualBefore.lightIntensity,
    stageChipShowsLight: /(نور|۱۵)/.test(afterLight.stageChip),
    tool: afterTool.tool,
    tier: afterTool.tier,
    tags: afterTool.tags,
    tagsDom: afterTool.tagsDom,
    mineableTagsCorrect:
      afterTool.tags.includes('mineable/axe') &&
      !afterTool.tags.includes('mineable/pickaxe') &&
      afterTool.tags.includes('needs_diamond_tool'),
    validationError,
    persianRangeError,
    tierAfterUndo,
    undoOk: tierAfterUndo === 'iron',
    collisionMessage,
    persianCollision: collisionMessage.includes('قبلاً') && !collisionMessage.includes('duplicate'),
    rejectedNoExtraBlock: blockCount === 1
  };
  mkdirSync(resolve(root, 'screenshots'), { recursive: true });
  writeFileSync(resolve(root, 'screenshots/block-metrics.json'), JSON.stringify(result, null, 2) + '\n');
  console.log(JSON.stringify(result, null, 2));
  await browser.close();
  server.kill();
  const ok =
    result.hardness === 8 &&
    result.previewReactsToHardness &&
    result.light === 15 &&
    result.previewReactsToLight &&
    result.mineableTagsCorrect &&
    result.persianRangeError &&
    result.undoOk &&
    result.persianCollision &&
    result.rejectedNoExtraBlock;
  if (!ok) process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
