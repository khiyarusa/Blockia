#!/usr/bin/env node
// Stage 06 gate: beginner creates a good item with defaults (<1 min path),
// Persian id-collision message at the exact field, edit fields, view toggle.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4374;

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist')],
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
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
  page.on('pageerror', (e) => console.error('pageerror', e.message));
  await page.addInitScript(() => localStorage.setItem('blockia.onboarded', '1'));
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate(() => window.__blockiaApp.openScreen('item'));
  const t0 = Date.now();
  await page.locator('[data-testid="new-item"]').click();
  await page.locator('[data-testid="new-item-fa"]').fill('شمشیر آتشین');
  await page.locator('[data-testid="new-item-en"]').fill('Fire Sword');
  await page.waitForFunction(
    () => (document.querySelector('[data-testid="new-item-id"]')?.value ?? '').trim().length > 0,
    null,
    { timeout: 6000, polling: 80 }
  );
  const suggestedId = await page.locator('[data-testid="new-item-id"]').inputValue();
  await page.locator('[data-testid="create-item-submit"]').click();
  await page.waitForFunction(
    () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => n.kind === 'item'),
    null,
    { timeout: 20000, polling: 100 }
  );
  const createMs = Date.now() - t0;
  const created = await page.evaluate(() => {
    const snap = window.__blockiaApp.getSnapshot();
    const item = Object.values(snap.project.nodes).find((n) => n.kind === 'item');
    return {
      item,
      selected: window.__blockiaApp.getSnapshot().history.at(-1) ?? null,
      errors: snap.validation.errors
    };
  });
  const item = created.item;
  const defaultsOk =
    item &&
    item.id.startsWith('firecraft:') &&
    item.maxStack === 64 &&
    item.rarity === 'common' &&
    item.creativeTab === 'firecraft' &&
    item.nameFa === 'شمشیر آتشین' &&
    item.nameEn === 'Fire Sword';

  // Edit stack size via the form.
  const revBeforeEdit = await page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
  await page.locator('[data-testid="item-stack"]').fill('16');
  await page.locator('[data-testid="item-stack"]').blur();
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    revBeforeEdit,
    { timeout: 5000 }
  );
  const stackAfter = await page.evaluate(
    (uuid) => window.__blockiaApp.getSnapshot().project.nodes[uuid].maxStack,
    item.uuid
  );

  // Toggle glint through the form.
  const revBeforeGlint = await page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
  await page.locator('[data-testid="item-glint"]').click();
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    revBeforeGlint,
    { timeout: 5000 }
  );
  const glintAfter = await page.evaluate(
    (uuid) => window.__blockiaApp.getSnapshot().project.nodes[uuid].glint,
    item.uuid
  );

  // Handheld/inventory style toggle.
  await page.locator('[data-testid="view-handheld"]').click();
  const handheldPressed = await page.locator('[data-testid="view-handheld"]').getAttribute('aria-pressed');
  await page.locator('[data-testid="view-inventory"]').click();
  const inventoryPressed = await page.locator('[data-testid="view-inventory"]').getAttribute('aria-pressed');

  // Id collision: creating another item with the same id must explain in Persian at the field.
  await page.locator('[data-testid="new-item"]').click();
  await page.locator('[data-testid="new-item-fa"]').fill('آیتم دوم');
  await page.waitForTimeout(350);
  await page.waitForFunction(
    () => (document.querySelector('[data-testid="new-item-id"]')?.value ?? '').trim().length > 0,
    null,
    { timeout: 6000, polling: 100 }
  );
  await page.locator('[data-testid="new-item-id"]').fill(item.id);
  await page.waitForFunction(
    (id) => document.querySelector('[data-testid="new-item-id"]')?.value === id,
    item.id,
    { timeout: 8000, polling: 100 }
  );
  await page.waitForTimeout(180);
  await page.locator('[data-testid="create-item-submit"]').click();
  const errLocator = page.locator('[data-testid="item-create-card"] .field-error');
  await errLocator.first().waitFor({ timeout: 5000 });
  const collisionMessage = await errLocator.first().innerText();
  const countAfterCollision = await page.evaluate(
    () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter((n) => n.kind === 'item').length
  );
  const persianCollision =
    collisionMessage.includes('قبلاً') &&
    !collisionMessage.includes('duplicate') &&
    !collisionMessage.toLowerCase().includes('error');
  const rejectedNoExtraItem = countAfterCollision === 1;

  // Reset form and create a second valid item, then wire texture.
  await page.locator('[data-testid="new-item-id"]').fill('firecraft:second_item');
  await page.locator('[data-testid="create-item-submit"]').click();
  await page.waitForFunction(
    () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter((n) => n.kind === 'item').length === 2,
    null,
    { timeout: 5000 }
  );
  const secondCreated = await page.evaluate(
    () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter((n) => n.kind === 'item').length
  );

  // Undo second creation (single undo).
  await page.locator('[data-testid="undo"]').click();
  await page.waitForFunction(
    () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter((n) => n.kind === 'item').length === 1,
    null,
    { timeout: 5000 }
  );

  const result = {
    suggestedId,
    createMs,
    defaultsOk,
    stackAfter,
    glintAfter,
    handheldPressed,
    inventoryPressed,
    collisionMessage,
    persianCollision,
    rejectedNoExtraItem,
    secondCreated,
    undoOk: true
  };
  mkdirSync(resolve(root, 'screenshots'), { recursive: true });
  writeFileSync(resolve(root, 'screenshots/item-metrics.json'), JSON.stringify(result, null, 2) + '\n');
  console.log(JSON.stringify(result, null, 2));
  await browser.close();
  server.kill();
  const ok =
    result.defaultsOk &&
    result.stackAfter === 16 &&
    result.glintAfter === true &&
    result.handheldPressed === 'true' &&
    result.inventoryPressed === 'true' &&
    result.persianCollision &&
    result.rejectedNoExtraItem &&
    result.secondCreated === 2 &&
    result.undoOk &&
    result.createMs < 10000;
  if (!ok) process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
