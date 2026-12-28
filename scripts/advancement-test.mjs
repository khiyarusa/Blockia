#!/usr/bin/env node
// Stage 36 gate: advancement fixture, parent tree, display/lang/reward JSON,
// 3D trophy preview, edits/undo, UI Persian rejects, create/delete flow and API rejects.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4452;
const exportDir = '/tmp/blockia-advancement-export';
const ROOT = 'c7777777-7777-4777-8777-777777777777';
const CHILD = 'c7777777-7777-4777-8777-777777777778';

function clone(v) {
  return JSON.parse(JSON.stringify(v));
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--advancement-demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  let healthy = false;
  for (let i = 0; i < 60; i += 1) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) {
        healthy = true;
        break;
      }
    } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + serverLog);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const cmd = (command) => api('/command', { command, actor: 'user', labels: null });

  const metrics = { ok: false };
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const snap0 = await snapshot();
    const r0 = snap0.project.nodes[ROOT];
    const c0 = snap0.project.nodes[CHILD];
    const rpv = snap0.advancementPreview[ROOT];
    const cpv = snap0.advancementPreview[CHILD];
    const fixtureOk =
      r0.kind === 'advancement' &&
      r0.id === 'firecraft:ember_root' &&
      r0.nameFa === 'اولین اخگر' &&
      r0.nameEn === 'First Ember' &&
      r0.icon === 'firecraft:ember_shard' &&
      r0.frame === 'task' &&
      r0.parent === null &&
      r0.triggerKind === 'obtain_item' &&
      r0.triggerTarget === 'firecraft:ember_shard' &&
      r0.rewardXp === 10 &&
      r0.rewardRecipes.join(',') === 'firecraft:ember_block_from_shards' &&
      c0.kind === 'advancement' &&
      c0.id === 'firecraft:ember_crafter' &&
      c0.parent === 'firecraft:ember_root' &&
      c0.triggerKind === 'craft_recipe' &&
      c0.triggerTarget === 'firecraft:ember_block_from_shards' &&
      c0.frame === 'goal' &&
      c0.icon === 'firecraft:ember_block' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      rpv.treeDepth === 0 &&
      cpv.treeDepth === 1 &&
      rpv.triggerLabelFa.includes('firecraft:ember_shard') &&
      rpv.parentLabelFa.includes('ریشه') &&
      cpv.parentLabelFa.includes('firecraft:ember_root') &&
      rpv.rewardsLabelFa.includes('10 تجربه') &&
      rpv.rewardsLabelFa.includes('ember_block_from_shards') &&
      rpv.jsonPreview.includes('"trigger": "minecraft:inventory_changed"') &&
      rpv.jsonPreview.includes('"background": "minecraft:gui/advancements/backgrounds/stone"') &&
      cpv.jsonPreview.includes('"parent": "firecraft:ember_root"') &&
      cpv.jsonPreview.includes('"trigger": "minecraft:recipe_unlocked"') &&
      cpv.jsonPreview.includes('"frame": "goal"') &&
      rpv.summary.includes('firecraft:ember_root|parent:none|trigger:obtain_item:firecraft:ember_shard|icon:firecraft:ember_shard|frame:task|xp:10|recipes:firecraft:ember_block_from_shards');

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const text = (p) => readFileSync(resolve(exportDir, p), 'utf8');
      try {
        const rootJson = JSON.parse(text('src/main/resources/data/firecraft/advancement/ember_root.json'));
        const childJson = JSON.parse(text('src/main/resources/data/firecraft/advancement/ember_crafter.json'));
        const modAdv = text('src/main/java/com/blockia/firecraft/registry/ModAdvancements.java');
        const main = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
        const probe = text('src/main/java/com/blockia/firecraft/boot/BlockiaBootProbe.java');
        const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
        const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
        const apis = text('BLOCKIA-APIS.md');
        const jsonOk =
          rootJson.display?.icon?.id === 'firecraft:ember_shard' &&
          rootJson.display?.background === 'minecraft:gui/advancements/backgrounds/stone' &&
          rootJson.criteria?.obtain_item?.trigger === 'minecraft:inventory_changed' &&
          rootJson.criteria?.obtain_item?.conditions?.items?.[0]?.items === 'firecraft:ember_shard' &&
          rootJson.requirements?.[0]?.[0] === 'obtain_item' &&
          rootJson.rewards?.experience === 10 &&
          rootJson.rewards?.recipes?.[0] === 'firecraft:ember_block_from_shards' &&
          childJson.parent === 'firecraft:ember_root' &&
          childJson.display?.frame === 'goal' &&
          childJson.display?.icon?.id === 'firecraft:ember_block' &&
          childJson.criteria?.craft_recipe?.trigger === 'minecraft:recipe_unlocked' &&
          childJson.criteria?.craft_recipe?.conditions?.recipes === 'firecraft:ember_block_from_shards' &&
          childJson.rewards?.experience === 25 &&
          !childJson.rewards?.recipes;
        const codeOk =
          modAdv.includes('Blockia advancements:') &&
          modAdv.includes('firecraft:ember_root|parent:none|trigger:obtain_item:firecraft:ember_shard|icon:firecraft:ember_shard|frame:task|xp:10|recipes:firecraft:ember_block_from_shards') &&
          main.includes('ModAdvancements.log();') &&
          probe.includes('FakePlayer.get(level)') &&
          probe.includes('CriteriaTriggers.INVENTORY_CHANGED.trigger') &&
          probe.includes('CriteriaTriggers.RECIPE_UNLOCKED.trigger');
        const langOk =
          fa['advancements.firecraft.ember_root.title'] === 'اولین اخگر' &&
          fa['advancements.firecraft.ember_root.description'].includes('خردهٔ اخگر') &&
          en['advancements.firecraft.ember_crafter.title'] === 'Ember Builder' &&
          en['advancements.firecraft.ember_crafter.description'].includes('ember block') &&
          apis.includes('minecraft:inventory_changed') &&
          apis.includes('data/<mod>/advancement/<id>.json');
        exportFilesOk = jsonOk && codeOk && langOk;
        metrics.exportDetail = { jsonOk, codeOk, langOk };
      } catch (e) {
        metrics.exportDetail = { error: String(e) };
      }
    }

    // Page 1: 3D advancement trophy scene telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_root');
      window.__blockiaApp.openScreen('advancements');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getAdvancementVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const av = await previewPage.evaluate(() => window.__blockiaPreview.getAdvancementVisual());
    const preview3dOk =
      av.active === true &&
      av.id === 'firecraft:ember_root' &&
      av.frame === 'task' &&
      av.triggerKind === 'obtain_item' &&
      av.rewardXp === 10 &&
      av.recipes === 1 &&
      av.parts >= 8;
    await previewContext.close();

    // Page 2: functional checks without WebGL.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_root');
      window.__blockiaApp.openScreen('advancements');
    });
    await page.locator('[data-testid="advancement-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const node = async (uuid = ROOT) => (await snapshot()).project.nodes[uuid];
    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 60 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').evaluate((el) => el.click());
      await waitRev(before);
    };
    const fillChange = async (testId, value) => {
      const before = await rev();
      const loc = page.locator(`[data-testid="${testId}"]`);
      await loc.fill(String(value));
      await loc.dispatchEvent('change');
      await waitRev(before);
    };
    const selectChange = async (testId, value) => {
      const before = await rev();
      await page.locator(`[data-testid="${testId}"]`).selectOption(value);
      await waitRev(before);
    };
    const bumpUndo = async () => {
      await fillChange('advancement-reward-xp', 11);
      await undoOne();
    };

    const sectionText = await page.locator('[data-testid="advancement-section"]').innerText();
    const syncText = await page.locator('[data-testid="advancement-sync-note"]').innerText();
    const exportText = await page.locator('[data-testid="advancement-export-section"]').innerText();
    const jsonText = await page.locator('[data-testid="advancement-json-preview"]').innerText();
    const humanCopy =
      sectionText.includes('درخت دستاوردها') &&
      sectionText.includes('شرط باز شدن دستاورد') &&
      sectionText.includes('عنوان، توضیح و آیکون') &&
      sectionText.includes('والد، نوع و جایزه') &&
      sectionText.includes('پیش‌نمایش JSON دستاورد') &&
      sectionText.includes('فایل‌های خروجی این دستاورد') &&
      syncText.includes('سرور') &&
      syncText.includes('بازیکن') &&
      syncText.includes('دستورهای ساخت') &&
      exportText.includes('data/firecraft/advancement/ember_root.json') &&
      exportText.includes('ModAdvancements.java') &&
      exportText.includes('fa_ir.json') &&
      jsonText.includes('"minecraft:inventory_changed"') &&
      jsonText.includes('"experience": 10') &&
      !sectionText.includes('undefined');
    const treeRows = await page.locator('[data-testid="advancement-tree-row"]').evaluateAll((els) =>
      els.map((el) => ({
        id: el.getAttribute('data-id'),
        depth: el.getAttribute('data-depth'),
        active: el.classList.contains('active')
      }))
    );
    const previewDomOk =
      treeRows.length === 2 &&
      treeRows.some((r) => r.id === 'firecraft:ember_root' && r.depth === '0') &&
      treeRows.some((r) => r.id === 'firecraft:ember_crafter' && r.depth === '1') &&
      treeRows.find((r) => r.active)?.id === 'firecraft:ember_root' &&
      (await page.locator('[data-testid="advancement-json-preview"]').count()) === 1;

    // Selecting child from the tree updates the preview.
    const beforeChild = await rev();
    await page.locator('[data-testid="advancement-tree-row"][data-id="firecraft:ember_crafter"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="advancement-json-preview"]')?.textContent?.includes('"parent": "firecraft:ember_root"'),
      null,
      { timeout: 3000 }
    );
    const childSelectedOk =
      (await page.locator('[data-testid="advancement-json-preview"]').innerText()).includes('"parent": "firecraft:ember_root"') &&
      (await page.locator('[data-testid="advancement-json-preview"]').innerText()).includes('"frame": "goal"');
    await page.locator('[data-testid="advancement-tree-row"][data-id="firecraft:ember_root"]').click();
    await page.waitForFunction(
      () => !document.querySelector('[data-testid="advancement-json-preview"]')?.textContent?.includes('"parent"'),
      null,
      { timeout: 3000 }
    );
    void beforeChild;

    // Title/description/icon/trigger/frame/parent/xp/recipe edits and undo.
    await fillChange('advancement-name-fa', 'دستاورد آزمون');
    const titleFaOk = (await node()).nameFa === 'دستاورد آزمون' && (await page.locator('[data-testid="advancement-preview-section"]').innerText()).includes('دستاورد آزمون');
    await undoOne();
    const titleFaUndoOk = (await node()).nameFa === 'اولین اخگر';
    await fillChange('advancement-name-en', 'Test Advancement');
    const titleEnOk = (await node()).nameEn === 'Test Advancement';
    await undoOne();
    await fillChange('advancement-description-fa', 'توضیح آزمون');
    const descFaOk = (await node()).descriptionFa === 'توضیح آزمون';
    await undoOne();
    await fillChange('advancement-description-en', 'Test description');
    const descEnOk = (await node()).descriptionEn === 'Test description';
    await undoOne();
    await selectChange('advancement-icon', 'firecraft:ember_block');
    const iconOk =
      (await node()).icon === 'firecraft:ember_block' &&
      (await snapshot()).advancementPreview[ROOT].jsonPreview.includes('"id": "firecraft:ember_block"');
    await undoOne();
    const iconUndoOk = (await node()).icon === 'firecraft:ember_shard';
    await selectChange('advancement-trigger-target', 'firecraft:ember_block');
    const triggerTargetOk =
      (await node()).triggerTarget === 'firecraft:ember_block' &&
      (await snapshot()).advancementPreview[ROOT].triggerLabelFa.includes('firecraft:ember_block');
    await undoOne();
    const triggerTargetUndoOk = (await node()).triggerTarget === 'firecraft:ember_shard';
    await selectChange('advancement-frame', 'challenge');
    const frameOk =
      (await node()).frame === 'challenge' &&
      (await snapshot()).advancementPreview[ROOT].jsonPreview.includes('"frame": "challenge"') &&
      (await page.locator('[data-testid="advancement-preview-section"]').innerText()).includes('چالش');
    await undoOne();
    const frameUndoOk = (await node()).frame === 'task';
    await fillChange('advancement-reward-xp', 30);
    const xpOk =
      (await node()).rewardXp === 30 &&
      (await snapshot()).advancementPreview[ROOT].jsonPreview.includes('"experience": 30') &&
      (await page.locator('[data-testid="advancement-preview-section"]').innerText()).includes('30 تجربه');
    await undoOne();
    const xpUndoOk = (await node()).rewardXp === 10;
    const beforeRecipe = await rev();
    await page.locator('[data-testid="advancement-recipe-0"]').click();
    await waitRev(beforeRecipe);
    const recipeOffOk =
      (await node()).rewardRecipes.length === 0 &&
      !(await snapshot()).advancementPreview[ROOT].jsonPreview.includes('"recipes"') &&
      !(await page.locator('[data-testid="advancement-preview-section"]').innerText()).includes('دستور ساخت') &&
      (await page.locator('[data-testid="advancement-preview-section"]').innerText()).includes('10 تجربه');
    await undoOne();
    const recipeUndoOk =
      (await node()).rewardRecipes.join(',') === 'firecraft:ember_block_from_shards' &&
      (await page.locator('[data-testid="advancement-recipe-0"]').isChecked());

    // Parent edits on child: detach to root + undo.
    await page.locator('[data-testid="advancement-tree-row"][data-id="firecraft:ember_crafter"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="advancement-json-preview"]')?.textContent?.includes('"parent": "firecraft:ember_root"'),
      null,
      { timeout: 3000 }
    );
    await selectChange('advancement-parent', '');
    const parentDetachOk =
      (await node(CHILD)).parent === null &&
      (await snapshot()).advancementPreview[CHILD].treeDepth === 0 &&
      (await page.locator('[data-testid="advancement-tree-row"][data-id="firecraft:ember_crafter"]').getAttribute('data-depth')) === '0';
    await undoOne();
    const parentDetachUndoOk =
      (await node(CHILD)).parent === 'firecraft:ember_root' &&
      (await snapshot()).advancementPreview[CHILD].treeDepth === 1;
    await page.locator('[data-testid="advancement-tree-row"][data-id="firecraft:ember_root"]').click();
    await page.waitForFunction(
      () => !document.querySelector('[data-testid="advancement-json-preview"]')?.textContent?.includes('"parent"'),
      null,
      { timeout: 3000 }
    );

    // UI rejected edits show Persian field errors and keep the tree intact.
    await page.locator('[data-testid="advancement-reward-xp"]').fill('20000');
    await page.locator('[data-testid="advancement-reward-xp"]').dispatchEvent('change');
    await page.locator('[data-testid="advancement-reward-xp-issue"]').waitFor({ timeout: 4000 });
    const uiXp = await page.locator('[data-testid="advancement-reward-xp-issue"]').innerText();
    const uiXpOk = uiXp.includes('بین ۰ تا ۱۰۰۰۰') && (await node()).rewardXp === 10;
    await bumpUndo();
    await page.locator('[data-testid="advancement-trigger-kind"]').selectOption('kill_mob');
    await page.locator('[data-testid="advancement-trigger-issue"]').waitFor({ timeout: 4000 });
    const uiTarget = await page.locator('[data-testid="advancement-trigger-issue"]').innerText();
    const uiTargetOk = uiTarget.includes('پیدا نشد') && (await node()).triggerKind === 'obtain_item';
    await bumpUndo();
    await page.locator('[data-testid="advancement-parent"]').selectOption('firecraft:ember_crafter');
    await page.locator('[data-testid="advancement-parent-issue"]').waitFor({ timeout: 4000 });
    const uiParent = await page.locator('[data-testid="advancement-parent-issue"]').innerText();
    const uiParentOk = uiParent.includes('حلقه') && (await node()).parent === null;
    await bumpUndo();

    // Create flow via UI: duplicate error, valid defaults, description warning, delete + undo.
    await page.locator('[data-testid="advancement-new"]').click();
    await page.locator('[data-testid="advancement-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-advancement-fa"]').fill('دستاورد تست');
    await page.locator('[data-testid="new-advancement-en"]').fill('Test Adv');
    await page.locator('[data-testid="new-advancement-id"]').fill('firecraft:ember_root');
    await page.locator('[data-testid="create-advancement-submit"]').click();
    await page.locator('[data-testid="advancement-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="advancement-create-error"]').innerText();
    const dupUiOk =
      (dupText.includes('قبلاً') || dupText.includes('از قبل')) &&
      Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'advancement').length === 2;
    await page.locator('[data-testid="new-advancement-id"]').fill('firecraft:test_advancement');
    await page.locator('[data-testid="create-advancement-submit"]').click();
    await page.waitForFunction(
      () =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'advancement' && n.id === 'firecraft:test_advancement'
        ),
      null,
      { timeout: 5000, polling: 60 }
    );
    const mini = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'advancement' && n.id === 'firecraft:test_advancement');
    const miniPreview = (await snapshot()).advancementPreview[mini.uuid];
    const createOk =
      mini.nameFa === 'دستاورد تست' &&
      mini.nameEn === 'Test Adv' &&
      mini.icon === 'firecraft:ember_block' &&
      mini.frame === 'task' &&
      mini.parent === null &&
      mini.triggerKind === 'obtain_item' &&
      mini.triggerTarget === 'firecraft:ember_block' &&
      mini.rewardXp === 10 &&
      mini.rewardRecipes.length === 0 &&
      mini.descriptionFa.includes('دستاورد تست') &&
      miniPreview.summary.includes('firecraft:test_advancement|parent:none|trigger:obtain_item:firecraft:ember_block|icon:firecraft:ember_block|frame:task|xp:10|recipes:');
    await fillChange('advancement-description-fa', '');
    await fillChange('advancement-description-en', '');
    const descWarnOk =
      (await snapshot()).validation.warnings.some((w) => w.code === 'advancement.description_missing' && w.nodeUuid === mini.uuid) &&
      (await snapshot()).advancementPreview[mini.uuid].jsonPreview.includes('advancements.firecraft.test_advancement.description');
    await undoOne();
    await undoOne();
    const descWarnUndoOk = (await snapshot()).validation.warnings.length === 0;
    const beforeDel = await rev();
    await page.locator('[data-testid="advancement-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:test_advancement');
    const createFlowOk = dupUiOk && createOk && descWarnOk && descWarnUndoOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across advancement fields and create.
    const rejects = [];
    const expectReject = async (command, field, mustContain) => {
      const res = await cmd(command);
      const ok =
        !res.ok &&
        res.error?.field === field &&
        (!mustContain || res.error.messageFa.includes(mustContain)) &&
        /[\u0600-\u06FF]/.test(res.error?.messageFa ?? '');
      rejects.push({ cmd: command.cmd, field, ok, gotField: res.error?.field ?? null, msg: res.error?.messageFa ?? null });
      return ok;
    };
    const set = (update) => ({ cmd: 'SetAdvancementField', uuid: ROOT, update });
    let rejectsOk = true;
    rejectsOk = (await expectReject(set({ field: 'icon', value: 'firecraft:nope' }), 'icon', 'پیدا نشد')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'triggerTarget', value: 'firecraft:nope' }), 'triggerTarget', 'پیدا نشد')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'triggerKind', value: 'kill_mob' }), 'triggerTarget', 'موجود')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'triggerKind', value: 'enter_biome' }), 'triggerTarget', 'زیست‌بوم')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'triggerKind', value: 'craft_recipe' }), 'triggerTarget', 'دستور ساخت')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'parent', value: 'firecraft:nope' }), 'parent', 'پیدا نشد')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'parent', value: 'firecraft:ember_root' }), 'parent', 'والد خودش')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'parent', value: 'firecraft:ember_crafter' }), 'parent', 'حلقه')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'rewardXp', value: 20000 }), 'rewardXp', 'بین ۰ تا ۱۰۰۰۰')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'rewardRecipes', value: ['firecraft:nope'] }), 'rewardRecipes[0]', 'پیدا نشد')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'rewardRecipes', value: ['firecraft:ember_block_from_shards', 'firecraft:ember_block_from_shards'] }), 'rewardRecipes[1]', 'دو بار')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateAdvancement', id: 'firecraft:ember_root', nameFa: 'تکراری', nameEn: 'Dup', icon: null }, 'id', 'قبلاً')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateAdvancement', id: 'other:bad', nameFa: 'بد', nameEn: 'Bad', icon: null }, 'id', 'firecraft')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateAdvancement', id: 'firecraft:bad_icon', nameFa: 'بد', nameEn: 'Bad', icon: 'firecraft:nope' }, 'icon', 'پیدا نشد')) && rejectsOk;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      previewDomOk,
      childSelectedOk,
      titleFaOk,
      titleFaUndoOk,
      titleEnOk,
      descFaOk,
      descEnOk,
      iconOk,
      iconUndoOk,
      triggerTargetOk,
      triggerTargetUndoOk,
      frameOk,
      frameUndoOk,
      xpOk,
      xpUndoOk,
      recipeOffOk,
      recipeUndoOk,
      parentDetachOk,
      parentDetachUndoOk,
      uiXpOk,
      uiTargetOk,
      uiParentOk,
      createFlowOk,
      rejectsOk,
      rejects
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'previewDomOk',
      'childSelectedOk', 'titleFaOk', 'titleFaUndoOk', 'titleEnOk', 'descFaOk', 'descEnOk',
      'iconOk', 'iconUndoOk', 'triggerTargetOk', 'triggerTargetUndoOk', 'frameOk', 'frameUndoOk',
      'xpOk', 'xpUndoOk', 'recipeOffOk', 'recipeUndoOk', 'parentDetachOk', 'parentDetachUndoOk',
      'uiXpOk', 'uiTargetOk', 'uiParentOk', 'createFlowOk', 'rejectsOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/advancement-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
