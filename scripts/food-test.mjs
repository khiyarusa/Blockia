#!/usr/bin/env node
// Stage 11 gate: FoodProfile form over the Command Bus, hunger/saturation
// preview icons + bar, effect chance/duration validation, container return, undo.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4382;
const FOOD_ITEM = 'a1111111-1111-4111-8111-111111111111';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--food-demo'],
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
      window.__blockiaApp.selectByRegistryId('firekitchen:ember_stew');
      window.__blockiaApp.openScreen('item');
    });
    await page.locator('[data-testid="food-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(300);

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, {
        timeout: 6000,
        polling: 80
      });
    const foodOf = (uuid) =>
      Object.values(snapshotProject).find((n) => n.kind === 'food_profile' && n.itemUuid === uuid);
    let snapshotProject = {};

    const readBar = async () => {
      await page.waitForTimeout(320);
      return page.evaluate(() => {
        const wrap = document.querySelector('[data-testid="food-section"] [data-testid="hunger-bar"]');
        if (!wrap) return null;
        const fill = wrap.querySelector('.sat-fill');
        const track = wrap.querySelector('.sat-track');
        const ratio = track && fill ? fill.getBoundingClientRect().width / track.getBoundingClientRect().width : 0;
        return {
          full: wrap.querySelectorAll('.drum.full').length,
          half: wrap.querySelectorAll('.drum.half').length,
          empty: wrap.querySelectorAll('.drum.empty').length,
          ratio: Number(ratio.toFixed(3)),
          label: wrap.getAttribute('aria-label') ?? ''
        };
      });
    };

    const barInitial = await readBar();
    const hudVisible = await page.locator('[data-testid="food-hud"]').isVisible();
    const profileInitial = (await snapshot()).project.nodes['a3333333-3333-4333-8333-333333333333'];
    const previewInitialOk =
      barInitial &&
      barInitial.full === 3 &&
      barInitial.empty === 7 &&
      Math.abs(barInitial.ratio - 0.6) < 0.08 &&
      barInitial.label.includes('۶') &&
      hudVisible;

    const setRange = async (testid, value) => {
      const before = await rev();
      await page.locator(`[data-testid="${testid}"]`).evaluate((el, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      }, value);
      await waitRev(before);
    };
    const setFieldValue = async (selector, value) => {
      const before = await rev();
      await page.locator(selector).evaluate((el, v) => {
        el.value = String(v);
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      }, value);
      await waitRev(before);
    };

    // Hunger slider -> IR + preview drumsticks react.
    await setRange('food-hunger', 10);
    snapshotProject = (await snapshot()).project.nodes;
    const hungerNode = snapshotProject['a3333333-3333-4333-8333-333333333333'];
    const barHunger = await readBar();
    const hungerOk =
      hungerNode.hunger === 10 &&
      barHunger.full === 5 &&
      barHunger.empty === 5 &&
      barHunger.label.includes('۱۰');

    // Saturation slider -> hidden saturation bar reacts.
    await setRange('food-saturation', 8);
    snapshotProject = (await snapshot()).project.nodes;
    const satNode = snapshotProject['a3333333-3333-4333-8333-333333333333'];
    const barSat = await readBar();
    const saturationOk =
      satNode.saturation === 8 && Math.abs(barSat.ratio - 0.4) < 0.08;

    // Eat duration slider -> ticks (2s = 40 ticks).
    await setRange('food-eat-sec', 2);
    snapshotProject = (await snapshot()).project.nodes;
    const eatNode = snapshotProject['a3333333-3333-4333-8333-333333333333'];
    const eatOk = eatNode.eatTicks === 40;

    // Advanced food options: always edible, effect chance/duration, container.
    await page.locator('[data-testid="food-advanced"]').click();
    await page.locator('[data-testid="food-add-effect"]').waitFor({ timeout: 4000 });
    let before = await rev();
    await page.locator('[data-field="alwaysEdible"]').click();
    await waitRev(before);
    snapshotProject = (await snapshot()).project.nodes;
    const alwaysEdibleOk = snapshotProject['a3333333-3333-4333-8333-333333333333'].alwaysEdible === true;

    await setFieldValue('[data-field="effects[0].chance"]', 25);
    snapshotProject = (await snapshot()).project.nodes;
    const chanceOk =
      Math.abs(snapshotProject['a3333333-3333-4333-8333-333333333333'].effects[0].chance - 0.25) <
      0.0001;

    await setFieldValue('[data-field="effects[0].durationTicks"]', 10);
    snapshotProject = (await snapshot()).project.nodes;
    const durationOk =
      snapshotProject['a3333333-3333-4333-8333-333333333333'].effects[0].durationTicks === 200;

    before = await rev();
    await page.locator('[data-testid="food-add-effect"]').click();
    await waitRev(before);
    snapshotProject = (await snapshot()).project.nodes;
    const addedEffect = snapshotProject['a3333333-3333-4333-8333-333333333333'].effects;
    const addEffectOk = addedEffect.length === 3 && addedEffect[2].effect === 'minecraft:speed';

    // Third card delete -> back to 2 effects.
    before = await rev();
    await page.locator('[data-testid="food-effect"]').last().locator('button').click();
    await waitRev(before);
    snapshotProject = (await snapshot()).project.nodes;
    const removeEffectOk =
      snapshotProject['a3333333-3333-4333-8333-333333333333'].effects.length === 2;

    // Container return change, then single undo restores bowl.
    before = await rev();
    await page.locator('[data-testid="food-container"]').selectOption('minecraft:glass_bottle');
    await waitRev(before);
    snapshotProject = (await snapshot()).project.nodes;
    const containerChanged =
      snapshotProject['a3333333-3333-4333-8333-333333333333'].containerReturn ===
      'minecraft:glass_bottle';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    snapshotProject = (await snapshot()).project.nodes;
    const containerUndoOk =
      snapshotProject['a3333333-3333-4333-8333-333333333333'].containerReturn === 'minecraft:bowl';

    // Animation + sound pickers.
    before = await rev();
    await page.locator('[data-testid="food-animation"]').selectOption('drink');
    await waitRev(before);
    before = await rev();
    await page.locator('[data-testid="food-sound"]').selectOption('generic_drink');
    await waitRev(before);
    snapshotProject = (await snapshot()).project.nodes;
    const animSoundOk =
      snapshotProject['a3333333-3333-4333-8333-333333333333'].animation === 'drink' &&
      snapshotProject['a3333333-3333-4333-8333-333333333333'].sound === 'generic_drink';

    // Command Bus rejects bad effect chance/duration/amplifier/effect + container with Persian field messages.
    const profileUuid = 'a3333333-3333-4333-8333-333333333333';
    const badChance = await cmd({
      cmd: 'SetFoodField',
      uuid: profileUuid,
      update: {
        field: 'effects',
        value: [{ effect: 'minecraft:regeneration', durationTicks: 100, amplifier: 0, chance: 1.7 }]
      }
    });
    const badDuration = await cmd({
      cmd: 'SetFoodField',
      uuid: profileUuid,
      update: {
        field: 'effects',
        value: [{ effect: 'minecraft:regeneration', durationTicks: 5, amplifier: 0, chance: 0.5 }]
      }
    });
    const badAmplifier = await cmd({
      cmd: 'SetFoodField',
      uuid: profileUuid,
      update: {
        field: 'effects',
        value: [{ effect: 'minecraft:regeneration', durationTicks: 100, amplifier: 7, chance: 0.5 }]
      }
    });
    const badEffect = await cmd({
      cmd: 'SetFoodField',
      uuid: profileUuid,
      update: {
        field: 'effects',
        value: [{ effect: 'minecraft:not_an_effect', durationTicks: 100, amplifier: 0, chance: 0.5 }]
      }
    });
    const badContainer = await cmd({
      cmd: 'SetFoodField',
      uuid: profileUuid,
      update: { field: 'containerReturn', value: 'minecraft:dirt' }
    });
    const validationRejects =
      !badChance.ok &&
      badChance.error?.field === 'effects' &&
      badChance.error.messageFa.includes('شانس') &&
      badChance.error.messageFa.includes('۰ تا ۱') &&
      !badDuration.ok &&
      badDuration.error?.messageFa.includes('مدت') &&
      !badAmplifier.ok &&
      badAmplifier.error?.messageFa.includes('سطح') &&
      !badEffect.ok &&
      badEffect.error?.messageFa.includes('افکت') &&
      !badContainer.ok &&
      badContainer.error?.field === 'containerReturn' &&
      badContainer.error.messageFa.includes('ظرف');

    // Out-of-range clamp in form never sends bad IR: chance input > 100 clamps to 100%.
    await setFieldValue('[data-field="effects[0].chance"]', 250);
    snapshotProject = (await snapshot()).project.nodes;
    const chanceClamped =
      snapshotProject['a3333333-3333-4333-8333-333333333333'].effects[0].chance === 1;

    // Attach a FoodProfile to a brand-new item through the form, delete, undo.
    const created = await cmd({
      cmd: 'CreateItem',
      id: 'firekitchen:plain_bun',
      nameFa: 'نان ساده',
      nameEn: 'Plain Bun',
      maxStack: null
    });
    const bunUuid = created.outcome?.createdNodes?.[0];
    await page.reload({ waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firekitchen:plain_bun');
      window.__blockiaApp.openScreen('item');
    });
    await page.locator('[data-testid="food-section"]').waitFor({ timeout: 5000 });
    const noProfileBeforeAttach = !(await page.locator('[data-testid="food-attach"]').count())
      ? false
      : true;
    before = await rev();
    await page.locator('[data-testid="food-attach"]').click();
    await waitRev(before);
    const attached = await page.evaluate(
      (uuid) =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
          (n) => n.kind === 'food_profile' && n.itemUuid === uuid
        ) ?? null,
      bunUuid
    );
    const attachDefaultsOk =
      !!attached && attached.hunger === 6 && attached.saturation === 6 && attached.eatTicks === 32;
    before = await rev();
    await page.locator('[data-testid="food-remove"]').click();
    await waitRev(before);
    const removed = await page.evaluate(
      (uuid) =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'food_profile' && n.itemUuid === uuid
        ),
      bunUuid
    );
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const restored = await page.evaluate(
      (uuid) =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'food_profile' && n.itemUuid === uuid
        ),
      bunUuid
    );
    const attachFlowOk =
      noProfileBeforeAttach && attachDefaultsOk && !removed && restored && !!bunUuid;

    const ok =
      profileInitial.hunger === 6 &&
      profileInitial.saturation === 12 &&
      profileInitial.eatTicks === 32 &&
      previewInitialOk &&
      hungerOk &&
      saturationOk &&
      eatOk &&
      alwaysEdibleOk &&
      chanceOk &&
      durationOk &&
      addEffectOk &&
      removeEffectOk &&
      containerChanged &&
      containerUndoOk &&
      animSoundOk &&
      validationRejects &&
      chanceClamped &&
      attachFlowOk;

    const metrics = {
      ok,
      previewInitialOk,
      barInitial,
      hungerOk,
      barHunger,
      saturationOk,
      barSat,
      eatOk,
      alwaysEdibleOk,
      chanceOk,
      durationOk,
      addEffectOk,
      removeEffectOk,
      containerChanged,
      containerUndoOk,
      animSoundOk,
      validationRejects,
      chanceClamped,
      attachFlowOk,
      profileInitial
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/food-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
