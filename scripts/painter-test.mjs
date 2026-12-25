#!/usr/bin/env node
// Stage 05 gate: paint stroke -> live 3D preview -> undo round-trip;
// "خوشگلش کن" shading + undo; procedural generator + undo.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4372;
const TEX = '33333333-3333-4333-8333-333333333333';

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
  page.on('pageerror', (e) => console.error('pageerror', e.message));
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate(() => {
    window.__blockiaApp.selectByRegistryId('firecraft:ember_shard');
    window.__blockiaApp.openScreen('painter');
  });
  await page.waitForTimeout(500);

  const original = await page.evaluate((id) => ({
    pixels: window.__blockiaApp.getSnapshot().project.nodes[id].pixels,
    palette: window.__blockiaApp.getSnapshot().project.nodes[id].palette,
    provenance: window.__blockiaApp.getSnapshot().project.nodes[id].provenance,
    revision: window.__blockiaApp.getSnapshot().revision
  }), TEX);

  // Paint a stroke across the pixel canvas.
  const box = await page.locator('[data-testid="paint-canvas"]').boundingBox();
  if (!box) throw new Error('paint canvas has no box');
  const y = box.y + box.height * 0.55;
  await page.mouse.move(box.x + box.width * 0.2, y);
  await page.mouse.down();
  for (let i = 1; i <= 10; i++) {
    await page.mouse.move(box.x + box.width * (0.2 + i * 0.045), y + Math.sin(i) * 3);
    await sleep(8);
  }
  await page.mouse.up();
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    original.revision,
    { timeout: 5000 }
  );
  await page.waitForTimeout(250);
  const afterPaint = await page.evaluate((id) => ({
    pixels: window.__blockiaApp.getSnapshot().project.nodes[id].pixels,
    revision: window.__blockiaApp.getSnapshot().revision,
    historyTop: window.__blockiaApp.getSnapshot().history.at(-1),
    metrics: window.__blockiaPreview.getMetrics()
  }), TEX);
  const paintChanged = afterPaint.pixels.some((v, i) => v !== original.pixels[i]);
  const swapMs = afterPaint.metrics.lastSwapMs;
  const undoOnce = async (expectedRev) => {
    await page.locator('[data-testid="undo"]').click();
    await page.waitForFunction(
      (rev) => window.__blockiaApp.getSnapshot().revision > rev,
      expectedRev,
      { timeout: 5000 }
    );
    await page.waitForTimeout(200);
  };
  await undoOnce(afterPaint.revision);
  const afterUndo = await page.evaluate((id) => ({
    pixels: window.__blockiaApp.getSnapshot().project.nodes[id].pixels,
    revision: window.__blockiaApp.getSnapshot().revision,
    metrics: window.__blockiaPreview.getMetrics()
  }), TEX);
  const undoRoundTrip = afterUndo.pixels.every((v, i) => v === original.pixels[i]);

  // «خوشگلش کن» shading command + undo.
  await page.locator('[data-testid="beautify"]').click();
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    afterUndo.revision,
    { timeout: 5000 }
  );
  await page.waitForTimeout(200);
  const afterShade = await page.evaluate((id) => ({
    pixels: window.__blockiaApp.getSnapshot().project.nodes[id].pixels,
    revision: window.__blockiaApp.getSnapshot().revision,
    historyTop: window.__blockiaApp.getSnapshot().history.at(-1)
  }), TEX);
  const shadeChanged = afterShade.pixels.some((v, i) => v !== original.pixels[i]);
  await undoOnce(afterShade.revision);
  const afterShadeUndo = await page.evaluate(
    (id) => window.__blockiaApp.getSnapshot().project.nodes[id].pixels,
    TEX
  );
  const shadeUndo = afterShadeUndo.every((v, i) => v === original.pixels[i]);

  // Procedural generator through the UI + undo.
  await page.locator('[data-testid="painter-advanced"]').click();
  await page.locator('[data-testid="gen-leaves"]').click();
  await page.locator('[data-testid="generate-texture"]').click();
  await page.waitForFunction(
    (rev) => window.__blockiaApp.getSnapshot().revision > rev,
    afterShade.revision + 1,
    { timeout: 5000 }
  );
  await page.waitForTimeout(250);
  const afterGen = await page.evaluate((id) => ({
    pixels: window.__blockiaApp.getSnapshot().project.nodes[id].pixels,
    provenance: window.__blockiaApp.getSnapshot().project.nodes[id].provenance,
    revision: window.__blockiaApp.getSnapshot().revision
  }), TEX);
  const genChanged = afterGen.pixels.some((v, i) => v !== original.pixels[i]);
  const genProvenance = afterGen.provenance.source.startsWith('procedural:leaves');
  await undoOnce(afterGen.revision);
  const afterGenUndo = await page.evaluate((id) => ({
    pixels: window.__blockiaApp.getSnapshot().project.nodes[id].pixels,
    provenance: window.__blockiaApp.getSnapshot().project.nodes[id].provenance
  }), TEX);
  const genUndo =
    afterGenUndo.pixels.every((v, i) => v === original.pixels[i]) &&
    afterGenUndo.provenance.source === original.provenance.source;

  const result = {
    paintChanged,
    swapMs,
    swapUnder16ms: swapMs < 16,
    undoRoundTrip,
    shadeChanged,
    shadeUndo,
    genChanged,
    genProvenance,
    genUndo,
    historyLabels: [
      afterPaint.historyTop?.labelFa,
      afterShade.historyTop?.labelFa
    ]
  };
  mkdirSync(resolve(root, 'screenshots'), { recursive: true });
  writeFileSync(resolve(root, 'screenshots/painter-metrics.json'), JSON.stringify(result, null, 2) + '\n');
  console.log(JSON.stringify(result, null, 2));
  await browser.close();
  server.kill();
  const ok =
    result.paintChanged &&
    result.swapUnder16ms &&
    result.undoRoundTrip &&
    result.shadeChanged &&
    result.shadeUndo &&
    result.genChanged &&
    result.genProvenance &&
    result.genUndo;
  if (!ok) process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
