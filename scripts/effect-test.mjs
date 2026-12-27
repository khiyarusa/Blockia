#!/usr/bin/env node
// Stage 28 gate: effect form (category/color, attribute modifier + Persian
// operation explanation, periodic tick sentence, icon texture workflow,
// brewing recipe), Persian rejects, undo, create/duplicate, exported Java/data.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4421;
const exportDir = '/tmp/blockia-effect-export';
const WARM = 'b1111111-1111-4111-8111-111111111111';
const SCORCH = 'b1222222-2222-4222-8222-222222222222';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--effect-demo'],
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
  const node = async (uuid = WARM) => (await snapshot()).project.nodes[uuid];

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
    const warm0 = snap0.project.nodes[WARM];
    const scorch0 = snap0.project.nodes[SCORCH];
    const fixtureOk =
      warm0.kind === 'effect' &&
      warm0.category === 'beneficial' &&
      warm0.color === '#ff8a3c' &&
      warm0.attribute === 'max_health' &&
      warm0.modifierAmount === 4 &&
      warm0.modifierOperation === 'add_value' &&
      warm0.tickAction === 'heal' &&
      warm0.tickAmount === 1 &&
      warm0.tickIntervalTicks === 10 &&
      warm0.durationSeconds === 30 &&
      warm0.iconTextureRef === '33333333-3333-4333-8333-333333333333' &&
      warm0.brewBasePotion === 'minecraft:awkward' &&
      warm0.brewReagent === 'firecraft:ember_shard' &&
      scorch0.category === 'harmful' &&
      scorch0.tickAction === 'harm' &&
      scorch0.iconTextureRef === null &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0;

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_warmth');
      window.__blockiaApp.openScreen('effects');
    });
    await page.locator('[data-testid="effect-modifier-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(200);
    const sectionText = await page.locator('[data-testid="effect-section"]').innerText();
    const opHint0 = await page.locator('[data-testid="effect-operation-hint"]').innerText();
    const tickSentence0 = await page.locator('[data-testid="effect-tick-sentence"]').innerText();
    const iconText = await page.locator('[data-testid="effect-icon-section"]').innerText();
    const brewText = await page.locator('[data-testid="effect-brew-note"]').innerText();
    const humanCopy =
      sectionText.includes('روش اعمال تغییر') &&
      sectionText.includes('ویژگی متأثر') &&
      sectionText.includes('جملهٔ دوره‌ای افکت') &&
      sectionText.includes('آیکون افکت') &&
      opHint0.includes('۴ واحد مستقیم') &&
      tickSentence0.includes('هر ۰٫۵ ثانیه') &&
      tickSentence0.includes('۱ جان ترمیم می‌شه') &&
      iconText.includes('بافت آیکون') &&
      iconText.includes('ساخت بافت آیکون') &&
      brewText.includes('معجون این افکت درست می‌شه') &&
      !sectionText.includes('undefined');

    const iconCanvasVisible = await page.locator('[data-testid="effect-icon-preview"] canvas').count();
    const iconOk = iconCanvasVisible === 1;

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

    // Modifier operation explanation changes in Persian and persists + undo.
    let before = await rev();
    await page.locator('[data-testid="effect-operation"]').selectOption('add_multiplied_total');
    await waitRev(before);
    const opHint1 = await page.locator('[data-testid="effect-operation-hint"]').innerText();
    const opOk =
      (await node()).modifierOperation === 'add_multiplied_total' &&
      opHint1.includes('مقدار نهایی') &&
      opHint1.includes('۲۰٪ بیشتر از کل');
    await undoOne();
    const opUndoOk = (await node()).modifierOperation === 'add_value';

    before = await rev();
    await page.locator('[data-testid="effect-attribute"]').selectOption('movement_speed');
    await waitRev(before);
    const attrOk = (await node()).attribute === 'movement_speed';
    await undoOne();
    const attrUndoOk = (await node()).attribute === 'max_health';

    await setInput('effect-amount', 0.35);
    const amountOk = Math.abs((await node()).modifierAmount - 0.35) < 0.0001;
    await undoOne();
    const amountUndoOk = (await node()).modifierAmount === 4;

    // Tick sentence edits: action + interval + amount.
    before = await rev();
    await page.locator('[data-testid="effect-tick-action"]').selectOption('harm');
    await waitRev(before);
    const harmSentence = await page.locator('[data-testid="effect-tick-sentence"]').innerText();
    const tickActionOk =
      (await node()).tickAction === 'harm' && harmSentence.includes('آسیب جادویی');
    await undoOne();
    const tickActionUndoOk = (await node()).tickAction === 'heal';

    await setInput('effect-tick-interval', 15);
    const tickIntervalSentence = await page.locator('[data-testid="effect-tick-sentence"]').innerText();
    const tickIntervalOk =
      (await node()).tickIntervalTicks === 15 &&
      tickIntervalSentence.includes('هر ۰٫۷۵ ثانیه');
    await undoOne();
    const tickIntervalUndoOk = (await node()).tickIntervalTicks === 10;

    await setInput('effect-tick-amount', 2.5);
    const tickAmountOk = (await node()).tickAmount === 2.5;
    await undoOne();
    const tickAmountUndoOk = (await node()).tickAmount === 1;

    await setInput('effect-duration', 45);
    const durationOk = (await node()).durationSeconds === 45;
    await undoOne();
    const durationUndoOk = (await node()).durationSeconds === 30;

    await setInput('effect-color', '#00ff88');
    const colorOk = (await node()).color === '#00ff88';
    await undoOne();
    const colorUndoOk = (await node()).color === '#ff8a3c';

    // Icon tile workflow: create icon texture -> attached -> painter link -> undo.
    before = await rev();
    await page.locator('[data-testid="effect-icon-create"]').evaluate((el) => el.click());
    await waitRev(before);
    const snapIcon = await snapshot();
    const warmAfterIcon = snapIcon.project.nodes[WARM];
    const newIconTex = snapIcon.project.nodes[warmAfterIcon.iconTextureRef];
    const iconCreateOk =
      newIconTex?.kind === 'texture' &&
      newIconTex.id === 'firecraft:effect_ember_warmth_icon' &&
      newIconTex.size === 16 &&
      warmAfterIcon.iconTextureRef !== '33333333-3333-4333-8333-333333333333' &&
      newIconTex.provenance !== null;
    await undoOne();
    const iconAttachUndoOk =
      (await node()).iconTextureRef === '33333333-3333-4333-8333-333333333333';
    await undoOne();
    const iconCreateUndoOk = !(await snapshot()).project.nodes[newIconTex.uuid];

    // Clearing icon shows fallback swatch; undo restores texture.
    before = await rev();
    await page.locator('[data-testid="effect-icon-select"]').selectOption('');
    await waitRev(before);
    const fallbackShown = await page.locator('[data-testid="effect-icon-fallback"]').count();
    const iconClearOk = (await node()).iconTextureRef === null && fallbackShown === 1;
    await undoOne();
    const iconClearUndoOk =
      (await node()).iconTextureRef === '33333333-3333-4333-8333-333333333333';

    // Brewing edit: change base/reagent + undo; note updates.
    await setInput('effect-brew-reagent', 'minecraft:glistering_melon_slice');
    const brewOk = (await node()).brewReagent === 'minecraft:glistering_melon_slice';
    await undoOne();
    const brewUndoOk = (await node()).brewReagent === 'firecraft:ember_shard';

    // API rejects in Persian at exact fields.
    const rejects = await Promise.all([
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'color', value: 'orange' } }),
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'modifierAmount', value: 0 } }),
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'tickAmount', value: 0 } }),
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'tickIntervalTicks', value: 0 } }),
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'durationSeconds', value: 0 } }),
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'iconTextureRef', value: 'missing' } }),
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'brewReagent', value: 'firecraft:missing_item' } }),
      cmd({ cmd: 'SetEffectField', uuid: WARM, update: { field: 'brewBasePotion', value: 'BAD POTION' } })
    ]);
    const rejectsOk =
      !rejects[0].ok && rejects[0].error?.field === 'color' && rejects[0].error.messageFa.includes('رنگ') &&
      !rejects[1].ok && rejects[1].error?.field === 'modifierAmount' && rejects[1].error.messageFa.includes('ویژگی') &&
      !rejects[2].ok && rejects[2].error?.field === 'tickAmount' && rejects[2].error.messageFa.includes('دوره‌ای') &&
      !rejects[3].ok && rejects[3].error?.field === 'tickIntervalTicks' && rejects[3].error.messageFa.includes('فاصله') &&
      !rejects[4].ok && rejects[4].error?.field === 'durationSeconds' && rejects[4].error.messageFa.includes('مدت') &&
      !rejects[5].ok && rejects[5].error?.field === 'iconTextureRef' && rejects[5].error.messageFa.includes('آیکون') &&
      !rejects[6].ok && rejects[6].error?.field === 'brewReagent' && rejects[6].error.messageFa.includes('پیدا نشد') &&
      !rejects[7].ok && rejects[7].error?.field === 'brewBasePotion' && rejects[7].error.messageFa.includes('پایه');

    // Create effect -> duplicate refusal -> undo.
    const created = await cmd({
      cmd: 'CreateEffect', id: 'firecraft:test_effect', nameFa: 'افکت تست', nameEn: 'Test Effect', category: 'neutral'
    });
    const createdUuid = created.outcome?.createdNodes?.[0];
    const snapCreated = await snapshot();
    const createdOk =
      created.ok &&
      snapCreated.project.nodes[createdUuid]?.category === 'neutral' &&
      snapCreated.project.nodes[createdUuid]?.color === '#ff8a3c' &&
      snapCreated.project.nodes[createdUuid]?.modifierAmount === 4;
    const duplicate = await cmd({
      cmd: 'CreateEffect', id: 'firecraft:test_effect', nameFa: 'تکراری', nameEn: 'Dup', category: 'harmful'
    });
    const duplicateOk = !duplicate.ok && duplicate.error?.field === 'id' && duplicate.error.messageFa.includes('شناسه');
    const undoRes = await api('/undo', {});
    const createUndoOk = undoRes.ok && !(await snapshot()).project.nodes[createdUuid];

    // Exported files: Java effect classes (tick code + attributes), registry,
    // two icon PNGs, brewing recipe, lang keys.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const read = (rel) => (existsSync(resolve(exportDir, rel)) ? readFileSync(resolve(exportDir, rel), 'utf8') : '');
    const warmJava = read('src/main/java/com/blockia/firecraft/effect/EmberWarmthEffect.java');
    const scorchJava = read('src/main/java/com/blockia/firecraft/effect/EmberScorchEffect.java');
    const modEffects = read('src/main/java/com/blockia/firecraft/registry/ModEffects.java');
    const mainJava = read('src/main/java/com/blockia/firecraft/FirecraftMod.java');
    const brew = read('src/main/resources/data/firecraft/recipe/brewing/potion_ember_warmth.json');
    const faLang = read('src/main/resources/assets/firecraft/lang/fa_ir.json');
    const warmPngPath = resolve(exportDir, 'src/main/resources/assets/firecraft/textures/mob_effect/ember_warmth.png');
    const scorchPngPath = resolve(exportDir, 'src/main/resources/assets/firecraft/textures/mob_effect/ember_scorch.png');
    const warmPng = existsSync(warmPngPath) ? readFileSync(warmPngPath) : Buffer.alloc(0);
    const scorchPng = existsSync(scorchPngPath) ? readFileSync(scorchPngPath) : Buffer.alloc(0);
    const pngOk = (b) => b.length > 20 && b[0] === 0x89 && b[1] === 0x50 && b[2] === 0x4e && b[3] === 0x47;
    const exportOk =
      exported.ok &&
      warmJava.includes('super(MobEffectCategory.BENEFICIAL, 0xFF8A3C);') &&
      warmJava.includes('Attributes.MAX_HEALTH') &&
      warmJava.includes('AttributeModifier.Operation.ADD_VALUE') &&
      warmJava.includes('entity.heal(1.00f);') &&
      warmJava.includes('duration % 10 == 0') &&
      scorchJava.includes('super(MobEffectCategory.HARMFUL, 0xC22A1A);') &&
      scorchJava.includes('entity.hurtServer(level, level.damageSources().magic(), 2.00f);') &&
      modEffects.includes('Registry.registerForHolder(BuiltInRegistries.MOB_EFFECT, FirecraftMod.id("ember_warmth"), new EmberWarmthEffect());') &&
      modEffects.includes('new Potion("ember_warmth", new MobEffectInstance(EMBER_WARMTH, 600, 0))') &&
      modEffects.includes('Blockia effects:') &&
      mainJava.includes('ModEffects.register();') &&
      brew.includes('"type": "minecraft:brewing"') &&
      brew.includes('"potion": "firecraft:ember_warmth"') &&
      brew.includes('"item": "firecraft:ember_shard"') &&
      brew.includes('"potions": "minecraft:awkward"') &&
      pngOk(warmPng) &&
      pngOk(scorchPng) &&
      !warmPng.equals(scorchPng) &&
      faLang.includes('effect.firecraft.ember_warmth') &&
      faLang.includes('potion.firecraft.ember_warmth') &&
      faLang.includes('گرمای اخگر');
    rmSync(exportDir, { recursive: true, force: true });

    const metrics = {
      ok:
        fixtureOk && humanCopy && iconOk && opOk && opUndoOk && attrOk && attrUndoOk &&
        amountOk && amountUndoOk && tickActionOk && tickActionUndoOk && tickIntervalOk &&
        tickIntervalUndoOk && tickAmountOk && tickAmountUndoOk && durationOk && durationUndoOk &&
        colorOk && colorUndoOk && iconCreateOk && iconAttachUndoOk && iconCreateUndoOk &&
        iconClearOk && iconClearUndoOk && brewOk && brewUndoOk && rejectsOk &&
        createdOk && duplicateOk && createUndoOk && exportOk,
      fixtureOk, humanCopy, iconOk, opOk, opUndoOk, attrOk, attrUndoOk,
      amountOk, amountUndoOk, tickActionOk, tickActionUndoOk, tickIntervalOk,
      tickIntervalUndoOk, tickAmountOk, tickAmountUndoOk, durationOk, durationUndoOk,
      colorOk, colorUndoOk, iconCreateOk, iconAttachUndoOk, iconCreateUndoOk,
      iconClearOk, iconClearUndoOk, brewOk, brewUndoOk, rejectsOk,
      createdOk, duplicateOk, createUndoOk, exportOk,
      opHint0, tickSentence0, harmfulSentence: harmSentence, tickIntervalSentence
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/effect-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
