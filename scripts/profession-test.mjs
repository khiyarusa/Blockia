#!/usr/bin/env node
// Stage 45 gate: villager professions + trades, workstation POI link, wandering
// trader offers, Persian field validation, undo/redo, export files, 3D preview
// telemetry and UI wiring panel.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4486;
const exportDir = '/tmp/blockia-profession-export';
const projectDir = '/tmp/blockia-profession-project';
const SMITH = 'c4500001-1111-4111-8111-111111111111';
const WANDERER = 'c4500002-1111-4111-8111-111111111111';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--profession-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; }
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
  const setField = (uuid, update) => cmd({ cmd: 'SetProfessionField', uuid, update });

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const snap0 = await snapshot();
    const n = snap0.project.nodes;
    const smith = n[SMITH];
    const wanderer = n[WANDERER];
    const pvSmith = snap0.professionPreview[SMITH];
    const pvWanderer = snap0.professionPreview[WANDERER];
    const fixtureOk =
      smith.kind === 'profession' && smith.professionKind === 'villager' &&
      smith.workstationBlock === 'firecraft:ember_block' &&
      smith.workSound === 'minecraft:entity.villager.work_toolsmith' &&
      smith.tradeSetAmount === 2 && smith.trades.length === 3 &&
      smith.trades[0].id === 'shards_for_emerald' && smith.trades[0].wantsCount === 4 &&
      wanderer.kind === 'profession' && wanderer.professionKind === 'wandering_trader' &&
      wanderer.trades.length === 2 && wanderer.trades[0].pool === 'wandering_common' &&
      snap0.validation.errors.length === 0 &&
      pvSmith.kindLabelFa.includes('روستایی') &&
      pvSmith.workstationLabelFa.includes('اخگر') &&
      pvSmith.workstationNoteFa.includes('روستایی') && pvSmith.workstationNoteFa.includes('ایستگاه') &&
      pvSmith.levelCounts.find((l) => l.level === 1)?.count === 2 &&
      pvSmith.levelCounts.find((l) => l.level === 1)?.amount === 2 &&
      pvSmith.levelCounts.find((l) => l.level === 2)?.count === 1 &&
      pvSmith.trades[0].lineFa.includes('ember_shard') &&
      pvSmith.trades[0].discountLabelFa.includes('۵') &&
      pvSmith.emblemPixels.length === 16 * 16 * 4 &&
      pvWanderer.workstationNoteFa.includes('مسافر') &&
      pvWanderer.trades.length === 2;

    // API validation: exact Persian errors at exact trade/workstation fields.
    const badCount = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, wantsCount: 0 } : { ...t }))
    });
    const badGives = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 1 ? { ...t, givesCount: 65 } : { ...t }))
    });
    const badUses = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, maxUses: 0 } : { ...t }))
    });
    const badXp = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, xp: 2000 } : { ...t }))
    });
    const badDiscount = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, reputationDiscount: 2 } : { ...t }))
    });
    const badItem = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, wantsItem: 'BAD ITEM' } : { ...t }))
    });
    const missingItem = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, givesItem: 'firecraft:ghost_item' } : { ...t }))
    });
    const badPool = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, pool: 'wandering_common' } : { ...t }))
    });
    const duplicateTrade = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 1 ? { ...t, id: smith.trades[0].id } : { ...t }))
    });
    const badStation = await setField(SMITH, { field: 'workstationBlock', value: 'firecraft:missing_station' });
    const badSound = await setField(SMITH, { field: 'workSound', value: 'minecraft:block.anvil.land' });
    const badAmount = await setField(SMITH, { field: 'tradeSetAmount', value: 11 });
    const rejectsOk =
      [badCount, badGives, badUses, badXp, badDiscount, badItem, missingItem, badPool, duplicateTrade, badStation, badSound, badAmount]
        .every((r) => r.ok === false) &&
      badCount.error?.field === 'trades[0].wantsCount' && badCount.error?.messageFa?.includes('۱ تا ۶۴') &&
      badGives.error?.field === 'trades[1].givesCount' &&
      badUses.error?.field === 'trades[0].maxUses' &&
      badXp.error?.field === 'trades[0].xp' && badXp.error?.messageFa?.includes('۰ تا ۱۰۰۰') &&
      badDiscount.error?.field === 'trades[0].reputationDiscount' &&
      badItem.error?.field === 'trades[0].wantsItem' &&
      missingItem.error?.field === 'trades[0].givesItem' &&
      missingItem.error?.messageFa?.includes('پیدا نشد') &&
      badPool.error?.field === 'trades[0].pool' &&
      duplicateTrade.error?.field === 'trades[1].id' &&
      badStation.error?.field === 'workstationBlock' && badStation.error?.messageFa?.includes('بلوک ایستگاه کار') &&
      badSound.error?.field === 'workSound' &&
      badAmount.error?.field === 'tradeSetAmount' && badAmount.error?.messageFa?.includes('۱ تا ۱۰');

    // Preview edit + undo.
    const edit = await setField(SMITH, {
      field: 'trades',
      value: smith.trades.map((t, i) => (i === 0 ? { ...t, wantsCount: 6, maxUses: 20, xp: 4 } : { ...t }))
    });
    const snapEdit = await snapshot();
    const pvEdit = snapEdit.professionPreview[SMITH];
    const previewEditOk =
      edit.ok === true &&
      pvEdit.trades[0].wantsCount === 6 && pvEdit.trades[0].lineFa.includes('×6') &&
      pvEdit.trades[0].maxUses === 20 && pvEdit.trades[0].xp === 4;
    await api('/undo', {});
    const snapUndo = await snapshot();
    const undoOk =
      snapUndo.project.nodes[SMITH].trades[0].wantsCount === 4 &&
      snapUndo.professionPreview[SMITH].trades[0].maxUses === 16;
    const amountEdit = await setField(SMITH, { field: 'tradeSetAmount', value: 1 });
    const snapAmount = await snapshot();
    const amountOk =
      amountEdit.ok === true &&
      snapAmount.project.nodes[SMITH].tradeSetAmount === 1 &&
      snapAmount.professionPreview[SMITH].levelCounts.find((l) => l.level === 1)?.amount === 1;
    await api('/undo', {});

    // Trade add/remove via API + undo.
    const added = [
      ...smith.trades.map((t) => ({ ...t })),
      {
        id: 'emerald_for_ember_sword',
        pool: 'level2',
        wantsItem: 'minecraft:emerald',
        wantsCount: 3,
        additionalWantsItem: '',
        additionalWantsCount: 1,
        givesItem: 'firecraft:ember_shard',
        givesCount: 1,
        maxUses: 8,
        xp: 6,
        reputationDiscount: 0.1
      }
    ];
    const addRes = await setField(SMITH, { field: 'trades', value: added });
    const snapAdded = await snapshot();
    const tradeCrudOk =
      addRes.ok === true &&
      snapAdded.project.nodes[SMITH].trades.length === 4 &&
      snapAdded.professionPreview[SMITH].totalTrades === 4 &&
      snapAdded.professionPreview[SMITH].levelCounts.find((l) => l.level === 2)?.count === 2;
    await api('/undo', {});

    // Create / duplicate reject / wandering kind / delete + undo.
    const createRes = await cmd({
      cmd: 'CreateProfession',
      id: 'firecraft:test_smith',
      nameFa: 'آهنگر تست',
      nameEn: 'Test Smith',
      kind: 'villager',
      workstationBlock: 'firecraft:ember_block'
    });
    const snapCreated = await snapshot();
    const created = Object.values(snapCreated.project.nodes).find((x) => x.kind === 'profession' && x.id === 'firecraft:test_smith');
    const dupReject = await cmd({
      cmd: 'CreateProfession',
      id: 'firecraft:test_smith',
      nameFa: 'تکراری',
      nameEn: 'Dup',
      kind: 'villager',
      workstationBlock: 'firecraft:ember_block'
    });
    const missingStationReject = await cmd({
      cmd: 'CreateProfession',
      id: 'firecraft:test_no_station',
      nameFa: 'بدون ایستگاه',
      nameEn: 'No Station',
      kind: 'villager',
      workstationBlock: 'firecraft:missing_station'
    });
    const wanderCreate = await cmd({
      cmd: 'CreateProfession',
      id: 'firecraft:test_trader',
      nameFa: 'مسافر تست',
      nameEn: 'Test Trader',
      kind: 'wandering_trader',
      workstationBlock: null
    });
    const snapWander = await snapshot();
    const wanderCreated = Object.values(snapWander.project.nodes).find((x) => x.kind === 'profession' && x.id === 'firecraft:test_trader');
    const createOk =
      createRes.ok === true && Boolean(created) && created.professionKind === 'villager' &&
      created.trades.length === 1 && created.trades[0].pool === 'level1' &&
      dupReject.ok === false && dupReject.error?.messageFa?.includes('شناسه') &&
      missingStationReject.ok === false && missingStationReject.error?.messageFa?.includes('بلوک ایستگاه کار') &&
      wanderCreate.ok === true && Boolean(wanderCreated) &&
      wanderCreated.professionKind === 'wandering_trader' && wanderCreated.trades[0].pool === 'wandering_common' &&
      snapWander.professionPreview[wanderCreated.uuid].workstationNoteFa.includes('مسافر');
    // Undo the wandering trader create, then test delete + undo on the temp smith.
    await api('/undo', {});
    const deleted = await cmd({ cmd: 'DeleteNode', uuid: created.uuid });
    const snapDeleted = await snapshot();
    const restored = await api('/undo', {});
    const restoredNode = Object.values(restored.snapshot?.project?.nodes ?? {}).find((x) => x.uuid === created.uuid);
    const deleteUndoOk =
      deleted.ok === true && !snapDeleted.project.nodes[created.uuid] &&
      restored.ok === true && Boolean(restoredNode) && restoredNode.id === 'firecraft:test_smith';
    await api('/undo', {});

    // Export files (no Gradle build; boot test covers real jar).
    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const text = (p) => readFileSync(resolve(exportDir, p), 'utf8');
    let exportFilesOk = false;
    if (exp.ok === true) {
      const reg = text('src/main/java/com/blockia/firecraft/registry/ModProfessions.java');
      const mainJava = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
      const apis = text('BLOCKIA-APIS.md');
      const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
      const trade = JSON.parse(text('src/main/resources/data/firecraft/villager_trade/ember_smith/1/shards_for_emerald.json'));
      const tradeSet = JSON.parse(text('src/main/resources/data/firecraft/trade_set/ember_smith/level_1.json'));
      const tag = JSON.parse(text('src/main/resources/data/firecraft/tags/villager_trade/ember_smith/level_1.json'));
      const poi = JSON.parse(text('src/main/resources/data/minecraft/tags/point_of_interest_type/acquirable_job_site.json'));
      const wander = JSON.parse(text('src/main/resources/data/firecraft/villager_trade/wandering_trader/emerald_for_amber.json'));
      exportFilesOk =
        reg.includes('new VillagerProfession(') && reg.includes('Blockia professions:') &&
        reg.includes('blockia_profession_probe') && reg.includes('EMBER_SMITH_LEVEL_1') &&
        reg.includes('new PoiType(') && reg.includes('SOUNDS.VILLAGER_WORK_TOOLSMITH') === false &&
        reg.includes('VILLAGER_WORK_TOOLSMITH') &&
        mainJava.includes('ModProfessions.register();') &&
        apis.includes('VillagerProfession') && apis.includes('TradeSet') &&
        trade.wants.id === 'firecraft:ember_shard' && trade.wants.count === 4 &&
        trade.gives.id === 'minecraft:emerald' && trade.max_uses === 16 &&
        trade.reputation_discount === 0.05 && trade.xp === 2 &&
        tradeSet.amount === 2 && tradeSet.trades === '#firecraft:ember_smith/level_1' &&
        tag.values.includes('firecraft:ember_smith/1/shards_for_emerald') &&
        poi.values.includes('firecraft:ember_smith_workstation') &&
        wander.wants.id === 'minecraft:emerald' && wander.gives.id === 'firecraft:ember_shard' &&
        fa['entity.firecraft.villager.ember_smith'] === 'سازندهٔ اخگر' &&
        en['entity.firecraft.villager.ember_smith'] === 'Ember Smith';
    }

    // 3D preview telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_smith');
      window.__blockiaApp.openScreen('professions');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getProfessionVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(500);
    const pv = await previewPage.evaluate(() => window.__blockiaPreview.getProfessionVisual());
    const preview3dOk =
      pv.active === true && pv.kind === 'villager' && pv.trades === 3 && pv.levels === 2 &&
      pv.workstation === 'ember_block' && pv.parts >= 8;
    await previewContext.close();

    // UI checks + Persian field error + create/delete/undo.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_smith');
      window.__blockiaApp.openScreen('professions');
    });
    await page.locator('[data-testid="profession-preview"]').waitFor({ timeout: 6000 });
    const sectionText = await page.locator('[data-testid="profession-section"]').innerText();
    const noteText = await page.locator('[data-testid="profession-workstation-note"]').innerText();
    const levelsText = await page.locator('[data-testid="profession-levels"]').innerText();
    const tradeText = await page.locator('[data-testid="profession-trade-list"]').innerText();
    const amountInput = page.locator('[data-testid="profession-amount"]');
    await amountInput.fill('11');
    await amountInput.dispatchEvent('change');
    await page.waitForFunction(() => {
      return document.body.innerText.includes('باید بین ۱ تا ۱۰ باشه');
    }, null, { timeout: 6000 }).catch(() => {});
    const amountErrorText = await page.locator('body').innerText();
    await amountInput.fill('2');
    await amountInput.dispatchEvent('change');
    await page.waitForTimeout(250);
    const countBefore = await page.locator('[data-testid="profession-trade-preview"]').count();
    await page.locator('[data-testid="profession-add-trade"]').click();
    await page.waitForTimeout(350);
    const countAfterAdd = await page.locator('[data-testid="profession-trade-preview"]').count();
    await page.locator('[data-testid="profession-trade-3-remove"]').click();
    await page.waitForTimeout(350);
    const countAfterRemove = await page.locator('[data-testid="profession-trade-preview"]').count();
    const uiOk =
      sectionText.includes('شغل‌ها، ایستگاه کار و معامله‌ها') &&
      noteText.includes('روستایی') && noteText.includes('ایستگاه') &&
      levelsText.includes('سطح ۱') && levelsText.includes('سطح ۲') &&
      tradeText.includes('ember_shard') && tradeText.includes('حداکثر') && tradeText.includes('تجربه') &&
      tradeText.includes('تخفیف اعتبار') &&
      amountErrorText.includes('باید بین ۱ تا ۱۰ باشه') &&
      countBefore === 3 && countAfterAdd === 4 && countAfterRemove === 3;
    const uiDebug = { section: sectionText.includes('شغل‌ها، ایستگاه کار و معامله‌ها'), note: noteText.includes('روستایی') && noteText.includes('ایستگاه'), levels: levelsText.includes('سطح ۱') && levelsText.includes('سطح ۲'), trade: tradeText.includes('ember_shard') && tradeText.includes('حداکثر') && tradeText.includes('تجربه') && tradeText.includes('تخفیف اعتبار'), amountErr: amountErrorText.includes('باید بین ۱ تا ۱۰ باشه'), counts: [countBefore, countAfterAdd, countAfterRemove] };

    // Wandering trader UI copy.
    await page.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_wanderer'));
    await page.waitForTimeout(300);
    const traderNote = await page.locator('[data-testid="profession-workstation-note"]').innerText();
    const traderUiOk = traderNote.includes('مسافر') && traderNote.includes('ایستگاه کار');
    const traderPreview = await page.locator('[data-testid="profession-trade-list"]').innerText();
    const traderTradeOk = traderPreview.includes('مسافر') && traderPreview.includes('emerald_for_amber') === false && traderPreview.includes('ember_shard');

    // UI create wandering trader + duplicate id error + delete + undo.
    await page.locator('[data-testid="profession-new"]').click();
    await page.locator('[data-testid="profession-new-fa"]').fill('مسافر بازار');
    await page.locator('[data-testid="profession-new-en"]').fill('Bazaar Trader');
    await page.locator('[data-testid="profession-new-id"]').fill('firecraft:bazaar_trader');
    await page.locator('[data-testid="profession-new-kind"]').selectOption('wandering_trader');
    await page.locator('[data-testid="profession-create"]').click();
    await page.waitForFunction(() => {
      return document.body.innerText.includes('firecraft:bazaar_trader');
    }, null, { timeout: 6000 });
    const createdUi = await page.evaluate(() => {
      const snap = window.__blockiaApp.getSnapshot();
      return Object.values(snap.project.nodes).some((n) => n.kind === 'profession' && n.id === 'firecraft:bazaar_trader');
    });
    await page.locator('[data-testid="profession-delete"]').click();
    await page.waitForTimeout(350);
    const deletedUi = await page.evaluate(() => {
      const snap = window.__blockiaApp.getSnapshot();
      return !Object.values(snap.project.nodes).some((n) => n.kind === 'profession' && n.id === 'firecraft:bazaar_trader');
    });
    const undoRes = await api('/undo', {});
    const undoUiOk = undoRes.ok === true;

    Object.assign(metrics, {
      fixtureOk, rejectsOk, previewEditOk, undoOk, amountOk, tradeCrudOk, createOk, deleteUndoOk,
      exportOk: exp.ok === true, exportFilesOk, preview3dOk, uiOk, traderUiOk, traderTradeOk,
      createUiOk: createdUi && deletedUi && undoUiOk,
      preview3d: pv,
      uiDebug
    });
    metrics.ok = Object.entries(metrics)
      .filter(([k]) => k !== 'ok' && k !== 'preview3d' && k !== 'uiDebug')
      .every(([, v]) => v === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/profession-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
