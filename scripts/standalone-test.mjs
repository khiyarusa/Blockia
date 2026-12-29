#!/usr/bin/env node
// Stage 43 gate: standalone datapack/resourcepack export plan is exact,
// pinned pack.mcmeta, legal-provenance asset gate blocks stolen texture,
// vanilla-only data included, mod-bound data excluded with Persian warnings,
// overwrite needs confirmation, and UI renders capability + warning labels.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4482;
const exportDir = '/tmp/blockia-standalone-export';
const projectDir = '/tmp/blockia-standalone-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--standalone-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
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
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const demo = await api('/snapshot');
    const demoView = demo.standalone;
    const demoOk =
      demoView.datapackFormat === 129 &&
      demoView.resourcepackFormat === 104 &&
      demoView.capabilities.length >= 10 &&
      demoView.warnings.some((w) => w.code === 'standalone.asset_provenance_blocked' && w.messageFa.includes('Mojang'));
    const view = await api('/standalone/preview');
    const w = (code, needle) =>
      view.warnings.some((x) => x.code === code && x.messageFa.includes(needle));
    const warningsOk =
      w('standalone.recipe_needs_mod', 'firecraft:ember_shard') &&
      w('standalone.tag_needs_mod', 'firecraft:ember_shard') &&
      w('standalone.advancement_needs_mod', 'firecraft:ember_shard') &&
      w('standalone.dimension_portal_mod_only', 'پورتال') &&
      w('standalone.feature_placement_mod_only', 'وصل‌شدن طبیعی') &&
      w('standalone.mod_only_item', 'firecraft:ember_shard') &&
      w('standalone.mod_only_mob', 'firecraft:ember_golem') === false &&
      w('standalone.asset_provenance_blocked', 'Mojang') &&
      w('standalone.lang_needs_resourcepack', 'ریسورس‌پک');
    const capsOk =
      view.capabilities.some((c) => c.id === 'enchantments' && c.supported) &&
      view.capabilities.some((c) => c.id === 'items_blocks' && !c.supported);
    const exportRes = await api('/standalone/export', { dir: exportDir, confirmOverwrite: true });
    const dpMeta = JSON.parse(readFileSync(resolve(exportDir, 'datapack/pack.mcmeta'), 'utf8'));
    const rpMeta = JSON.parse(readFileSync(resolve(exportDir, 'resourcepack/pack.mcmeta'), 'utf8'));
    const keep = (p) => existsSync(resolve(exportDir, p));
    const filesOk =
      dpMeta.pack.min_format === 129 &&
      dpMeta.pack.max_format === 129 &&
      rpMeta.pack.min_format === 104 &&
      rpMeta.pack.max_format === 104 &&
      keep('datapack/data/firecraft/tags/item/vanilla_fuels.json') &&
      keep('datapack/data/firecraft/enchantment/vanilla_touch.json') &&
      keep('datapack/data/firecraft/advancement/vanilla_root.json') &&
      keep('datapack/data/firecraft/dimension/vanilla_realm.json') &&
      keep('datapack/data/firecraft/dimension_type/vanilla_realm_type.json') &&
      keep('datapack/data/firecraft/worldgen/biome/vanilla_grove.json') &&
      keep('datapack/data/firecraft/worldgen/feature/vanilla_ore.json') &&
      keep('datapack/data/firecraft/worldgen/placed_feature/vanilla_ore.json') &&
      keep('datapack/data/firecraft/worldgen/structure/vanilla_ruin.json') &&
      keep('datapack/data/firecraft/structure/vanilla_ruin.nbt') &&
      !keep('datapack/data/firecraft/recipe/ember_block_from_shards.json') &&
      !keep('datapack/data/firecraft/dimension_portal/vanilla_realm.json') &&
      !keep('datapack/data/firecraft/tags/item/ember_supplies.json') &&
      !keep('datapack/data/firecraft/enchantment/mod_tag_touch.json') &&
      !keep('datapack/data/firecraft/advancement/mod_root.json') &&
      !keep('resourcepack/assets/firecraft/textures/block/copied_vanilla.png');
    const provText = readFileSync(resolve(exportDir, 'resourcepack/provenance.json'), 'utf8');
    const rpOk =
      provText.includes('ember_crystal') &&
      provText.includes('standalone_chime') &&
      !provText.includes('copied_vanilla') &&
      keep('resourcepack/assets/firecraft/lang/en_us.json') &&
      keep('resourcepack/assets/firecraft/lang/fa_ir.json') &&
      keep('resourcepack/assets/firecraft/sounds/standalone_chime.ogg') &&
      keep(view.datapackZipName) &&
      keep(view.resourcepackZipName);
    const zipOk =
      readFileSync(resolve(exportDir, view.datapackZipName)).subarray(0, 2).toString() === 'PK' &&
      readFileSync(resolve(exportDir, view.resourcepackZipName)).subarray(0, 2).toString() === 'PK';
    const confirmRes = await api('/standalone/export', { dir: exportDir, confirmOverwrite: false });
    const confirmOk =
      confirmRes.ok === false &&
      confirmRes.messageFa.includes('تأیید') &&
      confirmRes.snapshot.standalone.lastOk === false;
    const exportOk = exportRes.ok === true && exportRes.messageFa.includes('فایل');
    // UI checks with real snapshot data.
    await api('/standalone/preview');
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('standalone'));
    await page.locator('[data-testid="standalone-summary"]').waitFor({ timeout: 8000 });
    const sectionText = await page.locator('[data-testid="standalone-section"]').innerText();
    const summaryText = await page.locator('[data-testid="standalone-summary"]').innerText();
    const capText = await page.locator('[data-testid="standalone-capabilities"]').innerText();
    const warnText = await page.locator('[data-testid="standalone-warning-list"]').innerText();
    const filesText = await page.locator('[data-testid="standalone-files"]').innerText();
    const uiOk =
      sectionText.includes('دیتاپک و ریسورس‌پک تنها') &&
      summaryText.includes('بستهٔ دادهٔ تنها') &&
      capText.includes('فقط با مود') &&
      capText.includes('دیتاپک/ریسورس‌پک') &&
      warnText.includes('Mojang') &&
      warnText.includes('دستور ساخت') &&
      filesText.includes('vanilla_touch.json') &&
      filesText.includes('pack.mcmeta');
    Object.assign(metrics, {
      demoOk,
      warningsOk,
      capsOk,
      filesOk,
      rpOk,
      zipOk,
      confirmOk,
      exportOk,
      uiOk,
      warningCount: view.warnings.length,
      datapackFileCount: view.datapackFiles.length,
      resourcepackFileCount: view.resourcepackFiles.length
    });
    metrics.ok =
      metrics.demoOk && metrics.warningsOk && metrics.capsOk && metrics.filesOk &&
      metrics.rpOk && metrics.zipOk && metrics.confirmOk && metrics.exportOk && metrics.uiOk;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/standalone-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
