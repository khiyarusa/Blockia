#!/usr/bin/env node
// Stage 14 gate: one-click 9-variant block family, schema-valid blockstates /
// models / loot / tags, per-variant undo, Persian errors, UI family browser.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4388;
const exportDir = '/tmp/blockia-family-test-export';
const BASE_UUID = '22222222-2222-4222-8222-222222222222';
const SUFFIXES = [
  ['stairs', 'stair'],
  ['slab', 'slab'],
  ['wall', 'wall'],
  ['fence', 'fence'],
  ['fence_gate', 'fence_gate'],
  ['door', 'door'],
  ['trapdoor', 'trapdoor'],
  ['button', 'button'],
  ['pressure_plate', 'pressure_plate']
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo'],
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

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_block');
      window.__blockiaApp.openScreen('block');
    });
    await page.locator('[data-testid="family-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(300);
    const sectionText = await page.locator('[data-testid="family-section"]').innerText();
    const humanCopy =
      sectionText.includes('خانوادهٔ کامل بلوک') &&
      sectionText.includes('۹ تکه') &&
      sectionText.includes('پله') &&
      sectionText.includes('نیم‌بلوک') &&
      sectionText.includes('صفحهٔ فشار') &&
      sectionText.includes('خانوادهٔ ۹ تکه‌ای بساز');
    const chipsBefore = await page.locator('[data-testid^="family-variant-"]').count();

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, {
        timeout: 6000,
        polling: 80
      });

    // One click creates all nine variants in one undoable transaction.
    let before = await rev();
    await page.locator('[data-testid="block-family-generate"]').click();
    await waitRev(before);
    await page.waitForTimeout(250);
    let snap = await snapshot();
    const variants = Object.values(snap.project.nodes).filter(
      (n) => n.kind === 'block' && SUFFIXES.some(([s]) => n.id === `firecraft:ember_block_${s}`)
    );
    const shapesOk =
      variants.length === 9 &&
      SUFFIXES.every(([s, shape]) =>
        variants.some((v) => v.id === `firecraft:ember_block_${s}` && v.shape === shape)
      );
    const inheritedOk = variants.every(
      (v) =>
        v.hardness === 3.5 &&
        v.tool === 'pickaxe' &&
        v.toolTier === 'iron' &&
        v.textureRef === '33333333-3333-4333-8333-333333333333' &&
        v.nameFa.length > 0 &&
        v.nameEn.length > 0
    );
    const propsOk =
      variants.find((v) => v.id.endsWith('_stairs')).blockstateProps.half === 'bottom' &&
      variants.find((v) => v.id.endsWith('_slab')).blockstateProps.type === 'bottom' &&
      variants.find((v) => v.id.endsWith('_door')).blockstateProps.hinge === 'left' &&
      variants.find((v) => v.id.endsWith('_button')).blockstateProps.powered === 'false';
    const tagsOk = variants.every((v) => {
      const tags = snap.blockTags[v.uuid] ?? [];
      return tags.includes('mineable/pickaxe') && tags.includes('needs_iron_tool');
    });
    const cleanValidation = snap.validation.errors.length === 0;
    const chipsAfter = await page.locator('[data-testid^="family-variant-"]').count();
    const buttonText = await page.locator('[data-testid="block-family-generate"]').innerText();
    const uiAfter = chipsAfter === 9 && buttonText.includes('هر ۹ تکه ساخته شده');

    // Export the family and verify real files on disk are schema-valid JSON.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const filesOk =
      exported.ok &&
      SUFFIXES.every(([suffix]) => {
        const path = `firecraft:ember_block_${suffix}`.split(':')[1];
        const bs = resolve(exportDir, `src/main/resources/assets/firecraft/blockstates/${path}.json`);
        const loot = resolve(exportDir, `src/main/resources/data/firecraft/loot_table/blocks/${path}.json`);
        const itemModel = resolve(exportDir, `src/main/resources/assets/firecraft/models/item/${path}.json`);
        if (!existsSync(bs) || !existsSync(loot) || !existsSync(itemModel)) return false;
        const bsJson = JSON.parse(readFileSync(bs, 'utf8'));
        const lootJson = JSON.parse(readFileSync(loot, 'utf8'));
        return (
          (bsJson.variants || bsJson.multipart) &&
          lootJson.pools?.[0]?.entries?.[0]?.name === `firecraft:ember_block_${suffix}` &&
          JSON.parse(readFileSync(itemModel, 'utf8')).parent === `firecraft:block/${path}`
        );
      });
    const tagsFile = resolve(exportDir, 'src/main/resources/data/minecraft/tags/block/mineable/pickaxe.json');
    const tagsDisk = existsSync(tagsFile) ? JSON.parse(readFileSync(tagsFile, 'utf8')).values : [];
    const tagsDiskOk = SUFFIXES.every(([s]) => tagsDisk.includes(`firecraft:ember_block_${s}`));
    const javaStairs = readFileSync(
      resolve(exportDir, 'src/main/java/com/blockia/firecraft/block/EmberBlockStairs.java'),
      'utf8'
    );
    const javaDoor = readFileSync(
      resolve(exportDir, 'src/main/java/com/blockia/firecraft/block/EmberBlockDoor.java'),
      'utf8'
    );
    const javaOk =
      javaStairs.includes('extends StairBlock') &&
      javaStairs.includes('ModBlocks.EMBER_BLOCK.defaultBlockState()') &&
      javaDoor.includes('extends DoorBlock');
    // Loot/tags for each variant are the right self-drop table; tags carry tier.
    const needsTier = JSON.parse(
      readFileSync(
        resolve(exportDir, 'src/main/resources/data/minecraft/tags/block/needs_iron_tool.json'),
        'utf8'
      )
    ).values;
    const tierOk = SUFFIXES.every(([s]) => needsTier.includes(`firecraft:ember_block_${s}`));

    // Duplicate family is refused with Persian collision message.
    const dup = await cmd({ cmd: 'GenerateBlockFamily', baseUuid: BASE_UUID, variants: null });
    const dupRejected =
      !dup.ok && dup.error?.field === 'id' && dup.error.messageFa.includes('قبلاً');

    // Single undo removes the whole 9-block family, redo restores it.
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    snap = await snapshot();
    const undoOk = !Object.values(snap.project.nodes).some(
      (n) => n.kind === 'block' && n.id.startsWith('firecraft:ember_block_')
    );
    before = await rev();
    await page.locator('[data-testid="redo"]').click();
    await waitRev(before);
    snap = await snapshot();
    const redoOk = Object.values(snap.project.nodes).filter(
      (n) => n.kind === 'block' && n.id.startsWith('firecraft:ember_block_')
    ).length === 9;

    const ok =
      humanCopy &&
      chipsBefore === 0 &&
      shapesOk &&
      inheritedOk &&
      propsOk &&
      tagsOk &&
      cleanValidation &&
      uiAfter &&
      filesOk &&
      tagsDiskOk &&
      javaOk &&
      tierOk &&
      dupRejected &&
      undoOk &&
      redoOk;
    const metrics = {
      ok,
      humanCopy,
      chipsBefore,
      shapesOk,
      inheritedOk,
      propsOk,
      tagsOk,
      cleanValidation,
      chipsAfter,
      uiAfter,
      filesOk,
      tagsDiskOk,
      javaOk,
      tierOk,
      dupRejected,
      undoOk,
      redoOk,
      bbmodelRoundTrip: 'unit test fixture sample.bbmodel (Rust cargo test bbmodel::tests)'
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/family-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!ok) process.exitCode = 1;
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
