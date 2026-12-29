#!/usr/bin/env node
// Stage 46 gate: loader target interface + capability matrix, Fabric golden
// output byte-identical, NeoForge gated/unsupported kinds labelled in UI.
import { spawn } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, rmSync, statSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve, join, relative } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4488;
const exportDir = '/tmp/blockia-target-export';
const projectDir = '/tmp/blockia-target-project';

function walk(dir) {
  const out = [];
  for (const entry of readdirSync(dir)) {
    const p = join(dir, entry);
    if (statSync(p).isDirectory()) out.push(...walk(p));
    else out.push(p);
  }
  return out;
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + log);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const snap = await api('/snapshot');
    const m = snap.targetMatrix;
    const expectedKinds = [
      'item', 'block', 'texture', 'recipe', 'lang_entry', 'food_profile', 'tool_profile',
      'armor_set', 'model', 'loot_table', 'tag_set', 'creative_tab', 'mob', 'biome', 'feature',
      'structure', 'enchantment', 'effect', 'particle', 'sound', 'gui_screen', 'machine',
      'redstone', 'profession', 'crop', 'fluid', 'command', 'advancement', 'dimension',
      'config_key', 'direct_java'
    ];
    const matrixOk =
      m.activeLoader === 'fabric' && m.neoforgeGatePassed === false &&
      m.minecraft === '26.4.1' && m.fabricLoader === '0.20.1' &&
      m.fabricApi === '0.170.1+26.4.1' && m.java === 25 &&
      m.rows.length === expectedKinds.length &&
      expectedKinds.every((kind) => m.rows.some((r) => r.kind === kind)) &&
      m.rows.every((r) => r.fabricSupported === true && r.neoforgeSupported === false &&
        r.neoforgeStatusFa.includes('به‌زودی') && (r.unsupportedNoteFa ?? '').includes('NeoForge')) &&
      m.unsupportedNeoforgeKinds.length === expectedKinds.length &&
      m.rows.some((r) => r.sharedData) && m.rows.some((r) => r.sharedAssets) &&
      m.rows.some((r) => r.loaderJava) &&
      m.neoforgeGateNoteFa.includes('پاریتی');
    const blockRow = m.rows.find((r) => r.kind === 'block');
    const textureRow = m.rows.find((r) => r.kind === 'texture');
    const separationOk =
      blockRow.sharedData && blockRow.sharedAssets && blockRow.loaderJava &&
      textureRow.sharedAssets && !textureRow.loaderJava;

    // Fabric golden project output byte-identical to committed golden/slice-mod.
    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const goldenDir = resolve(root, 'golden/slice-mod');
    const goldenFiles = walk(goldenDir).map((p) => relative(goldenDir, p));
    let goldenDiff = [];
    for (const rel of goldenFiles) {
      const actualPath = resolve(exportDir, rel);
      if (!existsSync(actualPath)) {
        goldenDiff.push(`missing:${rel}`);
        continue;
      }
      const a = readFileSync(actualPath);
      const g = readFileSync(resolve(goldenDir, rel));
      if (!a.equals(g)) goldenDiff.push(`diff:${rel}`);
    }
    const fabricGoldenOk = exp.ok === true && goldenFiles.length > 20 && goldenDiff.length === 0;
    const exportedFiles = walk(exportDir).map((p) => relative(exportDir, p).toLowerCase());
    // No NeoForge metadata may appear in the Fabric export.
    const noNeoForgeMetaOk = !exportedFiles.some((f) => f.includes('neoforge.mods.toml') || f.includes('neoforge'));
    const gateOk = m.neoforgeGatePassed === false && noNeoForgeMetaOk;

    // UI labels unsupported kinds + pending NeoForge.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('loaders'));
    await page.locator('[data-testid="target-section"]').waitFor({ timeout: 6000 });
    const sectionText = await page.locator('[data-testid="target-section"]').innerText();
    const neoforgeDisabled = await page.locator('[data-testid="loader-neoforge"]').isDisabled();
    const rowCount = await page.locator('[data-testid^="loader-row-"]').count();
    const itemRow = page.locator('[data-testid="loader-row-item"]');
    const itemNeoforge = await itemRow.getAttribute('data-neoforge');
    const itemNote = await page.locator('[data-testid="loader-unsupported-item"]').innerText();
    const unsupportedCount = await page.locator('[data-testid="loader-unsupported-list"] .chip-unsupported').count();
    await page.evaluate(() => window.__blockiaApp.openScreen('export'));
    await page.locator('[data-testid="export-neoforge-pending"]').waitFor({ timeout: 6000 });
    const exportPending = await page.locator('[data-testid="export-neoforge-pending"]').innerText();
    const uiOk =
      sectionText.includes('سازگاری لودرها و ماتریس قابلیت') &&
      sectionText.includes('Fabric') && sectionText.includes('NeoForge') &&
      sectionText.includes('هنوز روی NeoForge پشتیبانی نمی‌شن') &&
      sectionText.includes('به‌زودی') &&
      neoforgeDisabled && rowCount === expectedKinds.length && itemNeoforge === 'false' &&
      itemNote.includes('NeoForge') && unsupportedCount === expectedKinds.length &&
      exportPending.includes('به‌زودی');
    Object.assign(metrics, {
      matrixOk, separationOk, fabricGoldenOk, gateOk, uiOk,
      goldenFileCount: goldenFiles.length,
      goldenDiff,
      rowCount,
      unsupportedCount,
      exportPending
    });
    metrics.ok = Object.entries(metrics).filter(([k]) => !['ok', 'goldenDiff', 'goldenFileCount', 'rowCount', 'unsupportedCount', 'exportPending'].includes(k)).every(([, v]) => v === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/target-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
