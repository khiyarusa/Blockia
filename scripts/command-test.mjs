#!/usr/bin/env node
// Stage 35 gate: custom command fixture, Brigadier tree + Persian support
// export, completion preview, permission safety, edits/undo, UI rejects,
// create/delete flow and API Persian rejects.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4448;
const exportDir = '/tmp/blockia-command-export';
const CMD = 'c6666666-6666-4666-8666-666666666666';

function clone(v) {
  return JSON.parse(JSON.stringify(v));
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--command-demo'],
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
    const c0 = snap0.project.nodes[CMD];
    const pv0 = snap0.commandPreview[CMD];
    const fixtureOk =
      c0.kind === 'command' &&
      c0.id === 'firecraft:ember_cmd' &&
      c0.nameFa === 'دستور اخگر' &&
      c0.nameEn === 'Ember Command' &&
      c0.literal === 'ember_cmd' &&
      c0.permission === 'gamemasters' &&
      c0.branches.length === 5 &&
      c0.branches.reduce((s, b) => s + b.arguments.length, 0) === 8 &&
      c0.branches[0].literal === 'greet' &&
      c0.branches[0].arguments[0].kind === 'integer' &&
      c0.branches[0].arguments[1].choices.join(',') === 'ember,spark' &&
      c0.branches[1].action === 'sum' &&
      c0.branches[2].action === 'heal_player' &&
      c0.branches[3].action === 'give_item' &&
      c0.branches[3].text === 'firecraft:ember_shard' &&
      c0.branches[4].arguments[0].kind === 'block_pos' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      pv0.literal === 'ember_cmd' &&
      pv0.permissionLabelFa.includes('OP ۲') &&
      pv0.rootCompletions.join(',') === 'greet,add,heal,give,mark' &&
      pv0.paths.length === 5 &&
      pv0.paths[0].path === '/ember_cmd greet <count:عدد صحیح> <word:متن کوتاه>' &&
      pv0.paths[0].choices.join(',') === 'ember,spark' &&
      pv0.paths[0].actionLabelFa === 'پیام بفرست' &&
      pv0.paths[0].text.includes('{word}') &&
      pv0.limitsFa.length === 4 &&
      pv0.limitsFa.some((l) => l.includes('Brigadier')) &&
      pv0.limitsFa.some((l) => l.includes('فارسی')) &&
      pv0.summary.includes('firecraft:ember_cmd|literal:ember_cmd|perm:gamemasters|branches:5|args:8|actions:message,sum,heal_player,give_item,message');

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const text = (p) => readFileSync(resolve(exportDir, p), 'utf8');
      try {
        const commands = text('src/main/java/com/blockia/firecraft/registry/ModCommands.java');
        const support = text('src/main/java/com/blockia/firecraft/command/BlockiaCommandSupport.java');
        const main = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
        const apis = text('BLOCKIA-APIS.md');
        const treeOk =
          commands.includes('public final class ModCommands') &&
          commands.includes('Commands.literal("ember_cmd")') &&
          commands.includes('.requires(Commands.hasPermission(CommandPermissionLevels.LEVEL_GAMEMASTERS))') &&
          commands.includes('Commands.literal("greet")') &&
          commands.includes('Commands.literal("add")') &&
          commands.includes('Commands.literal("heal")') &&
          commands.includes('Commands.literal("give")') &&
          commands.includes('Commands.literal("mark")') &&
          commands.includes('.suggests(SuggestLiteralString.suggestLiteral("ember", "spark"))') &&
          commands.includes('BlockiaCommandSupport.integer(ctx, "count", 1, 9)') &&
          commands.includes('BlockiaCommandSupport.choice(ctx, "word", new String[]{"ember", "spark"})') &&
          commands.includes('BlockiaCommandSupport.player(ctx, "target")') &&
          commands.includes('ItemArgument.getItem(ctx, "stack")') &&
          commands.includes('BlockPosArgument.getBlockPos(ctx, "pos")') &&
          commands.includes('final int result = arg_a + arg_b;') &&
          commands.includes('arg_target.setHealth(arg_target.getMaxHealth());') &&
          commands.includes('BuiltInRegistries.ITEM.getValue(Identifier.fromNamespaceAndPath("firecraft", "ember_shard"))') &&
          commands.includes('Blockia commands:') &&
          commands.includes('firecraft:ember_cmd|literal:ember_cmd|perm:gamemasters|branches:5|args:8|actions:message,sum,heal_player,give_item,message');
        const supportOk =
          support.includes('public final class BlockiaCommandSupport') &&
          support.includes('عدد «') &&
          support.includes('یکی از این‌ها رو بنویس') &&
          support.includes('بازیکن «');
        const mainOk =
          main.includes('CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) -> ModCommands.register(dispatcher));') &&
          main.includes('import com.blockia.firecraft.registry.ModCommands;');
        const apisOk =
          apis.includes('CommandRegistrationCallback') &&
          apis.includes('CommandPermissionLevels') &&
          apis.includes('StringArgument');
        exportFilesOk = treeOk && supportOk && mainOk && apisOk;
        metrics.exportDetail = { treeOk, supportOk, mainOk, apisOk };
      } catch (e) {
        metrics.exportDetail = { error: String(e) };
      }
    }

    // Page 1: 3D command console scene telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_cmd');
      window.__blockiaApp.openScreen('commands');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getCommandVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const cv = await previewPage.evaluate(() => window.__blockiaPreview.getCommandVisual());
    const preview3dOk =
      cv.active === true &&
      cv.literal === 'ember_cmd' &&
      cv.permission === 'gamemasters' &&
      cv.branches === 5 &&
      cv.args === 8 &&
      cv.floaters === 6;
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
      window.__blockiaApp.selectByRegistryId('firecraft:ember_cmd');
      window.__blockiaApp.openScreen('commands');
    });
    await page.locator('[data-testid="command-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const node = async (uuid = CMD) => (await snapshot()).project.nodes[uuid];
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
      await fillChange('command-name-fa', 'دستور موقت');
      await undoOne();
    };

    const sectionText = await page.locator('[data-testid="command-section"]').innerText();
    const limitsText = await page.locator('[data-testid="command-limits"]').innerText();
    const syncText = await page.locator('[data-testid="command-sync-note"]').innerText();
    const exportText = await page.locator('[data-testid="command-export-section"]').innerText();
    const humanCopy =
      sectionText.includes('پیش‌نمایش تکمیل خودکار') &&
      sectionText.includes('عنوان و کلمهٔ دستور') &&
      sectionText.includes('شاخه‌ها و دستورها') &&
      sectionText.includes('سطح دسترسی') &&
      sectionText.includes('فایل‌های خروجی این دستور') &&
      limitsText.includes('Brigadier') &&
      limitsText.includes('فارسی') &&
      limitsText.includes('زیرشاخه‌های عمیق‌تر') &&
      syncText.includes('سرور') &&
      syncText.includes('بازیکن') &&
      syncText.includes('SuggestLiteralString') &&
      syncText.includes('BlockiaCommandSupport') &&
      exportText.includes('registry/ModCommands.java') &&
      exportText.includes('command/BlockiaCommandSupport.java') &&
      exportText.includes('FirecraftMod.java') &&
      !sectionText.includes('undefined');
    const rootChips = await page.locator('[data-testid="command-root-chip"]').allInnerTexts();
    const pathRows = await page.locator('[data-testid="command-path"]').allInnerTexts();
    const previewDomOk =
      rootChips.join(',') === 'greet,add,heal,give,mark' &&
      pathRows.length === 5 &&
      pathRows[0].includes('/ember_cmd greet <count:عدد صحیح> <word:متن کوتاه>') &&
      pathRows[0].includes('پیام بفرست') &&
      pathRows[0].includes('ember') &&
      pathRows[0].includes('spark');

    // Title + literal + permission edits and undo.
    await fillChange('command-name-fa', 'دستور آزمون');
    const titleFaOk = (await node()).nameFa === 'دستور آزمون';
    await undoOne();
    const titleFaUndoOk = (await node()).nameFa === 'دستور اخگر';
    await fillChange('command-name-en', 'Test Command');
    const titleEnOk = (await node()).nameEn === 'Test Command';
    await undoOne();
    await fillChange('command-literal', 'ember_test');
    const literalOk =
      (await node()).literal === 'ember_test' &&
      (await snapshot()).commandPreview[CMD].literal === 'ember_test' &&
      (await page.locator('[data-testid="command-completion-section"]').innerText()).includes('/ember_test');
    await undoOne();
    const literalUndoOk = (await node()).literal === 'ember_cmd';
    await selectChange('command-permission', 'admins');
    const permissionOk =
      (await node()).permission === 'admins' &&
      (await snapshot()).commandPreview[CMD].permissionLabelFa.includes('OP ۳');
    await undoOne();
    const permissionUndoOk = (await node()).permission === 'gamemasters';

    // Branch + argument edits and undo.
    await fillChange('command-branch-0-literal', 'hello');
    const branchLiteralOk =
      (await node()).branches[0].literal === 'hello' &&
      (await page.locator('[data-testid="command-root-chip"]').allInnerTexts()).includes('hello');
    await undoOne();
    const branchLiteralUndoOk = (await node()).branches[0].literal === 'greet';
    await fillChange('command-branch-4-text', 'ثبت شد {pos}');
    const branchTextOk = (await node()).branches[4].text === 'ثبت شد {pos}';
    await undoOne();
    const branchTextUndoOk = (await node()).branches[4].text === 'نقطه {pos} ثبت شد';
    await fillChange('command-branch-1-arg-0-name', 'x');
    const argNameOk = (await node()).branches[1].arguments[0].name === 'x';
    await undoOne();
    const argNameUndoOk = (await node()).branches[1].arguments[0].name === 'a';
    await selectChange('command-branch-1-arg-1-kind', 'string');
    const argKindOk = (await node()).branches[1].arguments[1].kind === 'string';
    await undoOne();
    const argKindUndoOk = (await node()).branches[1].arguments[1].kind === 'integer';
    await fillChange('command-branch-1-arg-0-min', 2);
    await fillChange('command-branch-1-arg-0-max', 50);
    const argRangeOk =
      (await node()).branches[1].arguments[0].min === 2 &&
      (await node()).branches[1].arguments[0].max === 50 &&
      (await snapshot()).commandPreview[CMD].paths[1].args.join(';').includes('a (عدد 2 تا 50)');
    await undoOne();
    await undoOne();
    const argRangeUndoOk =
      (await node()).branches[1].arguments[0].min === 1 &&
      (await node()).branches[1].arguments[0].max === 100;
    await fillChange('command-branch-0-arg-1-choices', 'ember, blaze');
    const choicesOk =
      (await node()).branches[0].arguments[1].choices.join(',') === 'ember,blaze' &&
      (await snapshot()).commandPreview[CMD].paths[0].choices.join(',') === 'ember,blaze';
    await undoOne();
    const choicesUndoOk = (await node()).branches[0].arguments[1].choices.join(',') === 'ember,spark';
    const beforeAddArg = await rev();
    await page.locator('[data-testid="command-branch-1-arg-add"]').click();
    await waitRev(beforeAddArg);
    const addArgOk =
      (await node()).branches[1].arguments.length === 3 &&
      (await node()).branches[1].arguments[2].name === 'arg3' &&
      (await node()).branches[1].arguments[2].kind === 'integer';
    await undoOne();
    const addArgUndoOk = (await node()).branches[1].arguments.length === 2;
    const beforeAddBranch = await rev();
    await page.locator('[data-testid="command-branch-add"]').click();
    await waitRev(beforeAddBranch);
    const addBranchOk =
      (await node()).branches.length === 6 &&
      (await node()).branches[5].literal === 'branch6' &&
      (await node()).branches[5].action === 'message';
    await undoOne();
    const addBranchUndoOk = (await node()).branches.length === 5;
    const beforeRmBranch = await rev();
    await page.locator('[data-testid="command-branch-remove-4"]').click();
    await waitRev(beforeRmBranch);
    const rmBranchOk =
      (await node()).branches.length === 4 &&
      !(await snapshot()).commandPreview[CMD].rootCompletions.includes('mark');
    await undoOne();
    const rmBranchUndoOk = (await node()).branches.length === 5;
    const beforeRmArg = await rev();
    await page.locator('[data-testid="command-branch-1-arg-remove-1"]').click();
    await waitRev(beforeRmArg);
    const rmArgOk = (await node()).branches[1].arguments.length === 1;
    await undoOne();
    const rmArgUndoOk = (await node()).branches[1].arguments.length === 2;

    // UI rejected edits show Persian field errors and keep the tree intact.
    await page.locator('[data-testid="command-literal"]').fill('give');
    await page.locator('[data-testid="command-literal"]').dispatchEvent('change');
    await page.locator('[data-testid="command-literal-issue"]').waitFor({ timeout: 4000 });
    const uiVanilla = await page.locator('[data-testid="command-literal-issue"]').innerText();
    const uiVanillaOk = uiVanilla.includes('اسم دستور خود بازیه') && (await node()).literal === 'ember_cmd';
    await bumpUndo();
    await page.locator('[data-testid="command-literal"]').fill('Bad Name');
    await page.locator('[data-testid="command-literal"]').dispatchEvent('change');
    await page.locator('[data-testid="command-literal-issue"]').waitFor({ timeout: 4000 });
    const uiLiteral = await page.locator('[data-testid="command-literal-issue"]').innerText();
    const uiLiteralOk = uiLiteral.includes('کلمهٔ دستور فقط') && (await node()).literal === 'ember_cmd';
    await bumpUndo();
    await page.locator('[data-testid="command-permission"]').selectOption('all');
    await page.locator('[data-testid="command-permission-issue"]').waitFor({ timeout: 4000 });
    const uiPerm = await page.locator('[data-testid="command-permission-issue"]').innerText();
    const uiPermOk = uiPerm.includes('برای همه بازش نکن') && (await node()).permission === 'gamemasters';
    await bumpUndo();
    await page.locator('[data-testid="command-branch-1-literal"]').fill('greet');
    await page.locator('[data-testid="command-branch-1-literal"]').dispatchEvent('change');
    await page.locator('[data-testid="command-branch-1"] [data-testid="command-branch-issue"], [data-testid="command-branch-issue"]').first().waitFor({ timeout: 4000 });
    const uiBranchDup = await page.locator('[data-testid="command-branch-issue"]').allInnerTexts();
    const uiBranchDupOk = uiBranchDup.some((t) => t.includes('دو بار تکرار')) && (await node()).branches[1].literal === 'add';
    await bumpUndo();
    await page.locator('[data-testid="command-branch-0-action"]').selectOption('give_item');
    await page.locator('[data-testid="command-branch-issue"]').first().waitFor({ timeout: 4000 });
    const uiBranchAction = await page.locator('[data-testid="command-branch-issue"]').allInnerTexts();
    const uiBranchActionOk = uiBranchAction.some((t) => t.includes('آرگومان بازیکن')) && (await node()).branches[0].action === 'message';
    await bumpUndo();
    await page.locator('[data-testid="command-branch-1-arg-0-min"]').fill('200');
    await page.locator('[data-testid="command-branch-1-arg-0-min"]').dispatchEvent('change');
    await page.locator('[data-testid="command-branch-issue"]').first().waitFor({ timeout: 4000 });
    const uiArgRange = await page.locator('[data-testid="command-branch-issue"]').allInnerTexts();
    const uiArgRangeOk = uiArgRange.some((t) => t.includes('کمترین عدد آرگومان')) && (await node()).branches[1].arguments[0].min === 1;
    await bumpUndo();
    await page.locator('[data-testid="command-branch-0-text"]').fill('سلام {nope}');
    await page.locator('[data-testid="command-branch-0-text"]').dispatchEvent('change');
    await page.locator('[data-testid="command-branch-issue"]').first().waitFor({ timeout: 4000 });
    const uiPlaceholder = await page.locator('[data-testid="command-branch-issue"]').allInnerTexts();
    const uiPlaceholderOk = uiPlaceholder.some((t) => t.includes('آرگومانی با این اسم نداری')) && (await node()).branches[0].text.includes('{count}');
    await bumpUndo();

    // Create flow via UI: duplicate error, valid command defaults, delete + undo.
    await page.locator('[data-testid="command-new"]').click();
    await page.locator('[data-testid="command-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-command-fa"]').fill('دستور تست');
    await page.locator('[data-testid="new-command-en"]').fill('Test Command');
    await page.locator('[data-testid="new-command-id"]').fill('firecraft:ember_cmd');
    await page.locator('[data-testid="create-command-submit"]').click();
    await page.locator('[data-testid="command-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="command-create-error"]').innerText();
    const dupUiOk =
      (dupText.includes('قبلاً') || dupText.includes('از قبل')) &&
      Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'command').length === 1;
    await page.locator('[data-testid="new-command-id"]').fill('firecraft:test_cmd');
    await page.locator('[data-testid="create-command-submit"]').click();
    await page.waitForFunction(
      () =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'command' && n.id === 'firecraft:test_cmd'
        ),
      null,
      { timeout: 5000, polling: 60 }
    );
    const mini = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'command' && n.id === 'firecraft:test_cmd');
    const miniPreview = (await snapshot()).commandPreview[mini.uuid];
    const createOk =
      mini.literal === 'test_cmd' &&
      mini.permission === 'gamemasters' &&
      mini.nameFa === 'دستور تست' &&
      mini.nameEn === 'Test Command' &&
      mini.branches.length === 1 &&
      mini.branches[0].literal === 'hello' &&
      mini.branches[0].action === 'message' &&
      mini.branches[0].text.includes('سلام') &&
      miniPreview.summary.includes('firecraft:test_cmd|literal:test_cmd|perm:gamemasters|branches:1|args:0|actions:message');
    // Warning-only edits on the new non-mutating command: empty branches + open permission.
    const beforeNewRm = await rev();
    await page.locator('[data-testid="command-branch-remove-0"]').click();
    await waitRev(beforeNewRm);
    const emptyWarnOk =
      (await snapshot()).project.nodes[mini.uuid].branches.length === 0 &&
      (await snapshot()).validation.warnings.some((w) => w.code === 'command.branches_empty' && w.nodeUuid === mini.uuid) &&
      (await page.locator('[data-testid="command-branch-empty"]').innerText()).includes('هنوز شاخه‌ای نداری');
    await undoOne();
    const emptyUndoOk =
      (await snapshot()).project.nodes[mini.uuid].branches.length === 1 &&
      (await snapshot()).validation.warnings.length === 0;
    await selectChange('command-permission', 'all');
    const openPermUi = await page.locator('[data-testid="command-permission-issue"]').innerText();
    const openWarnOk =
      (await snapshot()).project.nodes[mini.uuid].permission === 'all' &&
      (await snapshot()).validation.warnings.some((w) => w.code === 'command.permission_open' && w.nodeUuid === mini.uuid) &&
      openPermUi.includes('برای همه بازه');
    await undoOne();
    const openUndoOk =
      (await snapshot()).project.nodes[mini.uuid].permission === 'gamemasters' &&
      (await snapshot()).validation.warnings.length === 0;
    const beforeDel = await rev();
    await page.locator('[data-testid="command-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:test_cmd');
    const createFlowOk = dupUiOk && createOk && emptyWarnOk && emptyUndoOk && openWarnOk && openUndoOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across command fields and create.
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
    const set = (update) => ({ cmd: 'SetCommandField', uuid: CMD, update });
    const base = clone(c0);
    const branches = clone(base.branches);
    const withFirst = (patch) => {
      const b = clone(branches);
      b[0] = { ...b[0], ...patch };
      return b;
    };
    let rejectsOk = true;
    rejectsOk = (await expectReject(set({ field: 'literal', value: 'give' }), 'literal', 'اسم دستور خود بازیه')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'literal', value: 'Bad Name' }), 'literal', 'کلمهٔ دستور فقط')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'permission', value: 'all' }), 'permission', 'برای همه بازش نکن')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ literal: 'Bad Name' }) }), 'branches[0].literal', 'کلمهٔ شاخه')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: (() => { const b = clone(branches); b[1].literal = 'greet'; return b; })() }), 'branches[1].literal', 'دو بار تکرار')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ arguments: Array.from({ length: 7 }, (_, i) => ({ name: `a${i}`, kind: 'integer', min: 1, max: 9, choices: [] })) }) }), 'branches[0].arguments', 'حداکثر ۶ آرگومان')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: (() => { const b = clone(branches); b[0].arguments[0].name = 'Bad Name'; return b; })() }), 'branches[0].arguments[0].name', 'اسم آرگومان')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: (() => { const b = clone(branches); b[0].arguments[0].min = 12; b[0].arguments[0].max = 4; return b; })() }), 'branches[0].arguments[0].min', 'کمترین عدد آرگومان')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: (() => { const b = clone(branches); b[0].arguments[0].choices = ['ember']; return b; })() }), 'branches[0].arguments[0].choices', 'فقط برای آرگومان متنی')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: (() => { const b = clone(branches); b[0].arguments[1].choices = ['bad choice']; return b; })() }), 'branches[0].arguments[1].choices[0]', 'پیشنهاد تکمیل باید')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ text: '' }) }), 'branches[0].text', 'متن پیام این شاخه خالیه')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ text: 'سلام {missing}' }) }), 'branches[0].text', 'آرگومانی با این اسم نداری')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ action: 'sum', arguments: [{ name: 'word', kind: 'string', min: 0, max: 0, choices: [] }] }) }), 'branches[0].action', 'حداقل یه آرگومان عددی')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ action: 'heal_player' }) }), 'branches[0].action', 'یه آرگومان بازیکن')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ action: 'give_item' }) }), 'branches[0].action', 'یه آرگومان بازیکن')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'branches', value: withFirst({ action: 'give_item', arguments: [{ name: 'target', kind: 'player', min: 0, max: 0, choices: [] }], text: 'firecraft:no_such_item' }) }), 'branches[0].text', 'پیدا نشد')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateCommand', id: 'firecraft:ember_cmd', nameFa: 'تکراری', nameEn: 'Dup', literal: null }, 'id', 'قبلاً')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateCommand', id: 'other:cmd', nameFa: 'بد', nameEn: 'Bad', literal: null }, 'id', 'firecraft')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateCommand', id: 'firecraft:bad_cmd', nameFa: 'بد', nameEn: 'Bad', literal: 'give' }, 'literal', 'اسم دستور خود بازیه')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateCommand', id: 'firecraft:bad_cmd2', nameFa: 'بد', nameEn: 'Bad', literal: 'ember_cmd' }, 'literal', 'دستور دیگه‌ای')) && rejectsOk;
    // Remove the accidental duplicate-literal reject above if it was a no-op; duplicate literal is checked with CreateCommand below.
    rejectsOk = rejectsOk && rejects.length > 0;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      previewDomOk,
      titleFaOk,
      titleFaUndoOk,
      titleEnOk,
      literalOk,
      literalUndoOk,
      permissionOk,
      permissionUndoOk,
      branchLiteralOk,
      branchLiteralUndoOk,
      branchTextOk,
      branchTextUndoOk,
      argNameOk,
      argNameUndoOk,
      argKindOk,
      argKindUndoOk,
      argRangeOk,
      argRangeUndoOk,
      choicesOk,
      choicesUndoOk,
      addArgOk,
      addArgUndoOk,
      addBranchOk,
      addBranchUndoOk,
      rmBranchOk,
      rmBranchUndoOk,
      rmArgOk,
      rmArgUndoOk,
      uiVanillaOk,
      uiLiteralOk,
      uiPermOk,
      uiBranchDupOk,
      uiBranchActionOk,
      uiArgRangeOk,
      uiPlaceholderOk,
      createFlowOk,
      rejectsOk,
      rejects
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'previewDomOk',
      'titleFaOk', 'titleFaUndoOk', 'titleEnOk', 'literalOk', 'literalUndoOk',
      'permissionOk', 'permissionUndoOk', 'branchLiteralOk', 'branchLiteralUndoOk',
      'branchTextOk', 'branchTextUndoOk', 'argNameOk', 'argNameUndoOk',
      'argKindOk', 'argKindUndoOk', 'argRangeOk', 'argRangeUndoOk',
      'choicesOk', 'choicesUndoOk', 'addArgOk', 'addArgUndoOk',
      'addBranchOk', 'addBranchUndoOk', 'rmBranchOk', 'rmBranchUndoOk',
      'rmArgOk', 'rmArgUndoOk', 'uiVanillaOk', 'uiLiteralOk', 'uiPermOk',
      'uiBranchDupOk', 'uiBranchActionOk', 'uiArgRangeOk', 'uiPlaceholderOk',
      'createFlowOk', 'rejectsOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/command-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
