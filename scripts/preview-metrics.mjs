#!/usr/bin/env node
// Stage 04 metrics: preview fps (adaptive quality), camera flight API,
// focus_object, and paint-stroke texture swap latency (<16 ms budget).
import { spawn } from 'node:child_process';
import { writeFileSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4360;

async function pump(page, ms) {
  // Headless SwiftShader only draws when the compositor asks for a frame, so
  // drive frames with tiny screenshots during timed APIs.
  const end = Date.now() + ms;
  while (Date.now() < end) {
    await page.screenshot({ type: 'jpeg', quality: 20, path: undefined });
    await sleep(40);
  }
}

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
    args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows']
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
  page.on('pageerror', (e) => console.error('pageerror', e.message));
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_block'));
  await pump(page, 1600);
  const metricsAfterWarmup = await page.evaluate(() => window.__blockiaPreview.getMetrics());
  const sceneStats = await page.evaluate(() => window.__blockiaPreview.getSceneStats());

  const cameraBefore = await page.evaluate(() => window.__blockiaPreview.getCamera());
  await page.evaluate(() => window.__blockiaPreview.flightTo('top'));
  await pump(page, 1400);
  const cameraTop = await page.evaluate(() => window.__blockiaPreview.getCamera());
  await page.evaluate(() => window.__blockiaPreview.focus_object('11111111-1111-4111-8111-111111111111'));
  // Headless SwiftShader can drop to ~2-3 fps, so a fixed wait is not enough
  // for the focus flight/damping to visibly change the camera. Poll until the
  // camera has materially moved (any axis) with a generous timeout.
  let cameraFocus = await page.evaluate(() => window.__blockiaPreview.getCamera());
  let focusMoved = false;
  const focusDeadline = Date.now() + 10000;
  while (Date.now() < focusDeadline) {
    await pump(page, 250);
    cameraFocus = await page.evaluate(() => window.__blockiaPreview.getCamera());
    const delta = Math.max(
      Math.abs(cameraFocus.dist - cameraTop.dist),
      Math.abs(cameraFocus.polar - cameraTop.polar),
      Math.abs(cameraFocus.az - cameraTop.az)
    );
    if (delta > 0.2) {
      focusMoved = true;
      break;
    }
  }

  // Paint a stroke through the Command Bus and measure texture swap latency in the renderer.
  const before = await page.evaluate(() => window.__blockiaPreview.getMetrics());
  const res = await page.evaluate(async () => {
    const t0 = performance.now();
    const r = await fetch('/api/command', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        command: {
          cmd: 'PaintTexturePixels',
          uuid: '33333333-3333-4333-8333-333333333333',
          pixels: Array.from({ length: 16 }, (_, i) => ({ x: i, y: 8, rgba: [255, 230, 160, 255] }))
        },
        actor: 'user',
        labels: null
      })
    });
    const json = await r.json();
    return { ok: json.ok, revision: json.snapshot?.revision, t0 };
  });
  // Command response updates the store through the page's normal fetch path only if we call runCommand;
  // use the exposed app API so state updates exactly like a UI stroke.
  await page.evaluate(async () => {
    await window.__blockiaApp.run({
      cmd: 'PaintTexturePixels',
      uuid: '33333333-3333-4333-8333-333333333333',
      pixels: Array.from({ length: 16 }, (_, i) => ({ x: i, y: 9, rgba: [255, 235, 180, 255] }))
    });
  });
  await pump(page, 160);
  const afterStroke = await page.evaluate(() => window.__blockiaPreview.getMetrics());

  const result = {
    headlessRenderer: await page.evaluate(() => {
      const gl = document.createElement('canvas').getContext('webgl2');
      if (!gl) return 'no-webgl2';
      const ext = gl.getExtension('WEBGL_debug_renderer_info');
      return ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : 'unknown';
    }),
    fpsWarmup: metricsAfterWarmup.fps,
    fpsSamples: metricsAfterWarmup.samples,
    sceneStats,
    qualityScale: metricsAfterWarmup.qualityScale,
    actualPixelRatio: metricsAfterWarmup.actualPixelRatio,
    textureSwapMs: afterStroke.lastSwapMs,
    textureSwapBeforeMs: before.lastSwapMs,
    cameraBefore,
    cameraTop,
    cameraFocus,
    cameraFlightMoved: Math.abs(cameraTop.polar - cameraBefore.polar) > 0.1,
    focusMoved,
    focusDelta: Math.max(
      Math.abs(cameraFocus.dist - cameraTop.dist),
      Math.abs(cameraFocus.polar - cameraTop.polar),
      Math.abs(cameraFocus.az - cameraTop.az)
    ),
    strokeOk: !!res.ok,
    textureSwapOk: afterStroke.lastSwapMs < 16
  };
  mkdirSync(resolve(root, 'screenshots'), { recursive: true });
  writeFileSync(resolve(root, 'screenshots/preview-metrics.json'), JSON.stringify(result, null, 2) + '\n');
  console.log(JSON.stringify(result, null, 2));
  await browser.close();
  server.kill();
  if (!result.cameraFlightMoved || !result.focusMoved || !result.textureSwapOk) process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
