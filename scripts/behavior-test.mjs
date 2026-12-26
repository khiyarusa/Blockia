#!/usr/bin/env node
// Stage 23 gate: behavior sentence builder, «اول این، بعد این» priority reorder,
// tame/breed/ride presets, Persian invalid-combo errors, undo per transaction.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync, rmSync, readFileSync, existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4410;
const exportDir = '/tmp/blockia-behavior-export';
const GOLEM = 'ac111111-1111-4111-8111-111111111111';
const SHEEP = 'ac222222-2222-4222-8222-222222222222';
const HOUND = 'ac333333-3333-4333-8333-333333333333';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--behavior-demo'],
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
  const mobNode = async (uuid = HOUND) => (await snapshot()).project.nodes[uuid];

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    const snap0 = await snapshot();
    const golem0 = snap0.project.nodes[GOLEM];
    const sheep0 = snap0.project.nodes[SHEEP];
    const hound0 = snap0.project.nodes[HOUND];
    const fixtureOk =
      Object.keys(snap0.project.nodes).length >= 7 &&
      sheep0.behavior === 'passive' &&
      golem0.behavior === 'hostile' &&
      golem0.sentences.length === 2 &&
      golem0.sentences[0].trigger === 'player_near' &&
      golem0.sentences[0].action === 'attack' &&
      hound0.tameable === true &&
      hound0.breedable === true &&
      hound0.rideable === true &&
      hound0.tameItem === 'firecraft:ember_shard' &&
      hound0.sentences.length === 3 &&
      hound0.sentences.map((s) => s.action).join(',') === 'move_toward,follow_item,controlled_ride' &&
      snap0.validation.errors.length === 0;

    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_hound');
      window.__blockiaApp.openScreen('mobs');
    });
    await page.locator('[data-testid="mob-behavior-section"]').waitFor({ timeout: 5000 });
    await page.locator('[data-testid="mob-behavior-section"]').scrollIntoViewIfNeeded();
    await page.waitForTimeout(250);
    const sectionText = await page.locator('[data-testid="mob-behavior-section"]').innerText();
    const humanCopy =
      sectionText.includes('جمله‌های رفتاری (اول این، بعد این)') &&
      sectionText.includes('کِی اتفاق بیفته؟') &&
      sectionText.includes('چیکار کنه؟') &&
      sectionText.includes('شرط اضافه') &&
      sectionText.includes('رام‌شدنی') &&
      sectionText.includes('تولیدمثل') &&
      sectionText.includes('قابل سواری') &&
      sectionText.includes('اولویت بیشتری') &&
      !sectionText.includes('undefined');

    const order0 = await page.locator('[data-testid="mob-sentence-order"]').innerText();
    const priorityVisibleBefore = order0.includes('به سمتش برو') && order0.indexOf('به سمتش برو') < order0.indexOf('دنبالش برو');

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').click();
      await waitRev(before);
    };

    // Reorder priority visibly: move second sentence up to first; undo restores.
    let before = await rev();
    await page.locator('[data-testid="mob-sentence-up-1"]').click();
    await waitRev(before);
    const afterUp = await mobNode();
    const orderUp = await page.locator('[data-testid="mob-sentence-order"]').innerText();
    const reorderOk =
      afterUp.sentences.map((s) => s.action).join(',') === 'follow_item,move_toward,controlled_ride' &&
      orderUp.includes('دنبالش برو') &&
      orderUp.indexOf('دنبالش برو') < orderUp.indexOf('به سمتش برو');
    await undoOne();
    const reorderUndoOk =
      (await mobNode()).sentences.map((s) => s.action).join(',') === 'move_toward,follow_item,controlled_ride';

    // Invalid combo with required item missing: Persian error in UI, no state change.
    await page.locator('[data-testid="mob-sentence-trigger"]').selectOption('player_holds_item');
    await page.waitForTimeout(120);
    const actionOptions = await page.locator('[data-testid="mob-sentence-action"] option').allInnerTexts();
    const actionFiltered = actionOptions.length === 1 && actionOptions[0].includes('دنبالش برو');
    await page.locator('[data-testid="mob-sentence-item"]').evaluate((el) => {
      el.value = '';
      el.dispatchEvent(new Event('input', { bubbles: true }));
    });
    const beforeErr = await rev();
    await page.locator('[data-testid="mob-sentence-add"]').click();
    await page.locator('[data-testid="mob-sentence-error"]').waitFor({ timeout: 5000 });
    const itemErr = await page.locator('[data-testid="mob-sentence-error"]').innerText();
    const missingItemUiOk =
      (await rev()) === beforeErr && itemErr.includes('آیتم') && (await mobNode()).sentences.length === 3;

    // Fill item and add sentence through UI + undo.
    await page.locator('[data-testid="mob-sentence-item"]').evaluate((el) => {
      el.value = 'firecraft:ember_shard';
      el.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await page.locator('[data-testid="mob-sentence-radius"]').evaluate((el) => {
      el.value = '10';
      el.dispatchEvent(new Event('input', { bubbles: true }));
    });
    before = await rev();
    await page.locator('[data-testid="mob-sentence-add"]').click();
    await waitRev(before);
    const afterAdd = await mobNode();
    const addSentenceOk =
      afterAdd.sentences.length === 4 &&
      afterAdd.sentences[3].trigger === 'player_holds_item' &&
      afterAdd.sentences[3].action === 'follow_item' &&
      afterAdd.sentences[3].item === 'firecraft:ember_shard' &&
      afterAdd.sentences[3].radius === 10;
    await undoOne();
    const addUndoOk = (await mobNode()).sentences.length === 3;

    // Condition + cooldown sentence: trigger night -> action auto wake_and_wander.
    await page.locator('[data-testid="mob-sentence-trigger"]').selectOption('night');
    await page.waitForTimeout(100);
    const nightAction = await page.locator('[data-testid="mob-sentence-action"]').inputValue();
    await page.locator('[data-testid="mob-sentence-condition"]').selectOption('night_only');
    await page.locator('[data-testid="mob-sentence-cooldown"]').evaluate((el) => {
      el.value = '2.5';
      el.dispatchEvent(new Event('input', { bubbles: true }));
    });
    before = await rev();
    await page.locator('[data-testid="mob-sentence-add"]').click();
    await waitRev(before);
    const nightSentence = (await mobNode()).sentences[3];
    const nightOk =
      nightAction === 'wake_and_wander' &&
      nightSentence?.trigger === 'night' &&
      nightSentence?.condition === 'night_only' &&
      nightSentence?.cooldownSecs === 2.5;

    // Remove sentence + undo.
    before = await rev();
    await page.locator('[data-testid="mob-sentence-remove-3"]').click();
    await waitRev(before);
    const removeOk = (await mobNode()).sentences.length === 3;
    await undoOne();
    const removeUndoOk = (await mobNode()).sentences.length === 4;

    // Preset toggles: ride off -> true false; undo restores; tame item change + undo.
    before = await rev();
    await page.locator('[data-testid="mob-preset-ride"]').click();
    await waitRev(before);
    const rideOffOk = !(await mobNode()).rideable;
    await undoOne();
    const rideUndoOk = (await mobNode()).rideable === true;
    await page.locator('[data-testid="mob-preset-tame-item"]').evaluate((el) => {
      el.value = 'firecraft:ember_shard';
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForTimeout(250);
    // Preset toggle off then on with new item.
    before = await rev();
    await page.locator('[data-testid="mob-preset-tame"]').click();
    await waitRev(before);
    const tameOffOk = !(await mobNode()).tameable;
    await undoOne();
    const tameUndoOk = (await mobNode()).tameable === true;

    // API invalid combos + item validations in Persian at exact fields.
    const badCombo = await cmd({
      cmd: 'AddBehaviorSentence', mobUuid: GOLEM, trigger: 'in_fire', action: 'attack',
      condition: null, conditionValue: null, item: null, radius: null, cooldownSecs: null
    });
    const badItem = await cmd({
      cmd: 'AddBehaviorSentence', mobUuid: GOLEM, trigger: 'near_block', action: 'mine_block',
      condition: null, conditionValue: null, item: null, radius: null, cooldownSecs: null
    });
    const badRadius = await cmd({
      cmd: 'AddBehaviorSentence', mobUuid: GOLEM, trigger: 'player_near', action: 'attack',
      condition: null, conditionValue: null, item: null, radius: 99, cooldownSecs: null
    });
    const badTame = await cmd({ cmd: 'SetMobPreset', uuid: GOLEM, preset: 'tame', enabled: true, item: null });
    const badItemId = await cmd({ cmd: 'SetMobPreset', uuid: GOLEM, preset: 'breed', enabled: true, item: 'bad id' });
    const rejectsOk =
      !badCombo.ok && badCombo.error?.field === 'sentences[2].action' && badCombo.error.messageFa.includes('جور درنمی‌آد') &&
      !badItem.ok && badItem.error?.field === 'sentences[2].item' && badItem.error.messageFa.includes('آیتم') &&
      !badRadius.ok && badRadius.error?.field === 'sentences[2].radius' && badRadius.error.messageFa.includes('شعاع') &&
      !badTame.ok && badTame.error?.field === 'item' && badTame.error.messageFa.includes('آیتم') &&
      !badItemId.ok && badItemId.error?.field === 'item' && badItemId.error.messageFa.includes('شناسه');

    // Exported sources carry behavior data + prioritized goals deterministically.
    const exported = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const golemPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/entity/EmberGolem.java');
    const houndBehaviorPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/entity/EmberHoundBehavior.java');
    const golemJava = existsSync(golemPath) ? readFileSync(golemPath, 'utf8') : '';
    const houndBehavior = existsSync(houndBehaviorPath) ? readFileSync(houndBehaviorPath, 'utf8') : '';
    const exportOk =
      exported.ok &&
      golemJava.includes('addGoal(1, new MeleeAttackGoal(this, 1.0, true))') &&
      golemJava.includes('addGoal(2, new MeleeAttackGoal(this, 1.0, true))') &&
      houndBehavior.includes('GOAL_SELECTORS') &&
      houndBehavior.includes('TAMEABLE = true') &&
      houndBehavior.includes('BREEDABLE = true') &&
      houndBehavior.includes('RIDEABLE = true') &&
      houndBehavior.includes('TAME_ITEM = "firecraft:ember_shard"');
    rmSync(exportDir, { recursive: true, force: true });

    const metrics = {
      ok:
        fixtureOk && humanCopy && priorityVisibleBefore && reorderOk && reorderUndoOk &&
        actionFiltered && missingItemUiOk && addSentenceOk && addUndoOk && nightOk &&
        removeOk && removeUndoOk && rideOffOk && rideUndoOk && tameOffOk && tameUndoOk &&
        rejectsOk && exportOk,
      fixtureOk, humanCopy, priorityVisibleBefore, reorderOk, reorderUndoOk,
      actionFiltered, missingItemUiOk, addSentenceOk, addUndoOk, nightOk,
      removeOk, removeUndoOk, rideOffOk, rideUndoOk, tameOffOk, tameUndoOk,
      rejectsOk, exportOk,
      orderBefore: order0, orderAfter: orderUp
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/behavior-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
