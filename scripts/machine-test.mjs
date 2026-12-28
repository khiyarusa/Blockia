#!/usr/bin/env node
// Stage 32 gate: machine presets, slot layout, process recipes, fuel/redstone
// modes, comparator/persistence toggles, GUI binding, Persian rejects/undo,
// create flow and exported block entity/menu/screen/assets.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4435;
const exportDir = '/tmp/blockia-machine-export';
const MACHINE = 'c3333333-3333-4333-8333-333333333333';
const GUI = 'c2222222-2222-4222-8222-222222222222';
const OTHER_GUI = 'c1111111-1111-4111-8111-111111111111';

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--machine-demo'],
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
    const m0 = snap0.project.nodes[MACHINE];
    const pv0 = snap0.machinePreview[MACHINE];
    const fixtureOk =
      m0.kind === 'machine' &&
      m0.id === 'firecraft:ember_furnace' &&
      m0.preset === 'furnace' &&
      m0.slotCount === 3 &&
      m0.inputSlot === 0 &&
      m0.fuelSlot === 1 &&
      m0.outputSlot === 2 &&
      m0.fuelItem === 'minecraft:coal' &&
      m0.fuelBurnTicks === 200 &&
      m0.redstoneMode === 'ignored' &&
      m0.comparator === true &&
      m0.persistence === true &&
      m0.guiRef === GUI &&
      m0.processes.length === 1 &&
      m0.processes[0].inputItem === 'minecraft:raw_iron' &&
      m0.processes[0].outputItem === 'minecraft:iron_ingot' &&
      m0.processes[0].processTicks === 10 &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      pv0.slotCount === 3 &&
      pv0.slots.length === 3 &&
      pv0.slots[0].roleFa === 'ورودی' &&
      pv0.slots[1].roleFa === 'سوخت' &&
      pv0.slots[2].roleFa === 'خروجی' &&
      pv0.processes.length === 1 &&
      pv0.texturePixels.length === 16 * 16 * 4 &&
      pv0.fuelLabelFa.includes('minecraft:coal') &&
      pv0.redstoneLabelFa.includes('ردستون') &&
      pv0.comparatorLabelFa.includes('روشن') &&
      pv0.persistenceLabelFa.includes('ذخیره') &&
      pv0.guiLabelFa.includes('صفحهٔ کورهٔ اخگر') &&
      pv0.comparatorFormulaFa.includes('پرشدگی خانه‌ها');

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const read = (p) => readFileSync(resolve(exportDir, p));
      const text = (p) => read(p).toString('utf8');
      const block = text('src/main/java/com/blockia/firecraft/block/EmberFurnaceBlock.java');
      const be = text('src/main/java/com/blockia/firecraft/blockentity/EmberFurnaceBlockEntity.java');
      const menu = text('src/main/java/com/blockia/firecraft/menu/EmberFurnaceMenu.java');
      const screen = text('src/client/java/com/blockia/firecraft/client/EmberFurnaceScreen.java');
      const machines = text('src/main/java/com/blockia/firecraft/registry/ModMachines.java');
      const machineBlocks = text('src/main/java/com/blockia/firecraft/registry/ModMachineBlocks.java');
      const items = text('src/main/java/com/blockia/firecraft/registry/ModItems.java');
      const client = text('src/client/java/com/blockia/firecraft/client/FirecraftClient.java');
      const mainJava = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
      const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
      const apis = text('BLOCKIA-APIS.md');
      const blockPng = pngSize(read('src/main/resources/assets/firecraft/textures/block/ember_furnace.png'));
      const bgPng = pngSize(read('src/main/resources/assets/firecraft/textures/gui/ember_furnace_gui.png'));
      const blockOk =
        block.includes('public class EmberFurnaceBlock extends BaseEntityBlock') &&
        block.includes('return machine.getComparatorOutput();') &&
        block.includes('player.openMenu(machine);');
      const beOk =
        be.includes('extends BlockEntity implements Container, WorldlyContainer, MenuProvider') &&
        be.includes('SLOT_COUNT = 3') &&
        be.includes('PROCESS_INPUT = new String[]{"minecraft:raw_iron"}') &&
        be.includes('PROCESS_OUTPUT = new String[]{"minecraft:iron_ingot"}') &&
        be.includes('PROCESS_TICKS = new int[]{10}') &&
        be.includes('ContainerHelper.saveAllItems(output, this.items);') &&
        be.includes('ContainerHelper.loadAllItems(input, this.items);') &&
        be.includes('AbstractContainerMenu.getRedstoneSignalFromContainer(this)') &&
        be.includes('level.hasNeighborSignal(pos)') &&
        be.includes('getSlotsForFace(Direction side)') &&
        be.includes('canPlaceItemThroughFace') &&
        be.includes('canTakeItemThroughFace');
      const menuOk =
        menu.includes('extends AbstractContainerMenu') &&
        menu.includes('super(ModMachines.EMBER_FURNACE_MENU, containerId);') &&
        menu.includes('new Slot(container, 2, 44, 18, Slot.Section.CONTAINER)') &&
        menu.includes('this.addStandardInventorySlots(playerInventory, 8, 48);') &&
        menu.includes('moveItemStackTo(stack, 3, 39, true)') &&
        menu.includes('moveItemStackTo(stack, 0, 3, false)');
      const screenOk =
        screen.includes('extends AbstractContainerScreen<EmberFurnaceMenu>') &&
        screen.includes('super(menu, inventory, title, 176, 130);') &&
        screen.includes('textures/gui/ember_furnace_gui.png') &&
        screen.includes('GuiPipeline.TEXTURED');
      const registryOk =
        machines.includes('Registry.register(BuiltInRegistries.BLOCK_ENTITY_TYPE, FirecraftMod.id("ember_furnace"), new BlockEntityType<>(EmberFurnaceBlockEntity::new, Set.of(ModMachineBlocks.EMBER_FURNACE)))') &&
        machines.includes('new MenuType<>(EmberFurnaceMenu::new, FeatureFlags.VANILLA_SET)') &&
        machines.includes('Blockia machines:') &&
        machineBlocks.includes('public static final EmberFurnaceBlock EMBER_FURNACE') &&
        items.includes('public static final Item EMBER_FURNACE = register("ember_furnace", new BlockItem(ModMachineBlocks.EMBER_FURNACE');
      const clientOk =
        client.includes('MenuScreens.register(screenRegistry, ModMachines.EMBER_FURNACE_MENU, EmberFurnaceScreen::new);') &&
        mainJava.includes('ModMachineBlocks.register();') &&
        mainJava.includes('ModMachines.register();');
      const assetsOk =
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/blockstates/ember_furnace.json')) &&
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/models/block/ember_furnace.json')) &&
        existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/models/item/ember_furnace.json')) &&
        existsSync(resolve(exportDir, 'src/main/resources/data/firecraft/loot_table/blocks/ember_furnace.json')) &&
        blockPng?.width === 16 && blockPng?.height === 16 &&
        bgPng?.width === 176 && bgPng?.height === 130;
      const langOk =
        fa['block.firecraft.ember_furnace'] === 'کورهٔ اخگر' &&
        fa['container.firecraft.ember_furnace'] === 'کورهٔ اخگر' &&
        en['block.firecraft.ember_furnace'] === 'Ember Furnace' &&
        apis.includes('BaseEntityBlock') && apis.includes('WorldlyContainer') && apis.includes('saveAllItems');
      exportFilesOk = blockOk && beOk && menuOk && screenOk && registryOk && clientOk && assetsOk && langOk;
      metrics.exportDetail = { blockOk, beOk, menuOk, screenOk, registryOk, clientOk, assetsOk, langOk };
    }

    // Page 1: 3D machine scene telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_furnace');
      window.__blockiaApp.openScreen('machines');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getMachineVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const mv = await previewPage.evaluate(() => window.__blockiaPreview.getMachineVisual());
    const preview3dOk =
      mv.active === true && mv.preset === 'furnace' && mv.slotCount === 3 && mv.processes === 1;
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
      window.__blockiaApp.selectByRegistryId('firecraft:ember_furnace');
      window.__blockiaApp.openScreen('machines');
    });
    await page.locator('[data-testid="machine-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const node = async (uuid = MACHINE) => (await snapshot()).project.nodes[uuid];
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

    const sectionText = await page.locator('[data-testid="machine-section"]').innerText();
    const syncText = await page.locator('[data-testid="machine-sync-note"]').innerText();
    const cmpNote = await page.locator('[data-testid="machine-comparator-note"]').innerText();
    const exportText = await page.locator('[data-testid="machine-export-section"]').innerText();
    const slotBoxes = await page.locator('[data-testid="machine-slot-box"]').evaluateAll((els) =>
      els.map((e) => ({ index: e.getAttribute('data-slot-index'), role: e.getAttribute('data-role') }))
    );
    const processPreview = await page.locator('[data-testid="machine-process-preview"]').innerText();
    const humanCopy =
      sectionText.includes('نمای ماشین و خانه‌ها') &&
      sectionText.includes('نوع، خانه‌ها و سوخت') &&
      sectionText.includes('دستورهای پردازش') &&
      sectionText.includes('ردستون، مقایسه‌گر، ذخیره‌سازی و صفحهٔ رابط') &&
      sectionText.includes('پردازش سمت سرور، نمایش سمت بازیکن') &&
      syncText.includes('سرور') &&
      syncText.includes('بازیکن') &&
      syncText.includes('هاپر') &&
      cmpNote.includes('پرشدگی خانه‌ها') &&
      processPreview.includes('minecraft:raw_iron') &&
      processPreview.includes('minecraft:iron_ingot') &&
      exportText.includes('blockentity/EmberFurnaceBlockEntity.java') &&
      exportText.includes('textures/gui/ember_furnace_gui.png') &&
      !sectionText.includes('undefined');
    const previewDomOk =
      slotBoxes.length === 3 &&
      slotBoxes[0].role === 'ورودی' &&
      slotBoxes[1].role === 'سوخت' &&
      slotBoxes[2].role === 'خروجی' &&
      (await page.locator('[data-testid="machine-preview-section"] canvas').count()) === 1;

    // Options edits + undo.
    await selectChange('machine-redstone-mode', 'requires_signal');
    const redstoneOk = (await node()).redstoneMode === 'requires_signal' && (await page.locator('[data-testid="machine-preview-section"]').innerText()).includes('فقط با سیگنال ردستون');
    await undoOne();
    const redstoneUndoOk = (await node()).redstoneMode === 'ignored';
    const beforeCmp = await rev();
    await page.locator('[data-testid="machine-comparator"]').click();
    await waitRev(beforeCmp);
    const cmpOffOk = (await node()).comparator === false && (await page.locator('[data-testid="machine-preview-section"]').innerText()).includes('مقایسه‌گر خاموش');
    await undoOne();
    const cmpBackOk = (await node()).comparator === true;
    const beforePersist = await rev();
    await page.locator('[data-testid="machine-persistence"]').click();
    await waitRev(beforePersist);
    const persistOffOk = (await node()).persistence === false && (await page.locator('[data-testid="machine-preview-section"]').innerText()).includes('بعد از بستن دنیا');
    await undoOne();
    const persistBackOk = (await node()).persistence === true;

    // Slot/fuel edits + undo.
    await fillChange('machine-fuel-item', 'minecraft:charcoal');
    const fuelItemOk = (await node()).fuelItem === 'minecraft:charcoal';
    await undoOne();
    await fillChange('machine-fuel-ticks', 350);
    const fuelTicksOk = (await node()).fuelBurnTicks === 350;
    await undoOne();

    // Process edits + add/remove + undo + warning when empty.
    await fillChange('machine-process-0-ticks', 20);
    const ticksOk = (await node()).processes[0].processTicks === 20;
    await undoOne();
    await fillChange('machine-process-0-input-count', 2);
    const countOk = (await node()).processes[0].inputCount === 2;
    await undoOne();
    const beforeAdd = await rev();
    await page.locator('[data-testid="machine-process-add"]').click();
    await waitRev(beforeAdd);
    const added = await node();
    const addOk =
      added.processes.length === 2 &&
      added.processes[1].inputItem === 'minecraft:cobblestone' &&
      added.processes[1].outputItem === 'minecraft:gravel' &&
      added.processes[1].processTicks === 80;
    await undoOne();
    const beforeRemove = await rev();
    await page.locator('[data-testid="machine-process-remove-0"]').click();
    await waitRev(beforeRemove);
    const removed = await node();
    const removeWarnOk =
      removed.processes.length === 0 &&
      (await page.locator('[data-testid="machine-process-issue"]').innerText()).includes('هیچ دستور پردازشی');
    await undoOne();
    const processUndoOk = (await node()).processes.length === 1 && (await node()).processes[0].processTicks === 10;

    // Title edit + undo.
    await fillChange('machine-name-fa', 'کورهٔ آزمون');
    const titleOk = (await node()).nameFa === 'کورهٔ آزمون';
    await undoOne();
    const titleUndoOk = (await node()).nameFa === 'کورهٔ اخگر';

    // GUI unbind warning + rebind + undo.
    await selectChange('machine-gui-ref', '');
    const unbound = await node();
    const unboundSnap = await snapshot();
    const guiUnboundOk =
      unbound.guiRef === null &&
      unboundSnap.validation.warnings.some((w) => w.code === 'machine.gui_unbound' && w.nodeUuid === MACHINE) &&
      (await page.locator('[data-testid="machine-gui-issue"]').innerText()).includes('هنوز صفحهٔ رابطی');
    await fillChange('machine-slot-count', 4);
    const slots4Ok = (await node()).slotCount === 4 && (await page.locator('[data-testid="machine-slot-box"]').count()) === 4;
    await undoOne();
    const slotsBackOk = (await node()).slotCount === 3;
    await selectChange('machine-gui-ref', GUI);
    const rebindOk = (await node()).guiRef === GUI && (await snapshot()).validation.warnings.length === 0;
    await undoOne();
    await undoOne();
    const guiUndoOk = (await node()).guiRef === GUI && (await snapshot()).validation.warnings.length === 0;

    // Preset changes (unbind first because chest has 27 slots) then undo all.
    await selectChange('machine-gui-ref', '');
    await selectChange('machine-preset', 'chest');
    const chest = await node();
    const chestPv = (await snapshot()).machinePreview[MACHINE];
    const chestOk =
      chest.preset === 'chest' &&
      chest.slotCount === 27 &&
      chest.fuelSlot === null &&
      chest.processes.length === 0 &&
      (await page.locator('[data-testid="machine-slot-box"]').count()) === 27 &&
      chestPv.slots[0].roleFa === 'ذخیره';
    await selectChange('machine-preset', 'tank');
    const tank = await node();
    const tankOk = tank.preset === 'tank' && tank.slotCount === 2 && tank.fuelSlot === null && tank.outputSlot === 1 && tank.processes.length === 0;
    await undoOne();
    await undoOne();
    await undoOne();
    const presetUndoOk = (await node()).preset === 'furnace' && (await node()).guiRef === GUI && (await node()).slotCount === 3;

    // Create flow via UI: duplicate error, valid chest machine, delete + undo, undo create.
    await page.locator('[data-testid="machine-new"]').click();
    await page.locator('[data-testid="machine-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-machine-preset"]').selectOption('chest');
    await page.locator('[data-testid="new-machine-fa"]').fill('صندوق تست');
    await page.locator('[data-testid="new-machine-en"]').fill('Test Chest');
    await page.locator('[data-testid="new-machine-id"]').fill('firecraft:ember_furnace');
    await page.locator('[data-testid="create-machine-submit"]').click();
    await page.locator('[data-testid="machine-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="machine-create-error"]').innerText();
    const dupUiOk = dupText.includes('قبلاً') && Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'machine').length === 1;
    await page.locator('[data-testid="new-machine-id"]').fill('firecraft:test_chest');
    await page.locator('[data-testid="create-machine-submit"]').click();
    await page.waitForFunction(
      () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => n.kind === 'machine' && n.id === 'firecraft:test_chest'),
      null,
      { timeout: 5000, polling: 60 }
    );
    const mini = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'machine' && n.id === 'firecraft:test_chest');
    const createOk =
      mini.preset === 'chest' && mini.slotCount === 27 && mini.processes.length === 0 && mini.guiRef === null &&
      (await page.locator('[data-testid="machine-slot-box"]').count()) === 27;
    const beforeDel = await rev();
    await page.locator('[data-testid="machine-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:test_chest');
    const createFlowOk = dupUiOk && createOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects across all machine families.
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
    const p = (inputItem, inputCount, outputItem, outputCount, processTicks) => ({ inputItem, inputCount, outputItem, outputCount, processTicks });
    let rejectsOk = true;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'slotCount', value: 50 } }, 'slotCount')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'slotCount', value: 1 } }, 'slotCount')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'inputSlot', value: 9 } }, 'inputSlot')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'outputSlot', value: 0 } }, 'outputSlot')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'fuelSlot', value: null } }, 'fuelSlot')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'fuelSlot', value: 2 } }, 'fuelSlot')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'fuelItem', value: 'bad item' } }, 'fuelItem')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'fuelBurnTicks', value: 0 } }, 'fuelBurnTicks')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'processes', value: [p('bad id', 1, 'minecraft:iron_ingot', 1, 20)] } }, 'processes[0].inputItem')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'processes', value: [p('minecraft:raw_iron', 1, 'minecraft:iron_ingot', 1, 1)] } }, 'processes[0].processTicks')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'processes', value: [p('minecraft:raw_iron', 0, 'minecraft:iron_ingot', 1, 20)] } }, 'processes[0].inputCount')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'processes', value: [p('minecraft:raw_iron', 1, 'minecraft:iron_ingot', 65, 20)] } }, 'processes[0].outputCount')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'processes', value: [p('minecraft:iron_ore', 1, 'minecraft:iron_ore', 1, 20)] } }, 'processes[0].outputItem')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'processes', value: [p('minecraft:iron_ore', 1, 'minecraft:iron_ingot', 1, 20), p('minecraft:iron_ore', 1, 'minecraft:gold_ingot', 1, 20)] } }, 'processes[1].inputItem')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'guiRef', value: OTHER_GUI } }, 'guiRef')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetMachineField', uuid: MACHINE, update: { field: 'guiRef', value: 'missing-gui' } }, 'guiRef')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateMachine', id: 'firecraft:ember_furnace', nameFa: 'تکراری', nameEn: 'Dup', preset: 'furnace' }, 'id')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateMachine', id: 'firecraft:ember_block', nameFa: 'تداخل', nameEn: 'Conflict', preset: 'furnace' }, 'id')) && rejectsOk;

    // Delete guard: bound GUI cannot be deleted while machine references it.
    const delGui = await cmd({ cmd: 'DeleteNode', uuid: GUI });
    const deleteGuardOk =
      !delGui.ok &&
      delGui.error?.messageFa?.includes('firecraft:ember_furnace') === true &&
      delGui.error?.messageFa?.includes('guiRef') === true;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      previewDomOk,
      redstoneOk,
      redstoneUndoOk,
      cmpOffOk,
      cmpBackOk,
      persistOffOk,
      persistBackOk,
      fuelItemOk,
      fuelTicksOk,
      slots4Ok,
      slotsBackOk,
      ticksOk,
      countOk,
      addOk,
      removeWarnOk,
      processUndoOk,
      titleOk,
      titleUndoOk,
      guiUnboundOk,
      rebindOk,
      guiUndoOk,
      chestOk,
      tankOk,
      presetUndoOk,
      createFlowOk,
      rejectsOk,
      rejects,
      deleteGuardOk
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'previewDomOk', 'redstoneOk',
      'redstoneUndoOk', 'cmpOffOk', 'cmpBackOk', 'persistOffOk', 'persistBackOk', 'fuelItemOk', 'fuelTicksOk',
      'slots4Ok', 'slotsBackOk', 'ticksOk', 'countOk', 'addOk', 'removeWarnOk', 'processUndoOk', 'titleOk',
      'titleUndoOk', 'guiUnboundOk', 'rebindOk', 'guiUndoOk', 'chestOk', 'tankOk', 'presetUndoOk',
      'createFlowOk', 'rejectsOk', 'deleteGuardOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/machine-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
