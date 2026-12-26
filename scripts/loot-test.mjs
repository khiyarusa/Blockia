#!/usr/bin/env node
// Stage 16 gate: visual loot cards with weighted chances, deterministic
// simulation, raw JSON round-trip/honest errors, pinned schema validation,
// block lootRef wiring and undo.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4392;
const LOOT = 'f1111111-1111-4111-8111-111111111111';
const BLOCK = '22222222-2222-4222-8222-222222222222';
const exportDir = '/tmp/blockia-loot-test-export';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--loot-demo'],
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
  const tableNode = async (uuid = LOOT) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_block_loot');
      window.__blockiaApp.openScreen('loot');
    });
    await page.locator('[data-testid="loot-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(350);

    const initial = await tableNode();
    const initialOk =
      initial.context === 'block' &&
      initial.pools.length === 1 &&
      initial.pools[0].entries.length === 2 &&
      initial.pools[0].entries[0].weight === 3 &&
      initial.pools[0].entries[1].killedByPlayer === true;
    const totalText = await page.locator('[data-testid="loot-total-weight"]').innerText();
    const card0 = await page.locator('[data-testid="loot-entry-0"]').innerText();
    const card1 = await page.locator('[data-testid="loot-entry-1"]').innerText();
    const chanceDisplayOk =
      totalText.includes('۴') &&
      card0.includes('۷۵٪') &&
      card1.includes('۲۵٪') &&
      card0.includes('شانس این ورودی');
    const sectionText = await page.locator('[data-testid="loot-section"]').innerText();
    const humanCopy =
      sectionText.includes('کارت‌های شانس لوت') &&
      sectionText.includes('وزن‌ها نسبی‌ان') &&
      sectionText.includes('پیش‌نمایش قرعهٔ لوت') &&
      sectionText.includes('JSON خام لوت') &&
      sectionText.includes('فقط با ابریشم');

    // Deterministic simulation preview.
    await page.locator('[data-testid="loot-simulate"]').click();
    await page.locator('[data-testid="loot-sim-result"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(200);
    const sim1 = await page.locator('[data-testid="loot-sample"]').innerText();
    const simChances = await page.locator('.sim-chances').innerText();
    await page.locator('[data-testid="loot-simulate"]').click();
    await page.waitForTimeout(300);
    const sim2 = await page.locator('[data-testid="loot-sample"]').innerText();
    const simOk = sim1.length > 0 && sim1 === sim2 && simChances.includes('۷۵') && simChances.includes('۲۵');
    const simApi = await api('/loot/simulate', { uuid: LOOT, seed: 42 });
    const simApiOk =
      simApi.ok &&
      Math.abs(simApi.entries[0].chancePercent - 75) < 0.01 &&
      Math.abs(simApi.entries[1].chancePercent - 25) < 0.01 &&
      simApi.totalWeight === 4 &&
      Array.isArray(simApi.sample) &&
      simApi.sample.length > 0;

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });
    const setVal = async (selector, value) => {
      const before = await rev();
      await page.locator(selector).evaluate((el, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      }, value);
      await waitRev(before);
    };

    // Weight edit updates chance percentages in the cards.
    await setVal('[data-testid="loot-weight-0"]', 1);
    const weightNode = await tableNode();
    const card0After = await page.locator('[data-testid="loot-entry-0"]').innerText();
    const weightOk = weightNode.pools[0].entries[0].weight === 1 && card0After.includes('۵۰٪');
    let before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const weightUndoOk = (await tableNode()).pools[0].entries[0].weight === 3;

    // Add / remove entry + undo.
    before = await rev();
    await page.locator('[data-testid="loot-add-entry"]').click();
    await waitRev(before);
    const addedOk = (await tableNode()).pools[0].entries.length === 3;
    await page.locator('[data-testid="loot-entry-item-2"]').selectOption('firecraft:ember_shard');
    await page.waitForTimeout(200);
    const itemChangedOk = (await tableNode()).pools[0].entries[2].item === 'firecraft:ember_shard';
    before = await rev();
    await page.locator('[data-testid="loot-remove-entry-2"]').click();
    await waitRev(before);
    const removedOk = (await tableNode()).pools[0].entries.length === 2;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const removeUndoOk = (await tableNode()).pools[0].entries.length === 3;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const addUndoOk = (await tableNode()).pools[0].entries.length === 2;

    // Raw JSON round-trips back into cards.
    const snapRaw = (await snapshot()).lootJson[LOOT];
    const parsed = JSON.parse(snapRaw);
    parsed.pools[0].entries[0].weight = 5;
    const rawEdited = JSON.stringify(parsed, null, 2);
    before = await rev();
    await page.locator('[data-testid="loot-raw-json"]').fill(rawEdited);
    await page.locator('[data-testid="loot-raw-apply"]').click();
    await waitRev(before);
    const rawRoundtripOk = (await tableNode()).pools[0].entries[0].weight === 5;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);

    // Unsupported construct explains in Persian instead of dropping data.
    before = await rev();
    const unsupported = JSON.stringify({
      type: 'minecraft:block',
      pools: [{ rolls: 1, entries: [{ type: 'minecraft:alternatives', children: [] }] }]
    });
    await page.locator('[data-testid="loot-raw-json"]').fill(unsupported);
    await page.locator('[data-testid="loot-raw-apply"]').click();
    await page.locator('[data-testid="loot-raw-error"]').waitFor({ timeout: 4000 });
    const rawErrorText = await page.locator('[data-testid="loot-raw-error"]').innerText();
    const rawRejectedOk =
      (await rev()) === before &&
      rawErrorText.includes('alternatives') &&
      (await tableNode()).pools[0].entries.length === 2;

    // Command Bus rejects bad ranges/ids/raw JSON in Persian at exact fields.
    const badWeight = await cmd({
      cmd: 'AddLootEntry',
      tableUuid: LOOT,
      item: 'minecraft:coal',
      weight: 0,
      min: 1,
      max: 1,
      fortuneBonus: false,
      silkTouch: false,
      killedByPlayer: false,
      poolIndex: 0
    });
    const badCount = await cmd({
      cmd: 'AddLootEntry',
      tableUuid: LOOT,
      item: 'minecraft:coal',
      weight: 1,
      min: 5,
      max: 2,
      fortuneBonus: false,
      silkTouch: false,
      killedByPlayer: false,
      poolIndex: 0
    });
    const badId = await cmd({
      cmd: 'AddLootEntry',
      tableUuid: LOOT,
      item: 'NOT VALID',
      weight: 1,
      min: 1,
      max: 1,
      fortuneBonus: false,
      silkTouch: false,
      killedByPlayer: false,
      poolIndex: 0
    });
    const badRaw = await cmd({ cmd: 'SetLootRawJson', uuid: LOOT, json: '{"type":"minecraft:block","pools":[]}' });
    const validationRejects =
      !badWeight.ok && badWeight.error?.field === 'weight' && badWeight.error.messageFa.includes('وزن') &&
      !badCount.ok && badCount.error?.field === 'min' && badCount.error.messageFa.includes('تعداد') &&
      !badId.ok && badId.error?.field === 'item' && badId.error.messageFa.includes('شناسه') &&
      !badRaw.ok && badRaw.error?.field === 'rawJson' && badRaw.error.messageFa.includes('استخر');

    // Context change + hint, and BlockPanel lootRef select.
    before = await rev();
    await page.locator('[data-testid="loot-context"]').selectOption('chest');
    await waitRev(before);
    const contextChangedOk = (await tableNode()).context === 'chest';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const contextUndoOk = (await tableNode()).context === 'block';

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_block');
      window.__blockiaApp.openScreen('block');
    });
    await page.locator('[data-testid="block-advanced"]').click();
    await page.locator('[data-testid="block-loot-ref"]').waitFor({ timeout: 4000 });
    before = await rev();
    await page.locator('[data-testid="block-loot-ref"]').selectOption('');
    await waitRev(before);
    const blockLootClearedOk = (await snapshot()).project.nodes[BLOCK].lootRef === null;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const blockLootUndoOk = (await snapshot()).project.nodes[BLOCK].lootRef === LOOT;

    // Export and validate generated loot JSON on disk (pinned schema shape).
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const blockLootPath = resolve(exportDir, 'src/main/resources/data/firecraft/loot_table/blocks/ember_block.json');
    const lootJsonOk =
      exported.ok &&
      existsSync(blockLootPath) &&
      (() => {
        const j = JSON.parse(readFileSync(blockLootPath, 'utf8'));
        return (
          j.type === 'minecraft:block' &&
          j.pools?.[0]?.entries?.length === 2 &&
          j.pools[0].entries[0].weight === 3 &&
          j.pools[0].entries[0].modifier?.[1]?.type === 'minecraft:apply_bonus' &&
          j.pools[0].entries[1].condition?.type === 'minecraft:killed_by_player'
        );
      })();

    // Create a new loot table via UI and undo.
    await page.evaluate(() => window.__blockiaApp.openScreen('loot'));
    before = await rev();
    await page.locator('[data-testid="loot-create"]').click();
    await waitRev(before);
    const created = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
        (n) => n.kind === 'loot_table' && n.id === 'firecraft:loot_table_2'
      ) ?? null
    );
    const createOk = !!created && created.pools.length === 1;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const createUndoOk = !(await snapshot()).project.nodes[created?.uuid ?? 'none'];

    const ok =
      initialOk && chanceDisplayOk && humanCopy && simOk && simApiOk && weightOk && weightUndoOk &&
      addedOk && itemChangedOk && removedOk && removeUndoOk && addUndoOk && rawRoundtripOk &&
      rawRejectedOk && validationRejects && contextChangedOk && contextUndoOk &&
      blockLootClearedOk && blockLootUndoOk && lootJsonOk && createOk && createUndoOk;
    const metrics = {
      ok, initialOk, chanceDisplayOk, humanCopy, simOk, simApiOk, weightOk, weightUndoOk,
      addedOk, itemChangedOk, removedOk, removeUndoOk, addUndoOk, rawRoundtripOk, rawRejectedOk,
      validationRejects, contextChangedOk, contextUndoOk, blockLootClearedOk, blockLootUndoOk,
      lootJsonOk, createOk, createUndoOk, simSample: sim1
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/loot-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
