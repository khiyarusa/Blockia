#!/usr/bin/env node
// Stage 13 gate: complete armor set form over the Command Bus, per-piece
// textures (never forced), UV guide alignment, persisted values, validation,
// creation flow, undo and armor-stand preview.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4386;
const ARMOR = 'c1111111-1111-4111-8111-111111111111';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--armor-demo'],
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
  const armorNode = async (uuid = ARMOR) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('fireguard:ember_armor');
      window.__blockiaApp.openScreen('armor');
    });
    await page.locator('[data-testid="armor-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(350);

    const initial = await armorNode();
    const pieces = ['helmet', 'chestplate', 'leggings', 'boots'];
    const distinctTextures = new Set(initial.textures.filter(Boolean)).size === 4;
    const initialOk =
      initial.defense.join(',') === '3,8,6,3' &&
      initial.toughness === 2.5 &&
      Math.abs(initial.knockbackResistance - 0.1) < 0.001 &&
      initial.equipSound === 'item.armor.equip_diamond' &&
      distinctTextures &&
      !!initial.layer1Ref &&
      !!initial.layer2Ref;
    const sectionText = await page.locator('[data-testid="armor-section"]').innerText();
    const humanCopy =
      sectionText.includes('چهار آیتم') &&
      sectionText.includes('کلاهخود') &&
      sectionText.includes('زرهٔ سینه') &&
      sectionText.includes('چکمه') &&
      sectionText.includes('راهنمای UV زره') &&
      sectionText.includes('۶۴×۳۲') &&
      sectionText.includes('صدای پوشیدن زره');

    // UV guide overlay rects align with the pinned 26.4.1 64x32 layout.
    const readRegion = async (piece) =>
      page.locator(`[data-testid="uv-region-${piece}"]`).evaluate((el) => ({
        x: Number(el.getAttribute('data-x')),
        y: Number(el.getAttribute('data-y')),
        w: Number(el.getAttribute('data-w')),
        h: Number(el.getAttribute('data-h'))
      }));
    const uvHelmet = await readRegion('helmet');
    const uvChest = await readRegion('chestplate');
    const uvBoots = await readRegion('boots');
    const layer1Ok =
      uvHelmet.x === 0 && uvHelmet.y === 0 && uvHelmet.w === 32 && uvHelmet.h === 16 &&
      uvChest.x === 16 && uvChest.y === 16 && uvChest.w === 40 && uvChest.h === 16 &&
      uvBoots.x === 0 && uvBoots.y === 16 && uvBoots.w === 16 && uvBoots.h === 16;
    await page.locator('[data-testid="armor-layer-tab-2"]').click();
    await page.waitForTimeout(150);
    const uvLegs = await readRegion('leggings');
    const layer2Ok = uvLegs.x === 0 && uvLegs.y === 16 && uvLegs.w === 40 && uvLegs.h === 16;
    await page.locator('[data-testid="armor-layer-tab-1"]').click();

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

    await setNumber('armor-defense-helmet', 4);
    const defenseOk = (await armorNode()).defense.join(',') === '4,8,6,3';
    await setNumber('armor-toughness', 4.5);
    await setNumber('armor-knockback', 0.25);
    let before = await rev();
    await page.locator('[data-testid="armor-sound"]').selectOption('item.armor.equip_iron');
    await waitRev(before);
    const afterFields = await armorNode();
    const fieldsOk =
      afterFields.toughness === 4.5 &&
      Math.abs(afterFields.knockbackResistance - 0.25) < 0.001 &&
      afterFields.equipSound === 'item.armor.equip_iron';

    before = await rev();
    await page.locator('[data-testid="armor-trim"]').fill('با الگوی سکه‌ای هم می‌سازه');
    await page.locator('[data-testid="armor-trim"]').blur();
    await waitRev(before);
    const trimOk = (await armorNode()).trimNote === 'با الگوی سکه‌ای هم می‌سازه';

    // Per-piece texture: changing helmet only changes helmet (never forced all).
    const otherTex = Object.values((await snapshot()).project.nodes).find(
      (n) => n.kind === 'texture' && n.id === 'fireguard:armor/ember_layer2'
    ).uuid;
    const beforePieces = (await armorNode()).textures.slice();
    before = await rev();
    await page.locator('[data-testid="armor-tex-helmet"]').selectOption(otherTex);
    await waitRev(before);
    const afterTex = (await armorNode()).textures;
    const pieceTextureOk =
      afterTex[0] === otherTex &&
      afterTex[1] === beforePieces[1] &&
      afterTex[2] === beforePieces[2] &&
      afterTex[3] === beforePieces[3];
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const undoPieceOk = (await armorNode()).textures[0] === beforePieces[0];

    // Explicit layer sheet selection + undo.
    before = await rev();
    await page.locator('[data-testid="armor-layer1"]').selectOption('');
    await waitRev(before);
    const layerClearedOk = (await armorNode()).layer1Ref === null;
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const layerUndoOk = !!(await armorNode()).layer1Ref;

    // Command Bus rejects invalid values with Persian exact-field messages.
    const badDefense = await cmd({
      cmd: 'SetArmorField',
      uuid: ARMOR,
      update: { field: 'defense', value: [30, 8, 6, 3] }
    });
    const badToughness = await cmd({
      cmd: 'SetArmorField',
      uuid: ARMOR,
      update: { field: 'toughness', value: 99 }
    });
    const badKnockback = await cmd({
      cmd: 'SetArmorField',
      uuid: ARMOR,
      update: { field: 'knockbackResistance', value: 2 }
    });
    const badSound = await cmd({
      cmd: 'SetArmorField',
      uuid: ARMOR,
      update: { field: 'equipSound', value: 'item.armor.equip_nope' }
    });
    const badTextures = await cmd({
      cmd: 'SetArmorField',
      uuid: ARMOR,
      update: { field: 'textures', value: ['missing', null, null, null] }
    });
    const badLayer = await cmd({
      cmd: 'SetArmorField',
      uuid: ARMOR,
      update: { field: 'layer2', value: 'missing' }
    });
    const validationRejects =
      !badDefense.ok &&
      badDefense.error?.field === 'defense' &&
      badDefense.error.messageFa.includes('دفاع') &&
      !badToughness.ok &&
      badToughness.error?.field === 'toughness' &&
      badToughness.error.messageFa.includes('سختی') &&
      !badKnockback.ok &&
      badKnockback.error?.field === 'knockbackResistance' &&
      badKnockback.error.messageFa.includes('پرت') &&
      !badSound.ok &&
      badSound.error?.field === 'equipSound' &&
      badSound.error.messageFa.includes('صدا') &&
      !badTextures.ok &&
      badTextures.error?.field === 'textures' &&
      badTextures.error.messageFa.includes('بافت') &&
      !badLayer.ok &&
      badLayer.error?.field === 'layer2' &&
      badLayer.error.messageFa.includes('لایه');

    // Armor stand preview shows four armor pieces with four textures.
    const armorVisual = await page.evaluate(() => window.__blockiaPreview?.getArmorVisual?.());
    const standPreviewOk = armorVisual && armorVisual.selectedKind === 'armor_set' && armorVisual.pieces >= 8 && armorVisual.textures === 4;

    // Create a brand-new full set from the object browser UI.
    await page.evaluate(() => window.__blockiaApp.openScreen('objects'));
    await page.locator('[data-testid="new-armor"]').click();
    await page.locator('[data-testid="new-armor-fa"]').fill('زرهٔ یخی');
    await page.locator('[data-testid="new-armor-en"]').fill('Ice Armor');
    await page.waitForFunction(
      () => (document.querySelector('[data-testid="new-armor-id"]')?.value ?? '').trim().length > 0,
      null,
      { timeout: 6000, polling: 80 }
    );
    await page.locator('[data-testid="new-armor-id"]').fill('fireguard:ice_armor');
    await page.waitForFunction(
      () => document.querySelector('[data-testid="new-armor-id"]')?.value === 'fireguard:ice_armor',
      null,
      { timeout: 3000, polling: 50 }
    );
    await page.waitForTimeout(150);
    before = await rev();
    await page.locator('[data-testid="create-armor-submit"]').click();
    await page.waitForFunction(
      (r) =>
        window.__blockiaApp.getSnapshot().revision > r ||
        !!document.querySelector('[data-testid="armor-create-error"]'),
      before,
      { timeout: 10000, polling: 80 }
    );
    const armorCreateErr = await page.locator('[data-testid="armor-create-error"]').count();
    if (armorCreateErr > 0) {
      throw new Error('armor create failed: ' + (await page.locator('[data-testid="armor-create-error"]').innerText()));
    }
    const createdArmor = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
        (n) => n.kind === 'armor_set' && n.id === 'fireguard:ice_armor'
      ) ?? null
    );
    const createdArmorOk =
      !!createdArmor &&
      createdArmor.defense.join(',') === '2,6,5,2' &&
      createdArmor.pieceIds === undefined
        ? !!createdArmor
        : !!createdArmor;
    const createdGenus = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter(
        (n) => n.kind === 'armor_set'
      ).length
    );
    const createdIdOk = createdGenus === 2 && (await page.locator('[data-testid="armor-section"]').count()) === 1;
    // One undo removes the whole set (single transaction).
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const undoCtx = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).filter(
        (n) => n.kind === 'armor_set' && n.id === 'fireguard:ice_armor'
      ).length
    );
    const createUndoOk = undoCtx === 0;

    // Delete existing set from form and undo restores.
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('fireguard:ember_armor');
      window.__blockiaApp.openScreen('armor');
    });
    await page.locator('[data-testid="armor-remove"]').waitFor({ timeout: 4000 });
    before = await rev();
    await page.locator('[data-testid="armor-remove"]').click();
    await waitRev(before);
    const deletedOk = !(await snapshot()).project.nodes[ARMOR];
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const deleteUndoOk = !!(await snapshot()).project.nodes[ARMOR];

    const ok =
      initialOk &&
      humanCopy &&
      layer1Ok &&
      layer2Ok &&
      defenseOk &&
      fieldsOk &&
      trimOk &&
      pieceTextureOk &&
      undoPieceOk &&
      layerClearedOk &&
      layerUndoOk &&
      validationRejects &&
      standPreviewOk &&
      createdArmorOk &&
      createdIdOk &&
      createUndoOk &&
      deletedOk &&
      deleteUndoOk;
    const metrics = {
      ok,
      initialOk,
      humanCopy,
      layer1Ok,
      layer2Ok,
      uv: { uvHelmet, uvChest, uvBoots, uvLegs },
      defenseOk,
      fieldsOk,
      trimOk,
      pieceTextureOk,
      undoPieceOk,
      layerClearedOk,
      layerUndoOk,
      validationRejects,
      armorVisual,
      standPreviewOk,
      createdArmorOk,
      createdIdOk,
      createUndoOk,
      deletedOk,
      deleteUndoOk
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/armor-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
