#!/usr/bin/env node
// Stage 12 gate: tool/weapon form over the Command Bus, custom tier presets,
// repair ingredient, bow/crossbow presets, Persian validation, attach/remove/undo.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4384;
const PICKAXE_PROFILE = 'b7777777-7777-4777-8777-777777777777';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--tools-demo'],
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
  const profile = async (uuid = PICKAXE_PROFILE) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('fireforge:ember_pickaxe');
      window.__blockiaApp.openScreen('item');
    });
    await page.locator('[data-testid="tool-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, {
        timeout: 6000,
        polling: 80
      });
    const setNumber = async (testid, value) => {
      const before = await rev();
      await page.locator(`[data-testid="${testid}"]`).evaluate((el, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      }, value);
      await waitRev(before);
    };

    const initial = await profile();
    const initialOk =
      initial.toolKind === 'pickaxe' &&
      initial.tier === 'diamond' &&
      initial.miningSpeed === 9.5 &&
      initial.durability === 1800 &&
      initial.enchantability === 18 &&
      initial.attackDamage === 1.5 &&
      Math.abs(initial.attackSpeed + 2.6) < 0.01 &&
      initial.repairIngredient === 'fireforge:ember_shard';
    const sectionText = await page.locator('[data-testid="tool-section"]').innerText();
    const persianExplanations =
      sectionText.includes('سرعت کنده‌کاری') &&
      sectionText.includes('سنگ ۴') &&
      sectionText.includes('دوام') &&
      sectionText.includes('چوب ۵۹') &&
      sectionText.includes('شانس جادویی') &&
      sectionText.includes('آسیب') &&
      sectionText.includes('سرعت حمله') &&
      sectionText.includes('تعمیر');

    // Kind preset -> sword.
    let before = await rev();
    await page.locator('[data-testid="tool-kind"]').selectOption('sword');
    await waitRev(before);
    const kindChangeOk = (await profile()).toolKind === 'sword';

    // Tier preset -> diamond resets material numbers in one transaction.
    before = await rev();
    await page.locator('[data-testid="tool-tier"]').selectOption('diamond');
    await waitRev(before);
    let p = await profile();
    const tierPresetOk =
      p.tier === 'diamond' && p.miningSpeed === 8 && p.durability === 1561 && p.enchantability === 10;

    await setNumber('tool-mining-speed', 12.5);
    const miningSpeedOk = (await profile()).miningSpeed === 12.5;
    await setNumber('tool-durability', 2200);
    const durabilityOk = (await profile()).durability === 2200;
    await setNumber('tool-enchantability', 25);
    const enchantOk = (await profile()).enchantability === 25;
    await setNumber('tool-damage', 4.5);
    const damageOk = (await profile()).attackDamage === 4.5;
    await setNumber('tool-speed', -2.2);
    const speedOk = Math.abs((await profile()).attackSpeed + 2.2) < 0.01;

    before = await rev();
    await page.locator('[data-testid="tool-repair"]').selectOption('minecraft:diamond');
    await waitRev(before);
    const repairChangeOk = (await profile()).repairIngredient === 'minecraft:diamond';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const repairUndoOk = (await profile()).repairIngredient === 'fireforge:ember_shard';

    // Command Bus rejects bad ranges/repair with Persian field errors.
    const badSpeed = await cmd({
      cmd: 'SetToolField',
      uuid: PICKAXE_PROFILE,
      update: { field: 'miningSpeed', value: 0 }
    });
    const badDurability = await cmd({
      cmd: 'SetToolField',
      uuid: PICKAXE_PROFILE,
      update: { field: 'durability', value: 0 }
    });
    const badEnchant = await cmd({
      cmd: 'SetToolField',
      uuid: PICKAXE_PROFILE,
      update: { field: 'enchantability', value: 101 }
    });
    const badDamage = await cmd({
      cmd: 'SetToolField',
      uuid: PICKAXE_PROFILE,
      update: { field: 'attackDamage', value: 99 }
    });
    const badAttackSpeed = await cmd({
      cmd: 'SetToolField',
      uuid: PICKAXE_PROFILE,
      update: { field: 'attackSpeed', value: 99 }
    });
    const badRepair = await cmd({
      cmd: 'SetToolField',
      uuid: PICKAXE_PROFILE,
      update: { field: 'repairIngredient', value: 'nope:missing' }
    });
    const validationRejects =
      !badSpeed.ok &&
      badSpeed.error?.field === 'miningSpeed' &&
      badSpeed.error.messageFa.includes('سرعت') &&
      !badDurability.ok &&
      badDurability.error?.field === 'durability' &&
      badDurability.error.messageFa.includes('دوام') &&
      !badEnchant.ok &&
      badEnchant.error?.field === 'enchantability' &&
      badEnchant.error.messageFa.includes('جادویی') &&
      !badDamage.ok &&
      badDamage.error?.field === 'attackDamage' &&
      badDamage.error.messageFa.includes('آسیب') &&
      !badAttackSpeed.ok &&
      badAttackSpeed.error?.field === 'attackSpeed' &&
      badAttackSpeed.error.messageFa.includes('سرعت حمله') &&
      !badRepair.ok &&
      badRepair.error?.field === 'repairIngredient' &&
      badRepair.error.messageFa.includes('تعمیر');

    // Bow preset: projectile note + durability/enchant/repair visible, mining/attack hidden.
    await page.evaluate(() => window.__blockiaApp.selectByRegistryId('fireforge:ember_bow'));
    await page.waitForTimeout(250);
    const bowText = await page.locator('[data-testid="tool-section"]').innerText();
    const bowPresetOk =
      (await profile('b9999999-9999-4999-8999-999999999999')).toolKind === 'bow' &&
      bowText.includes('کمان و تیرکمان') &&
      (await page.locator('[data-testid="tool-mining-speed"]').count()) === 0;
    before = await rev();
    await page.locator('[data-testid="tool-kind"]').selectOption('crossbow');
    await waitRev(before);
    const crossbowOk =
      (await profile('b9999999-9999-4999-8999-999999999999')).toolKind === 'crossbow';
    before = await rev();
    await page.locator('[data-testid="tool-kind"]').selectOption('bow');
    await waitRev(before);

    // Attach to a fresh item -> defaults -> delete -> undo restores.
    const created = await cmd({
      cmd: 'CreateItem',
      id: 'fireforge:new_blade',
      nameFa: 'تیغهٔ تازه',
      nameEn: 'New Blade',
      maxStack: null
    });
    const bladeUuid = created.outcome?.createdNodes?.[0];
    await page.reload({ waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('fireforge:new_blade');
      window.__blockiaApp.openScreen('item');
    });
    await page.locator('[data-testid="tool-attach"]').waitFor({ timeout: 5000 });
    before = await rev();
    await page.locator('[data-testid="tool-attach"]').click();
    await waitRev(before);
    const attached = await page.evaluate(
      (uuid) =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
          (n) => n.kind === 'tool_profile' && n.itemUuid === uuid
        ) ?? null,
      bladeUuid
    );
    const attachDefaultsOk =
      !!attached &&
      attached.toolKind === 'pickaxe' &&
      attached.tier === 'iron' &&
      attached.durability === 250 &&
      attached.repairIngredient === 'minecraft:iron_ingot';
    before = await rev();
    await page.locator('[data-testid="tool-remove"]').click();
    await waitRev(before);
    const removed = await page.evaluate(
      (uuid) =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'tool_profile' && n.itemUuid === uuid
        ),
      bladeUuid
    );
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const restored = await page.evaluate(
      (uuid) =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'tool_profile' && n.itemUuid === uuid
        ),
      bladeUuid
    );
    const attachFlowOk = !!bladeUuid && attachDefaultsOk && !removed && restored;

    const ok =
      initialOk &&
      persianExplanations &&
      kindChangeOk &&
      tierPresetOk &&
      miningSpeedOk &&
      durabilityOk &&
      enchantOk &&
      damageOk &&
      speedOk &&
      repairChangeOk &&
      repairUndoOk &&
      validationRejects &&
      bowPresetOk &&
      crossbowOk &&
      attachFlowOk;

    const metrics = {
      ok,
      initialOk,
      persianExplanations,
      kindChangeOk,
      tierPresetOk,
      miningSpeedOk,
      durabilityOk,
      enchantOk,
      damageOk,
      speedOk,
      repairChangeOk,
      repairUndoOk,
      validationRejects,
      bowPresetOk,
      crossbowOk,
      attachFlowOk,
      initial
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/tools-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!ok) process.exitCode = 1;
  } finally {
    await browser.close();
    server.kill();
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
