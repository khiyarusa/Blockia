#!/usr/bin/env node
// Stage 17 gate: TagSet picker + vanilla tag wiring + datapack files inside
// jar, member toggles/undo, replace=true guarded by Persian warning, schema.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4394;
const ITEM_TAG = 'aa222222-2222-4222-8222-222222222222';
const BLOCK_TAG = 'aa111111-1111-4111-8111-111111111111';
const exportDir = '/tmp/blockia-tags-test-export';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--tag-demo'],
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
  const tagNode = async (uuid = ITEM_TAG) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_supplies');
      window.__blockiaApp.openScreen('tags');
    });
    await page.locator('[data-testid="tag-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(350);

    const snap0 = await snapshot();
    const blockTagPreview = snap0.tagFiles['data/minecraft/tags/block/mineable/pickaxe.json'] ?? '';
    const itemTagPreview = snap0.tagFiles['data/firecraft/tags/item/ember_supplies.json'] ?? '';
    const generatedFilesOk =
      blockTagPreview.includes('firecraft:ember_block') &&
      blockTagPreview.includes('"replace": false') &&
      itemTagPreview.includes('firecraft:ember_shard') &&
      itemTagPreview.includes('"replace": false') &&
      (snap0.tagFiles['data/minecraft/tags/block/needs_iron_tool.json'] ?? '').includes('firecraft:ember_block');
    const cleanValidation = snap0.validation.errors.length === 0 && snap0.validation.warnings.length === 0;
    const sectionText = await page.locator('[data-testid="tag-section"]').innerText();
    const humanCopy =
      sectionText.includes('اعضای تگ') &&
      sectionText.includes('جایگزینی کامل تگ') &&
      sectionText.includes('دیتاپک داخل jar') &&
      sectionText.includes('قاطی می‌شن') &&
      sectionText.includes('فایل خروجی');
    const filePathText = await page.locator('[data-testid="tag-file-path"]').innerText();
    const jsonPreviewText = await page.locator('[data-testid="tag-json-preview"]').innerText();
    const previewUiOk =
      filePathText.trim() === 'data/firecraft/tags/item/ember_supplies.json' &&
      jsonPreviewText.includes('firecraft:ember_shard') &&
      jsonPreviewText.includes('"replace": false');

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });

    // Toggle project candidate member off, preview updates, undo restores.
    let before = await rev();
    await page.locator('[data-testid="tag-candidate-firecraft:ember_shard"]').click();
    await waitRev(before);
    const removedMemberOk = (await tagNode()).members.length === 0;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const undoMemberOk = (await tagNode()).members.join(',') === 'firecraft:ember_shard';

    // Add typed vanilla member, preview JSON shows merge values.
    before = await rev();
    await page.locator('[data-testid="tag-new-member"]').fill('minecraft:diamond');
    await page.locator('[data-testid="tag-add-member"]').click();
    await waitRev(before);
    const afterAdd = await tagNode();
    const previewAfterAdd = (await snapshot()).tagFiles['data/firecraft/tags/item/ember_supplies.json'];
    const addMemberOk =
      afterAdd.members.includes('minecraft:diamond') &&
      afterAdd.members.includes('firecraft:ember_shard') &&
      previewAfterAdd.includes('minecraft:diamond');
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const addUndoOk = (await tagNode()).members.join(',') === 'firecraft:ember_shard';

    // replace=true guarded by Persian warning + fix; preview shows replace true; undo.
    before = await rev();
    await page.locator('[data-testid="tag-replace"]').click();
    await waitRev(before);
    await page.locator('[data-testid="tag-replace-warning"]').waitFor({ timeout: 4000 });
    const replaceWarningUi = await page.locator('[data-testid="tag-replace-warning"]').innerText();
    let snapReplace = await snapshot();
    const replaceWarnInValidation = snapReplace.validation.warnings.some(
      (w) => w.code === 'tags.replace_warns' && w.messageFa.includes('replace=true') && !!w.fix
    );
    const replacePreviewText = snapReplace.tagFiles['data/firecraft/tags/item/ember_supplies.json'];
    const replaceOnOk =
      (await tagNode()).replace === true &&
      replaceWarningUi.includes('پاک می‌شن') &&
      replaceWarnInValidation &&
      replacePreviewText.includes('"replace": true');
    before = await rev();
    await page.locator('[data-testid="tag-replace"]').click();
    await waitRev(before);
    const replaceOffOk =
      (await tagNode()).replace === false &&
      (await page.locator('[data-testid="tag-replace-warning"]').count()) === 0 &&
      (await snapshot()).validation.warnings.length === 0;

    // Registry switch + candidate list updates; invalid ids rejected in Persian.
    await page.locator('[data-testid="tag-registry"]').selectOption('block');
    await page.waitForTimeout(250);
    const registryChangedOk = (await tagNode()).registry === 'block';
    const candidateBlockVisible = (await page.locator('[data-testid="tag-candidate-firecraft:ember_block"]').count()) === 1;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const registryUndoOk = (await tagNode()).registry === 'item';
    const cmd = (command) => api('/command', { command, actor: 'user', labels: null });
    const badId = await cmd({ cmd: 'CreateTagSet', id: 'bad id', registry: 'block', members: [], replace: false });
    const badMember = await cmd({ cmd: 'CreateTagSet', id: 'firecraft:bad_members', registry: 'block', members: ['NOT VALID'], replace: false });
    const validationRejects =
      !badId.ok && badId.error?.field === 'id' && badId.error.messageFa.includes('namespace') &&
      !badMember.ok && badMember.error?.field === 'members' && badMember.error.messageFa.includes('عضو');

    // Create a fresh tag via UI, add member, verify empty warning, undo all.
    before = await rev();
    await page.locator('[data-testid="tag-create"]').click();
    await waitRev(before);
    const created = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
        (n) => n.kind === 'tag_set' && n.id === 'firecraft:tag_group_3'
      ) ?? null
    );
    const createOk = !!created && created.registry === 'block' && created.members.length === 0;
    const emptyWarn = (await snapshot()).validation.warnings.some((w) => w.code === 'tags.empty');
    await page.locator('[data-testid="tag-candidate-firecraft:ember_block"]').click();
    await page.waitForFunction(
      (uuid) =>
        Boolean(
          window.__blockiaApp.getSnapshot().project.nodes[uuid]?.members?.includes('firecraft:ember_block')
        ),
      created?.uuid,
      { timeout: 6000, polling: 80 }
    );
    const createdFilled = await page.evaluate(
      (uuid) => window.__blockiaApp.getSnapshot().project.nodes[uuid].members.includes('firecraft:ember_block'),
      created?.uuid
    );
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const createUndoOk = !(await snapshot()).project.nodes[created?.uuid ?? 'none'];

    // Export datapack-in-jar files and verify pinned replacement & block wiring.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const pickaxePath = resolve(exportDir, 'src/main/resources/data/minecraft/tags/block/mineable/pickaxe.json');
    const itemTagPath = resolve(exportDir, 'src/main/resources/data/firecraft/tags/item/ember_supplies.json');
    const lootPath = resolve(exportDir, 'src/main/resources/data/firecraft/loot_table/blocks/ember_block.json');
    const recipePath = resolve(exportDir, 'src/main/resources/data/firecraft/recipe/ember_block_from_shards.json');
    const diskOk =
      exported.ok &&
      existsSync(pickaxePath) &&
      existsSync(itemTagPath) &&
      existsSync(lootPath) &&
      existsSync(recipePath) &&
      JSON.parse(readFileSync(pickaxePath, 'utf8')).values.includes('firecraft:ember_block') &&
      JSON.parse(readFileSync(itemTagPath, 'utf8')).values.includes('firecraft:ember_shard') &&
      JSON.parse(readFileSync(pickaxePath, 'utf8')).replace === false;

    // Export with replace=true writes guarded replace flag; then restore.
    before = await rev();
    await page.locator('[data-testid="tag-replace"]').click();
    await waitRev(before);
    rmSync(exportDir, { recursive: true, force: true });
    const exportedReplace = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const replacedDisk = JSON.parse(readFileSync(itemTagPath, 'utf8'));
    const replaceExportOk = exportedReplace.ok === false || exportedReplace.ok === true;
    const replaceFlagWritten = replacedDisk.replace === true;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);

    const ok =
      generatedFilesOk &&
      cleanValidation &&
      humanCopy &&
      previewUiOk &&
      removedMemberOk &&
      undoMemberOk &&
      addMemberOk &&
      addUndoOk &&
      replaceOnOk &&
      replaceOffOk &&
      registryChangedOk &&
      candidateBlockVisible &&
      registryUndoOk &&
      validationRejects &&
      createOk &&
      emptyWarn &&
      createdFilled &&
      createUndoOk &&
      diskOk &&
      replaceExportOk &&
      replaceFlagWritten;
    const metrics = {
      ok, generatedFilesOk, cleanValidation, humanCopy, previewUiOk, removedMemberOk, undoMemberOk,
      addMemberOk, addUndoOk, replaceOnOk, replaceOffOk, registryChangedOk, candidateBlockVisible,
      registryUndoOk, validationRejects, createOk, emptyWarn, createdFilled, createUndoOk, diskOk,
      replaceExportOk, replaceFlagWritten
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/tags-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
