#!/usr/bin/env node
// Stage 20 gate: mob builder form over the Command Bus (attributes, hitbox,
// sounds, spawn rules, drops), exact-field Persian validation, spawn egg
// derivation, create/delete/undo flow and search coverage for mobs.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4405;
const MOB = 'ac111111-1111-4111-8111-111111111111';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--mob-demo'],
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
  const mobNode = async (uuid = MOB) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_golem');
      window.__blockiaApp.openScreen('mobs');
    });
    await page.locator('[data-testid="mob-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(350);

    const snap0 = await snapshot();
    const m0 = await mobNode();
    const fixtureOk =
      m0?.kind === 'mob' &&
      m0.nameFa === 'گولم اخگر' &&
      m0.nameEn === 'Ember Golem' &&
      m0.behavior === 'hostile' &&
      m0.maxHealth === 30 &&
      m0.attackDamage === 4.5 &&
      Math.abs(m0.movementSpeed - 0.24) < 0.0001 &&
      m0.armor === 2 &&
      Math.abs(m0.knockbackResistance - 0.15) < 0.0001 &&
      Math.abs(m0.width - 0.8) < 0.0001 &&
      Math.abs(m0.height - 2.1) < 0.0001 &&
      Math.abs(m0.eyeHeight - 1.8) < 0.0001 &&
      m0.ambientSound === 'minecraft:entity.zombie.ambient' &&
      m0.spawn.group === 'monster' &&
      m0.spawn.weight === 8 &&
      m0.spawn.minGroup === 1 &&
      m0.spawn.maxGroup === 2 &&
      m0.spawn.biomes.join(',') === 'minecraft:plains,minecraft:the_nether' &&
      m0.drops.length === 2 &&
      m0.drops[0].item === 'firecraft:ember_shard' &&
      m0.drops[1].chance === 0.5 &&
      snap0.validation.errors.length === 0;
    const text = await page.locator('[data-testid="mob-section"]').innerText();
    const humanCopy =
      text.includes('سازندهٔ موجود') &&
      text.includes('مشخصات اصلی') &&
      text.includes('تنظیمات بیشتر') &&
      text.includes('اسپاون توی دنیا') &&
      text.includes('دراپ‌ها') &&
      text.includes('تخم اسپاون') &&
      text.includes('رفتار موجود') &&
      text.includes('جان (سلامتی)') &&
      text.includes('بایوم‌های اسپاون');

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, {
        timeout: 6000,
        polling: 80
      });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').click();
      await waitRev(before);
    };
    const setInput = async (testid, value, wait = true) => {
      const before = await rev();
      await page.locator(`[data-testid="${testid}"]`).evaluate((el, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      }, value);
      if (wait) await waitRev(before);
    };

    // UI rejects out-of-range health in Persian at exact field without mutating.
    await setInput('mob-health', 0, false);
    await page.locator('[data-testid="mob-error-maxHealth"]').waitFor({ timeout: 6000 });
    const healthError = await page.locator('[data-testid="mob-error-maxHealth"]').innerText();
    const uiRejectOk = healthError.includes('جان') && (await mobNode()).maxHealth === 30;

    // Primary fields + single undo each.
    let before = await rev();
    await page.locator('[data-testid="mob-behavior"]').selectOption('neutral');
    await waitRev(before);
    const behaviorOk = (await mobNode()).behavior === 'neutral';
    await undoOne();
    const behaviorUndoOk = (await mobNode()).behavior === 'hostile';

    await setInput('mob-health', 42.5);
    const healthOk = (await mobNode()).maxHealth === 42.5;
    await undoOne();
    const healthUndoOk = (await mobNode()).maxHealth === 30;

    before = await rev();
    await page.locator('[data-testid="mob-name-fa"]').fill('گولم آتشین');
    await page.locator('[data-testid="mob-name-fa"]').blur();
    await waitRev(before);
    const renameOk = (await mobNode()).nameFa === 'گولم آتشین';
    await undoOne();
    const renameUndoOk = (await mobNode()).nameFa === 'گولم اخگر';

    // Advanced fields: attack/speed/armor/knockback/hitbox/eye/sounds + undo all.
    await page.locator('[data-testid="mob-advanced"]').click();
    await page.locator('[data-testid="mob-advanced-box"]').waitFor({ timeout: 4000 });
    await setInput('mob-attack', 6.5);
    await setInput('mob-speed', 0.31);
    await setInput('mob-armor', 4);
    await setInput('mob-knockback', 0.35);
    await setInput('mob-width', 1.1);
    await setInput('mob-height', 2.4);
    await setInput('mob-eye-height', 2.0);
    await setInput('mob-ambientSound', 'minecraft:entity.blaze.ambient');
    const adv = await mobNode();
    const advancedOk =
      adv.attackDamage === 6.5 &&
      Math.abs(adv.movementSpeed - 0.31) < 0.0001 &&
      adv.armor === 4 &&
      Math.abs(adv.knockbackResistance - 0.35) < 0.0001 &&
      Math.abs(adv.width - 1.1) < 0.0001 &&
      Math.abs(adv.height - 2.4) < 0.0001 &&
      Math.abs(adv.eyeHeight - 2.0) < 0.0001 &&
      adv.ambientSound === 'minecraft:entity.blaze.ambient';
    for (let i = 0; i < 8; i++) await undoOne();
    const advRestored = await mobNode();
    const advancedUndoOk =
      advRestored.attackDamage === 4.5 &&
      Math.abs(advRestored.movementSpeed - 0.24) < 0.0001 &&
      advRestored.armor === 2 &&
      Math.abs(advRestored.knockbackResistance - 0.15) < 0.0001 &&
      Math.abs(advRestored.width - 0.8) < 0.0001 &&
      Math.abs(advRestored.height - 2.1) < 0.0001 &&
      Math.abs(advRestored.eyeHeight - 1.8) < 0.0001 &&
      advRestored.ambientSound === 'minecraft:entity.zombie.ambient';

    // Texture ref clear + undo.
    before = await rev();
    await page.locator('[data-testid="mob-texture"]').selectOption('');
    await waitRev(before);
    const textureClearOk = (await mobNode()).textureRef === null;
    await undoOne();
    const textureUndoOk = (await mobNode()).textureRef === '33333333-3333-4333-8333-333333333333';

    // Spawn rules edit + undo all.
    before = await rev();
    await page.locator('[data-testid="mob-spawn-group"]').selectOption('creature');
    await waitRev(before);
    await setInput('mob-spawn-weight', 12);
    await setInput('mob-spawn-min', 2);
    await setInput('mob-spawn-max', 4);
    before = await rev();
    await page.locator('[data-testid="mob-spawn-biomes"]').fill('minecraft:plains, minecraft:desert');
    await page.locator('[data-testid="mob-spawn-biomes"]').blur();
    await waitRev(before);
    const sp = (await mobNode()).spawn;
    const spawnOk =
      sp.group === 'creature' &&
      sp.weight === 12 &&
      sp.minGroup === 2 &&
      sp.maxGroup === 4 &&
      sp.biomes.join(',') === 'minecraft:plains,minecraft:desert';
    for (let i = 0; i < 5; i++) await undoOne();
    const spRestored = (await mobNode()).spawn;
    const spawnUndoOk =
      spRestored.group === 'monster' &&
      spRestored.weight === 8 &&
      spRestored.minGroup === 1 &&
      spRestored.maxGroup === 2 &&
      spRestored.biomes.join(',') === 'minecraft:plains,minecraft:the_nether';

    // Drops edit/add/remove + exact undo chain.
    await setInput('mob-drop-chance-1', 25);
    await setInput('mob-drop-max-0', 3);
    before = await rev();
    await page.locator('[data-testid="mob-drop-add-item"]').selectOption('firecraft:ember_shard');
    await page.locator('[data-testid="mob-drop-add"]').click();
    await waitRev(before);
    const dropsAfterAdd = (await mobNode()).drops;
    before = await rev();
    await page.locator('[data-testid="mob-drop-remove-2"]').click();
    await waitRev(before);
    const dropsEditOk =
      dropsAfterAdd.length === 3 &&
      dropsAfterAdd[1].chance === 0.25 &&
      dropsAfterAdd[0].max === 3 &&
      (await mobNode()).drops.length === 2;
    await undoOne();
    const dropUndoRemoveOk = (await mobNode()).drops.length === 3;
    for (let i = 0; i < 3; i++) await undoOne();
    const dropsRestored = (await mobNode()).drops;
    const dropsUndoOk =
      dropsRestored.length === 2 &&
      dropsRestored[0].max === 2 &&
      dropsRestored[1].chance === 0.5;

    // Command Bus exact-field Persian rejections.
    const rejHealth = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'maxHealth', value: 0 } });
    const rejWidth = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'width', value: 0 } });
    const rejHeight = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'height', value: 9 } });
    const rejEye = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'eyeHeight', value: 9 } });
    const rejSpeed = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'movementSpeed', value: 9 } });
    const rejKb = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'knockbackResistance', value: 2 } });
    const rejSound = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'ambientSound', value: 'bad' } });
    const rejSpawn = await cmd({
      cmd: 'SetMobField',
      uuid: MOB,
      update: { field: 'spawn', value: { group: 'monster', weight: 0, minGroup: 1, maxGroup: 2, biomes: ['minecraft:plains'] } }
    });
    const rejBiome = await cmd({
      cmd: 'SetMobField',
      uuid: MOB,
      update: { field: 'spawn', value: { group: 'monster', weight: 8, minGroup: 1, maxGroup: 2, biomes: ['BAD BIOME'] } }
    });
    const rejDropItem = await cmd({
      cmd: 'SetMobField',
      uuid: MOB,
      update: { field: 'drops', value: [{ item: 'firecraft:ghost', min: 1, max: 1, chance: 1 }] }
    });
    const rejDropChance = await cmd({
      cmd: 'SetMobField',
      uuid: MOB,
      update: { field: 'drops', value: [{ item: 'firecraft:ember_shard', min: 1, max: 1, chance: 2 }] }
    });
    const rejTexture = await cmd({ cmd: 'SetMobField', uuid: MOB, update: { field: 'textureRef', value: 'missing' } });
    const rejEmptyName = await cmd({
      cmd: 'CreateMob',
      id: 'firecraft:no_name_mob',
      nameFa: '',
      nameEn: '',
      behavior: null,
      maxHealth: null,
      width: null,
      height: null,
      textureRef: null
    });
    const rejDup = await cmd({
      cmd: 'CreateMob',
      id: 'firecraft:ember_golem',
      nameFa: 'تکراری',
      nameEn: 'Dup',
      behavior: null,
      maxHealth: null,
      width: null,
      height: null,
      textureRef: null
    });
    const rejectsOk =
      !rejHealth.ok && rejHealth.error?.field === 'maxHealth' && rejHealth.error.messageFa.includes('جان') &&
      !rejWidth.ok && rejWidth.error?.field === 'width' &&
      !rejHeight.ok && rejHeight.error?.field === 'height' &&
      !rejEye.ok && rejEye.error?.field === 'eyeHeight' &&
      !rejSpeed.ok && rejSpeed.error?.field === 'movementSpeed' &&
      !rejKb.ok && rejKb.error?.field === 'knockbackResistance' &&
      !rejSound.ok && rejSound.error?.field === 'ambientSound' &&
      !rejSpawn.ok && rejSpawn.error?.field === 'spawn.weight' &&
      !rejBiome.ok && rejBiome.error?.field === 'spawn.biomes[0]' &&
      !rejDropItem.ok && rejDropItem.error?.field === 'drops[0].item' &&
      !rejDropChance.ok && rejDropChance.error?.field === 'drops[0].chance' &&
      !rejTexture.ok && rejTexture.error?.field === 'textureRef' &&
      !rejEmptyName.ok && rejEmptyName.error?.field === 'nameFa' &&
      !rejDup.ok && rejDup.error?.field === 'id' && rejDup.error.messageFa.includes('موجود');

    // Search API finds mobs by Persian name.
    const search = await api('/search', { query: 'گولم', kind: null });
    const searchOk = search.results.some((r) => r.id === 'firecraft:ember_golem' && r.kind === 'mob');

    // Objects panel creation with default attributes, then undo create.
    await page.evaluate(() => window.__blockiaApp.openScreen('objects'));
    await page.locator('[data-testid="new-mob"]').click();
    await page.locator('[data-testid="mob-create-card"]').waitFor({ timeout: 4000 });
    await page.locator('[data-testid="new-mob-fa"]').fill('دیو اخگر');
    await page.locator('[data-testid="new-mob-en"]').fill('Ember Imp');
    await page.locator('[data-testid="new-mob-id"]').fill('firecraft:ember_imp');
    before = await rev();
    await page.locator('[data-testid="create-mob-submit"]').click();
    await waitRev(before);
    await page.locator('[data-testid="mob-section"]').waitFor({ timeout: 5000 });
    const created = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
        (n) => n.kind === 'mob' && n.id === 'firecraft:ember_imp'
      ) ?? null
    );
    const headerText = await page.locator('[data-testid="mob-section"]').innerText();
    const createOk =
      !!created &&
      created.nameFa === 'دیو اخگر' &&
      created.behavior === 'neutral' &&
      created.maxHealth === 20 &&
      Math.abs(created.width - 0.6) < 0.0001 &&
      Math.abs(created.height - 1.8) < 0.0001 &&
      Math.abs(created.eyeHeight - 1.53) < 0.0001 &&
      created.spawn.group === 'creature' &&
      headerText.includes('ember_imp_spawn_egg');
    await undoOne();
    const createUndoOk = (await snapshot()).project.nodes[created?.uuid ?? ''] === undefined &&
      Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'mob').length === 1;

    // Duplicate creation in UI shows Persian error and does not add a mob.
    await page.evaluate(() => window.__blockiaApp.openScreen('objects'));
    await page.locator('[data-testid="new-mob"]').click();
    await page.locator('[data-testid="mob-create-card"]').waitFor({ timeout: 4000 });
    await page.locator('[data-testid="new-mob-fa"]').fill('گولم دوم');
    await page.locator('[data-testid="new-mob-en"]').fill('Second Golem');
    await page.locator('[data-testid="new-mob-id"]').fill('firecraft:ember_golem');
    await page.locator('[data-testid="create-mob-submit"]').click();
    await page.waitForFunction(() => {
      const el = document.querySelector('[data-testid="mob-create-card"] .field-error');
      return Boolean(el && el.textContent?.includes('قبلاً'));
    }, null, { timeout: 6000 });
    const dupUiText = await page.locator('[data-testid="mob-create-card"] .field-error').innerText();
    await page.waitForTimeout(120);
    const dupUiOk =
      dupUiText.includes('قبلاً') &&
      dupUiText.includes('موجود') &&
      Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'mob').length === 1;
    await page.locator('[data-testid="new-mob"]').click();

    // Delete from mob panel + undo restores all fields.
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_golem');
      window.__blockiaApp.openScreen('mobs');
    });
    await page.locator('[data-testid="mob-section"]').waitFor({ timeout: 5000 });
    before = await rev();
    await page.locator('[data-testid="mob-delete"]').click();
    await waitRev(before);
    const afterDelete = Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'mob').length;
    await undoOne();
    const restored = await mobNode();
    const deleteUndoOk = afterDelete === 0 && restored?.id === 'firecraft:ember_golem' && restored.maxHealth === 30;

    const metrics = {
      ok:
        fixtureOk && humanCopy && uiRejectOk && behaviorOk && behaviorUndoOk && healthOk &&
        healthUndoOk && renameOk && renameUndoOk && advancedOk && advancedUndoOk &&
        textureClearOk && textureUndoOk && spawnOk && spawnUndoOk && dropsEditOk &&
        dropUndoRemoveOk && dropsUndoOk && rejectsOk && searchOk && createOk &&
        createUndoOk && dupUiOk && deleteUndoOk,
      fixtureOk,
      humanCopy,
      uiRejectOk,
      behaviorOk,
      behaviorUndoOk,
      healthOk,
      healthUndoOk,
      renameOk,
      renameUndoOk,
      advancedOk,
      advancedUndoOk,
      textureClearOk,
      textureUndoOk,
      spawnOk,
      spawnUndoOk,
      dropsEditOk,
      dropUndoRemoveOk,
      dropsUndoOk,
      rejectsOk,
      searchOk,
      createOk,
      createUndoOk,
      dupUiOk,
      deleteUndoOk
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/mob-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    await browser.close();
    server.kill('SIGKILL');
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
