#!/usr/bin/env node
// Stage 27 gate: data-driven enchantment form, cost curve graph matching JSON,
// exclusivity validation + fix, Persian rejects, create/undo and exported JSON/
// Java (log-only, no pre-26.x Registry.register).
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4418;
const exportDir = '/tmp/blockia-enchant-export';
const TOUCH = 'b0111111-1111-4111-8111-111111111111';
const FROST = 'b0222222-2222-4222-8222-222222222222';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--enchant-demo'],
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
  const node = async (uuid = TOUCH) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    const snap0 = await snapshot();
    const touch0 = snap0.project.nodes[TOUCH];
    const frost0 = snap0.project.nodes[FROST];
    const fixtureOk =
      touch0.kind === 'enchantment' &&
      touch0.effectKind === 'damage' &&
      touch0.maxLevel === 3 &&
      touch0.weight === 5 &&
      touch0.effectBase === 1 &&
      touch0.effectPerLevel === 0.5 &&
      touch0.slots.join(',') === 'mainhand' &&
      touch0.exclusiveWith.join(',') === 'firecraft:ember_frost' &&
      frost0.effectKind === 'damage_protection' &&
      frost0.maxLevel === 4 &&
      frost0.exclusiveWith.join(',') === 'firecraft:ember_touch' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      snap0.enchantCurves[TOUCH].length === 3 &&
      snap0.enchantCurves[TOUCH][2].minCost === 25 &&
      snap0.enchantCurves[TOUCH][2].maxCost === 45 &&
      snap0.enchantCurves[FROST].length === 4 &&
      Object.keys(snap0.enchantJson).length === 2;

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_touch');
      window.__blockiaApp.openScreen('enchantments');
    });
    await page.locator('[data-testid="enchant-cost-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(200);

    const graph = page.locator('[data-testid="enchant-cost-graph"]');
    const graphData = {
      maxLevel: Number(await graph.getAttribute('data-max-level')),
      minBase: Number(await graph.getAttribute('data-min-base')),
      minPer: Number(await graph.getAttribute('data-min-per')),
      maxBase: Number(await graph.getAttribute('data-max-base')),
      maxPer: Number(await graph.getAttribute('data-max-per'))
    };
    const preview0 = JSON.parse(snap0.enchantJson[TOUCH]);
    const graphMatchesJson =
      graphData.maxLevel === preview0.max_level &&
      graphData.minBase === preview0.min_cost.base &&
      graphData.minPer === preview0.min_cost.per_level_above_first &&
      graphData.maxBase === preview0.max_cost.base &&
      graphData.maxPer === preview0.max_cost.per_level_above_first;
    const sectionText = await page.locator('[data-testid="enchant-section"]').innerText();
    const jsonText = await page.locator('[data-testid="enchant-json-preview"]').innerText();
    const humanCopy =
      sectionText.includes('نمودار منحنی هزینه') &&
      sectionText.includes('این نمودار از همین چهار عدد هزینه ساخته می‌شه') &&
      sectionText.includes('کمترین هزینهٔ پایه') &&
      sectionText.includes('ناسازگار') &&
      sectionText.includes('جاهای طلسم') &&
      jsonText.includes('"translate": "enchantment.firecraft.ember_touch"') &&
      jsonText.includes('"exclusive_set": "#firecraft:exclusive_set/ember_touch"') &&
      !sectionText.includes('undefined');

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').evaluate((el) => el.click());
      await waitRev(before);
    };
    const setInput = async (testId, value) => {
      const before = await rev();
      const loc = page.locator(`[data-testid="${testId}"]`);
      await loc.fill(String(value));
      await loc.blur();
      await waitRev(before);
    };

    // Cost / level / effect edits update graph + JSON and undo exactly.
    await setInput('enchant-max-level', 5);
    const curve5 = (await snapshot()).enchantCurves[TOUCH];
    const levelOk =
      (await node()).maxLevel === 5 &&
      curve5.length === 5 &&
      Number(await graph.getAttribute('data-max-level')) === 5 &&
      JSON.parse((await snapshot()).enchantJson[TOUCH]).max_level === 5;
    await undoOne();
    const levelUndoOk = (await node()).maxLevel === 3;

    await setInput('enchant-min-per', 12);
    const curveEdited = (await snapshot()).enchantCurves[TOUCH];
    const minCostOk =
      curveEdited[2].minCost === 5 + 2 * 12 &&
      Number(await graph.getAttribute('data-min-per')) === 12 &&
      JSON.parse((await snapshot()).enchantJson[TOUCH]).min_cost.per_level_above_first === 12;
    await undoOne();
    const minCostUndoOk = (await node()).minCostPerLevel === 10;

    await setInput('enchant-effect-base', 2.5);
    const effectOk =
      (await node()).effectBase === 2.5 &&
      JSON.parse((await snapshot()).enchantJson[TOUCH]).effects['minecraft:damage'][0].effect.value.base === 2.5;
    await undoOne();
    const effectUndoOk = (await node()).effectBase === 1;

    // Slot toggles: turning off the only slot is rejected in Persian; adding offhand undoes.
    let before = await rev();
    await page.locator('[data-testid="enchant-slot-mainhand"]').evaluate((el) => el.click());
    await page.waitForTimeout(300);
    const slotErrorText = await page.locator('[data-testid="enchant-slots-error"]').innerText();
    const slotRejectOk =
      (await rev()) === before &&
      (await node()).slots.join(',') === 'mainhand' &&
      slotErrorText.includes('جا');
    before = await rev();
    await page.locator('[data-testid="enchant-slot-offhand"]').evaluate((el) => el.click());
    await waitRev(before);
    const slotsAfter = (await node()).slots;
    const slotAddOk =
      slotsAfter.length === 2 &&
      slotsAfter.includes('mainhand') &&
      slotsAfter.includes('offhand') &&
      JSON.parse((await snapshot()).enchantJson[TOUCH]).slots.includes('offhand');
    await undoOne();
    const slotUndoOk = (await node()).slots.join(',') === 'mainhand';

    // Unknown exclusive id is rejected via UI in Persian at exact field.
    before = await rev();
    await page.locator('[data-testid="enchant-exclusive"]').fill('firecraft:ember_frost, firecraft:ghost');
    await page.locator('[data-testid="enchant-exclusive"]').blur();
    await page.waitForTimeout(300);
    const exclErr = await page.locator('[data-testid="enchant-exclusive-issue"]').innerText();
    const exclusiveRejectOk =
      (await rev()) === before &&
      (await node()).exclusiveWith.join(',') === 'firecraft:ember_frost' &&
      exclErr.includes('پیدا نشد');

    // Asymmetry warning + fix command via validation engine.
    const clearFrost = await cmd({ cmd: 'SetEnchantField', uuid: FROST, update: { field: 'exclusiveWith', value: [] } });
    const snapAsym = await snapshot();
    const asym = snapAsym.validation.warnings.find((w) => w.code === 'enchantment.exclusive_asymmetric');
    const asymOk =
      clearFrost.ok &&
      !!asym &&
      asym.field === 'exclusiveWith[0]' &&
      asym.messageFa.includes('ناسازگار') &&
      asym.fix?.commands?.length === 1;
    const fixed = await api('/transaction', { commands: asym.fix.commands, actor: 'user', labels: null });
    const wasFixedOk =
      fixed.ok &&
      !(await snapshot()).validation.warnings.some((w) => w.code === 'enchantment.exclusive_asymmetric') &&
      (await node(FROST)).exclusiveWith.join(',') === 'firecraft:ember_touch';
    await api('/undo', {});
    await api('/undo', {});
    const asymUndoOk =
      (await node(FROST)).exclusiveWith.join(',') === 'firecraft:ember_touch' &&
      (await node(TOUCH)).exclusiveWith.join(',') === 'firecraft:ember_frost';

    // API rejects with human Persian at exact fields.
    const rejects = await Promise.all([
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'maxLevel', value: 0 } }),
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'weight', value: 0 } }),
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'minCostBase', value: 80 } }),
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'supportedItems', value: 'BAD ITEMS' } }),
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'effectBase', value: -1 } }),
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'exclusiveWith', value: ['firecraft:ember_touch'] } }),
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'exclusiveWith', value: ['firecraft:ghost'] } }),
      cmd({ cmd: 'SetEnchantField', uuid: TOUCH, update: { field: 'slots', value: [] } })
    ]);
    const rejectsOk =
      !rejects[0].ok && rejects[0].error?.field === 'maxLevel' && rejects[0].error.messageFa.includes('سطح') &&
      !rejects[1].ok && rejects[1].error?.field === 'weight' && rejects[1].error.messageFa.includes('وزن') &&
      !rejects[2].ok && rejects[2].error?.field === 'maxCostBase' && rejects[2].error.messageFa.includes('هزینه') &&
      !rejects[3].ok && rejects[3].error?.field === 'supportedItems' && rejects[3].error.messageFa.includes('آیتم') &&
      !rejects[4].ok && rejects[4].error?.field === 'effectBase' && rejects[4].error.messageFa.includes('اثر') &&
      !rejects[5].ok && rejects[5].error?.field === 'exclusiveWith[0]' && rejects[5].error.messageFa.includes('خودش') &&
      !rejects[6].ok && rejects[6].error?.field === 'exclusiveWith[0]' && rejects[6].error.messageFa.includes('پیدا نشد') &&
      !rejects[7].ok && rejects[7].error?.field === 'slots' && rejects[7].error.messageFa.includes('جا');

    // Create enchantment -> duplicate refusal -> undo.
    const created = await cmd({
      cmd: 'CreateEnchantment', id: 'firecraft:test_ench', nameFa: 'طلسم تست', nameEn: 'Test Ench', effectKind: 'mining_efficiency'
    });
    const createdUuid = created.outcome?.createdNodes?.[0];
    const snapCreated = await snapshot();
    const createdOk =
      created.ok &&
      snapCreated.project.nodes[createdUuid]?.effectKind === 'mining_efficiency' &&
      snapCreated.project.nodes[createdUuid]?.maxLevel === 3 &&
      snapCreated.enchantCurves[createdUuid].length === 3 &&
      !!snapCreated.enchantJson[createdUuid];
    const duplicate = await cmd({
      cmd: 'CreateEnchantment', id: 'firecraft:test_ench', nameFa: 'تکراری', nameEn: 'Dup', effectKind: 'damage'
    });
    const duplicateOk = !duplicate.ok && duplicate.error?.field === 'id' && duplicate.error.messageFa.includes('شناسه');
    const undoRes = await api('/undo', {});
    const createUndoOk = undoRes.ok && !(await snapshot()).project.nodes[createdUuid];

    // Exported files: data-driven JSON, exclusive tags, log-only Java, lang.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const read = (rel) => (existsSync(resolve(exportDir, rel)) ? readFileSync(resolve(exportDir, rel), 'utf8') : '');
    const touchJson = read('src/main/resources/data/firecraft/enchantment/ember_touch.json');
    const frostJson = read('src/main/resources/data/firecraft/enchantment/ember_frost.json');
    const tagTouch = read('src/main/resources/data/firecraft/tags/enchantment/exclusive_set/ember_touch.json');
    const tagFrost = read('src/main/resources/data/firecraft/tags/enchantment/exclusive_set/ember_frost.json');
    const java = read('src/main/java/com/blockia/firecraft/registry/ModEnchantments.java');
    const mainJava = read('src/main/java/com/blockia/firecraft/FirecraftMod.java');
    const faLang = read('src/main/resources/assets/firecraft/lang/fa_ir.json');
    const enLang = read('src/main/resources/assets/firecraft/lang/en_us.json');
    const exportOk =
      exported.ok &&
      touchJson.includes('"anvil_cost": 2') &&
      touchJson.includes('"max_level": 3') &&
      touchJson.includes('"translate": "enchantment.firecraft.ember_touch"') &&
      touchJson.includes('"minecraft:damage"') &&
      touchJson.includes('"per_level_above_first": 0.5') &&
      touchJson.includes('"exclusive_set": "#firecraft:exclusive_set/ember_touch"') &&
      touchJson.includes('"primary_items": "#minecraft:enchantable/melee_weapon"') &&
      frostJson.includes('"minecraft:damage_protection"') &&
      frostJson.includes('"max_level": 4') &&
      tagTouch.includes('firecraft:ember_frost') &&
      tagFrost.includes('firecraft:ember_touch') &&
      java.includes('no pre-26.x Java registry call is generated') &&
      !java.includes('Registry.register') &&
      java.includes('Blockia enchantments:') &&
      mainJava.includes('ModEnchantments.register();') &&
      faLang.includes('enchantment.firecraft.ember_touch') &&
      faLang.includes('لمس اخگر') &&
      enLang.includes('Ember Touch');
    rmSync(exportDir, { recursive: true, force: true });

    const metrics = {
      ok:
        fixtureOk && graphMatchesJson && humanCopy && levelOk && levelUndoOk &&
        minCostOk && minCostUndoOk && effectOk && effectUndoOk && slotRejectOk &&
        slotAddOk && slotUndoOk && exclusiveRejectOk && asymOk && wasFixedOk &&
        asymUndoOk && rejectsOk && createdOk && duplicateOk && createUndoOk && exportOk,
      fixtureOk, graphMatchesJson, humanCopy, levelOk, levelUndoOk,
      minCostOk, minCostUndoOk, effectOk, effectUndoOk, slotRejectOk,
      slotAddOk, slotUndoOk, exclusiveRejectOk, asymOk, wasFixedOk,
      asymUndoOk, rejectsOk, createdOk, duplicateOk, createUndoOk, exportOk,
      graphData
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/enchant-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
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
