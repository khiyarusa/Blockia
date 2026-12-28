#!/usr/bin/env node
// Stage 31 gate: GUI slot canvas, layout/preview data, background texture,
// slot index/overlap/bounds + shift-click validation, Persian rejects, undo,
// create flow, server/client split copy, exported menu/screen/background.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4428;
const exportDir = '/tmp/blockia-gui-export';
const GUI = 'c1111111-1111-4111-8111-111111111111';
const TEX = '33333333-3333-4333-8333-333333333333';

function pngSize(buf) {
  if (buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--gui-demo'],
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
    const g0 = snap0.project.nodes[GUI];
    const pv0 = snap0.guiPreview[GUI];
    const fixtureOk =
      g0.kind === 'gui_screen' &&
      g0.id === 'firecraft:ember_chest' &&
      g0.cols === 9 &&
      g0.rows === 3 &&
      g0.backgroundRef === null &&
      g0.playerInventory === true &&
      g0.slots.length === 27 &&
      g0.shiftClickRules.length === 2 &&
      g0.shiftClickRules[0].fromEnd === 26 &&
      g0.shiftClickRules[0].toStart === 27 &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      pv0.width === 176 &&
      pv0.height === 166 &&
      pv0.containerSlots === 27 &&
      pv0.totalSlots === 63 &&
      pv0.slots.length === 27 &&
      pv0.playerSlots.length === 36 &&
      pv0.backgroundPixels.length === 176 * 166 * 4 &&
      pv0.playerInvY === 84 &&
      pv0.playerLabelY === 72 &&
      pv0.slots[0].x === 8 &&
      pv0.slots[0].y === 18 &&
      pv0.slots[10].x === 26 &&
      pv0.slots[10].y === 36 &&
      pv0.shiftRuleLabelsFa.length === 2 &&
      pv0.backgroundSourceFa.includes('خودکار');
    const samplePixel0 = [...pv0.backgroundPixels.slice(0, 4)];

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const read = (p) => readFileSync(resolve(exportDir, p));
      const text = (p) => read(p).toString('utf8');
      const menu = text('src/main/java/com/blockia/firecraft/menu/EmberChestMenu.java');
      const menus = text('src/main/java/com/blockia/firecraft/registry/ModMenus.java');
      const screen = text('src/client/java/com/blockia/firecraft/client/EmberChestScreen.java');
      const client = text('src/client/java/com/blockia/firecraft/client/FirecraftClient.java');
      const mainJava = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
      const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
      const apis = text('BLOCKIA-APIS.md');
      const pngPath = resolve(exportDir, 'src/main/resources/assets/firecraft/textures/gui/ember_chest.png');
      const png = existsSync(pngPath) ? pngSize(read('src/main/resources/assets/firecraft/textures/gui/ember_chest.png')) : null;
      const menuOk =
        menu.includes('public class EmberChestMenu extends AbstractContainerMenu') &&
        menu.includes('CONTAINER_SLOTS = 27') &&
        menu.includes('TOTAL_SLOTS = 63') &&
        menu.includes('new Slot(container, 0, 8, 18, Slot.Section.CONTAINER)') &&
        menu.includes('new Slot(container, 26, 152, 54, Slot.Section.CONTAINER)') &&
        (menu.match(/new Slot\(container, /g) ?? []).length === 27 &&
        menu.includes('this.addStandardInventorySlots(playerInventory, 8, 84);') &&
        menu.includes('public ItemStack quickMoveStack(Player player, int index)') &&
        menu.includes('moveItemStackTo(stack, 27, 63, true)') &&
        menu.includes('moveItemStackTo(stack, 0, 27, false)');
      const menusOk =
        menus.includes('Registry.register(BuiltInRegistries.MENU, FirecraftMod.id("ember_chest"), new MenuType<>(EmberChestMenu::new, FeatureFlags.VANILLA_SET))') &&
        menus.includes('firecraft:ember_chest|9x3|slots:27|total:63|player:true|rules:2|bg:generated') &&
        menus.includes('Blockia guis:');
      const screenOk =
        screen.includes('public class EmberChestScreen extends AbstractContainerScreen<EmberChestMenu>') &&
        screen.includes('super(menu, inventory, title, 176, 166);') &&
        screen.includes('textures/gui/ember_chest.png') &&
        screen.includes('GuiPipeline.TEXTURED') &&
        screen.includes('public void extractBackground(GuiGraphicsExtractor graphics)') &&
        screen.includes('protected void extractLabels(GuiGraphicsExtractor graphics)') &&
        screen.includes('this.playerInventoryTitle');
      const clientOk =
        client.includes('BuiltInClientRegistries.MENU_SCREEN') &&
        client.includes('MenuScreens.register(screenRegistry, ModMenus.EMBER_CHEST, EmberChestScreen::new);') &&
        client.includes('@SuppressWarnings("unchecked")');
      const langOk =
        fa['container.firecraft.ember_chest'] === 'صندوق اخگر' &&
        en['container.firecraft.ember_chest'] === 'Ember Chest' &&
        mainJava.includes('ModMenus.register();');
      const pngOk = png?.width === 176 && png?.height === 166;
      const apisOk = apis.includes('AbstractContainerMenu') && apis.includes('MenuScreens.register') && apis.includes('Slot.Section');
      exportFilesOk = menuOk && menusOk && screenOk && clientOk && langOk && pngOk && apisOk;
      metrics.exportDetail = { menuOk, menusOk, screenOk, clientOk, langOk, pngOk, apisOk };
    }

    // Page 1: real 3D GUI scene telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_chest');
      window.__blockiaApp.openScreen('guis');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getGuiVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const gv = await previewPage.evaluate(() => window.__blockiaPreview.getGuiVisual());
    const preview3dOk =
      gv.active === true && gv.cols === 9 && gv.rows === 3 && gv.containerSlots === 27 && gv.playerSlots === 36;
    await previewContext.close();

    // Page 2: fast functional checks without WebGL.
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
      window.__blockiaApp.selectByRegistryId('firecraft:ember_chest');
      window.__blockiaApp.openScreen('guis');
    });
    await page.locator('[data-testid="gui-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const node = async (uuid = GUI) => (await snapshot()).project.nodes[uuid];
    const guiPv = async () => (await snapshot()).guiPreview[GUI];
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

    const sectionText = await page.locator('[data-testid="gui-section"]').innerText();
    const syncText = await page.locator('[data-testid="gui-sync-note"]').innerText();
    const exportText = await page.locator('[data-testid="gui-export-section"]').innerText();
    const canvasInfo = await page.locator('[data-testid="gui-canvas"]').evaluate((el) => ({
      width: el.getAttribute('data-width'),
      height: el.getAttribute('data-height'),
      slots: el.getAttribute('data-slots'),
      cells: el.querySelectorAll('.canvas-cell').length,
      playerGhosts: el.querySelectorAll('[data-testid="gui-player-slot"]').length,
      bgPixel: [...el.querySelector('canvas').getContext('2d').getImageData(0, 0, 1, 1).data]
    }));
    const humanCopy =
      sectionText.includes('بوم خانه‌ها') &&
      sectionText.includes('اندازه، پس‌زمینه و کیف بازیکن') &&
      sectionText.includes('قوانین Shift-click') &&
      sectionText.includes('عنوان صفحه') &&
      sectionText.includes('اول یه خانه رو انتخاب کن') &&
      syncText.includes('سمت سرور') &&
      syncText.includes('سمت بازیکن') &&
      exportText.includes('menu/EmberChestMenu.java') &&
      exportText.includes('textures/gui/ember_chest.png') &&
      !sectionText.includes('undefined');
    const canvasOk =
      canvasInfo.width === '176' &&
      canvasInfo.height === '166' &&
      canvasInfo.slots === '27' &&
      canvasInfo.cells === 27 &&
      canvasInfo.playerGhosts === 36 &&
      canvasInfo.bgPixel.length === 4 &&
      canvasInfo.bgPixel[3] === 255 &&
      canvasInfo.bgPixel[0] === samplePixel0[0] &&
      canvasInfo.bgPixel[1] === samplePixel0[1];

    // Slot canvas move (click selected slot 0 -> cell 1,0 swaps 0 and 1) + undo.
    await page.locator('[data-testid="gui-cell-1-0"]').click();
    await page.waitForFunction(
      () => {
        const g = window.__blockiaApp.getSnapshot().project.nodes['c1111111-1111-4111-8111-111111111111'];
        const s0 = g.slots.find((s) => s.index === 0);
        return s0 && s0.col === 1 && s0.row === 0;
      },
      null,
      { timeout: 5000, polling: 60 }
    );
    const moved = await node();
    const s0 = moved.slots.find((s) => s.index === 0);
    const s1 = moved.slots.find((s) => s.index === 1);
    const cellAfter = await page.locator('[data-testid="gui-cell-1-0"]').getAttribute('data-slot-index');
    const cell0After = await page.locator('[data-testid="gui-cell-0-0"]').getAttribute('data-slot-index');
    const slotMoveOk =
      s0.col === 1 && s0.row === 0 && s1.col === 0 && s1.row === 0 && s1.index === 1 &&
      cellAfter === '0' && cell0After === '1';
    await undoOne();
    const restored = await node();
    const moveUndoOk =
      restored.slots.find((s) => s.index === 0).col === 0 &&
      restored.slots.find((s) => s.index === 1).col === 1;

    // Size edits rebuild slots/rules, preview height updates, undo restores.
    await fillChange('gui-rows', 4);
    const rows4 = await node();
    const pvRows4 = await guiPv();
    const rowsDom = await page.locator('[data-testid="gui-canvas"]').evaluate((el) => ({
      height: el.getAttribute('data-height'),
      cells: el.querySelectorAll('.canvas-cell').length
    }));
    const rowsEditOk =
      rows4.rows === 4 &&
      rows4.slots.length === 36 &&
      rows4.shiftClickRules[0].fromEnd === 35 &&
      rows4.shiftClickRules[0].toStart === 36 &&
      pvRows4.height === 184 &&
      pvRows4.totalSlots === 72 &&
      rowsDom.height === '184' &&
      rowsDom.cells === 36;
    await undoOne();
    const rowsUndo = await node();
    const rowsUndoOk = rowsUndo.rows === 3 && rowsUndo.slots.length === 27 && rowsUndo.shiftClickRules[0].fromEnd === 26;
    await fillChange('gui-cols', 7);
    const cols7 = await node();
    const colsEditOk = cols7.cols === 7 && cols7.slots.length === 21 && cols7.shiftClickRules[0].fromEnd === 20 && cols7.shiftClickRules[0].toStart === 21;
    await undoOne();
    const colsUndoOk = (await node()).cols === 9 && (await node()).slots.length === 27;

    // Player inventory toggle changes height/ghost slots/rules + undo.
    const beforeToggle = await rev();
    await page.locator('[data-testid="gui-player-inventory"]').click();
    await waitRev(beforeToggle);
    const noPlayer = await node();
    const pvNoPlayer = await guiPv();
    const noPlayerDom = await page.locator('[data-testid="gui-canvas"]').evaluate((el) => ({
      height: el.getAttribute('data-height'),
      ghosts: el.querySelectorAll('[data-testid="gui-player-slot"]').length
    }));
    const playerOffOk =
      noPlayer.playerInventory === false &&
      noPlayer.shiftClickRules.length === 0 &&
      pvNoPlayer.height === 84 &&
      pvNoPlayer.totalSlots === 27 &&
      pvNoPlayer.playerSlots.length === 0 &&
      noPlayerDom.height === '84' &&
      noPlayerDom.ghosts === 0;
    await undoOne();
    const playerBack = await node();
    const playerBackOk = playerBack.playerInventory === true && playerBack.shiftClickRules.length === 2 && (await guiPv()).height === 166;

    // Background texture select: mismatch warning + preview pixel change + undo.
    await selectChange('gui-bg-ref', TEX);
    const bgSnap = await snapshot();
    const bgNode = bgSnap.project.nodes[GUI];
    const bgPv = bgSnap.guiPreview[GUI];
    const bgWarn = bgSnap.validation.warnings.some((w) => w.code === 'gui.background_mismatch' && w.nodeUuid === GUI);
    const bgIssueText = await page.locator('[data-testid="gui-bg-issue"]').innerText();
    const bgPixelsChanged = bgPv.backgroundPixels[0] !== samplePixel0[0] || bgPv.backgroundPixels[1] !== samplePixel0[1];
    const bgOk =
      bgNode.backgroundRef === TEX &&
      bgPv.backgroundSourceFa.includes('block/ember_crystal') &&
      bgWarn &&
      bgIssueText.includes('اندازهٔ بافت پس‌زمینه') &&
      bgPixelsChanged;
    await undoOne();
    const bgUndoOk = (await node()).backgroundRef === null && (await snapshot()).validation.warnings.length === 0;

    // Title edits + undo.
    await fillChange('gui-name-fa', 'صندوق آزمون');
    const titleFaOk = (await node()).nameFa === 'صندوق آزمون';
    await undoOne();
    await fillChange('gui-name-en', 'Test Chest');
    const titleEnOk = (await node()).nameEn === 'Test Chest';
    await undoOne();
    const titleUndoOk = (await node()).nameEn === 'Ember Chest' && (await node()).nameFa === 'صندوق اخگر';

    // Shift rule edit, remove/add/reset, Persian invalid rule error.
    await fillChange('gui-rule-0-from-end', 20);
    const ruleEditOk = (await node()).shiftClickRules[0].fromEnd === 20 && (await guiPv()).shiftRuleLabelsFa[0].includes('تا 20');
    await undoOne();
    const ruleEditUndoOk = (await node()).shiftClickRules[0].fromEnd === 26;
    const beforeRemove = await rev();
    await page.locator('[data-testid="gui-rule-remove-1"]').click();
    await waitRev(beforeRemove);
    const afterRemove = await node();
    const removeOk = afterRemove.shiftClickRules.length === 1;
    const beforeAdd = await rev();
    await page.locator('[data-testid="gui-add-rule"]').click();
    await waitRev(beforeAdd);
    const afterAdd = await node();
    const addOk =
      afterAdd.shiftClickRules.length === 2 &&
      afterAdd.shiftClickRules[1].fromStart === 27 &&
      afterAdd.shiftClickRules[1].fromEnd === 27 &&
      afterAdd.shiftClickRules[1].toStart === 62 &&
      afterAdd.shiftClickRules[1].toEnd === 62;
    await undoOne();
    await undoOne();
    const ruleUndoOk = (await node()).shiftClickRules.length === 2 && (await node()).shiftClickRules[0].fromEnd === 26;
    // Invalid UI rule shows exact Persian error without committing.
    const revBadRule = await rev();
    await page.locator('[data-testid="gui-rule-0-to-end"]').fill('999');
    await page.locator('[data-testid="gui-rule-0-to-end"]').dispatchEvent('change');
    await page.locator('[data-testid="gui-shift-issue"]').waitFor({ timeout: 3000 });
    const shiftErrText = await page.locator('[data-testid="gui-shift-issue"]').innerText();
    const uiRuleRejectOk =
      (await rev()) === revBadRule &&
      shiftErrText.includes('خانه‌های این صفحه') &&
      (await node()).shiftClickRules[0].toEnd === 62;
    await page.locator('[data-testid="gui-rule-0-to-end"]').fill('62');
    await page.locator('[data-testid="gui-rule-0-to-end"]').dispatchEvent('change');
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="gui-shift-issue"]').length === 0,
      null,
      { timeout: 3000, polling: 60 }
    );
    const resetRulesOk =
      (await node()).shiftClickRules[0].toEnd === 62 &&
      (await page.locator('[data-testid="gui-shift-issue"]').count()) === 0;

    // Create flow via UI: duplicate error, valid create, delete + undo, undo create.
    await page.locator('[data-testid="gui-new"]').click();
    await page.locator('[data-testid="gui-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-gui-cols"]').fill('5');
    await page.locator('[data-testid="new-gui-rows"]').fill('2');
    await page.locator('[data-testid="new-gui-fa"]').fill('صفحهٔ کوچک');
    await page.locator('[data-testid="new-gui-en"]').fill('Mini Screen');
    await page.locator('[data-testid="new-gui-id"]').fill('firecraft:ember_chest');
    await page.locator('[data-testid="create-gui-submit"]').click();
    await page.locator('[data-testid="gui-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="gui-create-error"]').innerText();
    const dupUiOk = dupText.includes('قبلاً') && Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'gui_screen').length === 1;
    await page.locator('[data-testid="new-gui-id"]').fill('firecraft:mini_gui');
    await page.locator('[data-testid="create-gui-submit"]').click();
    await page.waitForFunction(
      () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => n.kind === 'gui_screen' && n.id === 'firecraft:mini_gui'),
      null,
      { timeout: 5000, polling: 60 }
    );
    const snapMini = await snapshot();
    const mini = Object.values(snapMini.project.nodes).find((n) => n.kind === 'gui_screen' && n.id === 'firecraft:mini_gui');
    const miniPv = snapMini.guiPreview[mini.uuid];
    const createOk =
      mini.cols === 5 && mini.rows === 2 && mini.slots.length === 10 &&
      mini.shiftClickRules.length === 2 && mini.shiftClickRules[0].fromEnd === 9 &&
      miniPv.height === 148 && miniPv.totalSlots === 46 &&
      (await page.locator('[data-testid="gui-canvas"]').getAttribute('data-slots')) === '10';
    const delBefore = await rev();
    await page.locator('[data-testid="gui-delete"]').click();
    await waitRev(delBefore);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:mini_gui');
    const createFlowOk = dupUiOk && createOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across slot index, ranges, sizes, references, shift rules.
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
    let rejectsOk = true;
    rejectsOk = (await expectReject({ cmd: 'MoveSlot', guiUuid: GUI, slotIndex: 0, col: 9, row: 0 }, 'col', 'ستون')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'MoveSlot', guiUuid: GUI, slotIndex: 0, col: 0, row: 3 }, 'row', 'ردیف')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'MoveSlot', guiUuid: GUI, slotIndex: 999, col: 0, row: 0 }, 'slotIndex', 'خانه')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'rows', value: 9 } }, 'rows')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'cols', value: 0 } }, 'cols')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'backgroundRef', value: 'missing-texture' } }, 'backgroundRef')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'shiftClickRules', value: [{ fromStart: 10, fromEnd: 5, toStart: 0, toEnd: 3 }] } }, 'shiftClickRules[0].fromStart')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'shiftClickRules', value: [{ fromStart: 0, fromEnd: 26, toStart: 27, toEnd: 999 }] } }, 'shiftClickRules[0].toEnd')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'shiftClickRules', value: [{ fromStart: 0, fromEnd: 10, toStart: 5, toEnd: 20 }] } }, 'shiftClickRules[0].toStart')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'shiftClickRules', value: [{ fromStart: 0, fromEnd: 10, toStart: 30, toEnd: 40 }, { fromStart: 5, fromEnd: 12, toStart: 50, toEnd: 60 }] } }, 'shiftClickRules[1].fromStart')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateGui', id: 'firecraft:ember_chest', nameFa: 'تکراری', nameEn: 'Dup', rows: 3, cols: 9, backgroundRef: null }, 'id')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateGui', id: 'firecraft:bad_gui', nameFa: 'بد', nameEn: 'Bad', rows: 9, cols: 9, backgroundRef: null }, 'rows')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateGui', id: 'firecraft:bad_bg', nameFa: 'بد', nameEn: 'Bad', rows: 3, cols: 9, backgroundRef: 'missing-tex' }, 'backgroundRef')) && rejectsOk;

    // Delete guard: a texture used as a GUI background cannot be deleted.
    const createdTex = await cmd({
      cmd: 'CreateTexture',
      id: 'firecraft:gui_guard_tex',
      size: 16,
      fillRgba: [80, 60, 40, 255],
      provenance: null
    });
    const guardUuid = createdTex.outcome?.createdNodes?.[0];
    const setBg = await cmd({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'backgroundRef', value: guardUuid } });
    const delTex = await cmd({ cmd: 'DeleteNode', uuid: guardUuid });
    const deleteGuardOk =
      setBg.ok &&
      !delTex.ok &&
      delTex.error?.messageFa?.includes('firecraft:ember_chest') === true &&
      delTex.error?.messageFa?.includes('backgroundRef') === true;
    const clearBg = await cmd({ cmd: 'SetGuiField', uuid: GUI, update: { field: 'backgroundRef', value: null } });
    const delTexAfter = await cmd({ cmd: 'DeleteNode', uuid: guardUuid });
    const clearBgOk = clearBg.ok && (await node()).backgroundRef === null && delTexAfter.ok === true;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      canvasOk,
      slotMoveOk,
      moveUndoOk,
      rowsEditOk,
      rowsUndoOk,
      colsEditOk,
      colsUndoOk,
      playerOffOk,
      playerBackOk,
      bgOk,
      bgUndoOk,
      titleFaOk,
      titleEnOk,
      titleUndoOk,
      ruleEditOk,
      ruleEditUndoOk,
      removeOk,
      addOk,
      ruleUndoOk,
      uiRuleRejectOk,
      resetRulesOk,
      createFlowOk,
      rejectsOk,
      rejects,
      deleteGuardOk,
      clearBgOk
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'canvasOk', 'slotMoveOk',
      'moveUndoOk', 'rowsEditOk', 'rowsUndoOk', 'colsEditOk', 'colsUndoOk', 'playerOffOk', 'playerBackOk',
      'bgOk', 'bgUndoOk', 'titleFaOk', 'titleEnOk', 'titleUndoOk', 'ruleEditOk', 'ruleEditUndoOk',
      'removeOk', 'addOk', 'ruleUndoOk', 'uiRuleRejectOk', 'resetRulesOk', 'createFlowOk', 'rejectsOk',
      'deleteGuardOk', 'clearBgOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/gui-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
