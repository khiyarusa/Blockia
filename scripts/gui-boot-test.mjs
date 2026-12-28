#!/usr/bin/env node
// Stage 31 gate: export + Gradle build GUI demo mod, client check (compiled
// client Screen/MenuScreens registration + background PNG), boot on fresh
// headless Fabric 26.4.1, logged GUI entries and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4429;
const exportDir = '/tmp/blockia-gui-boot-export';
const projectDir = '/tmp/blockia-gui-boot-project';
const EXPECTED = ['firecraft:ember_chest|9x3|slots:27|total:63|player:true|rules:2|bg:generated'];

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--gui-demo', '--project-dir', projectDir],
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

  try {
    const exportRes = await fetch(`http://127.0.0.1:${port}/api/export`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, build: true, confirmOverwrite: true })
    }).then((r) => r.json());
    if (!exportRes.ok) {
      console.error('gui export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });

    // Client check before boot: the generated client Screen, MenuScreens
    // registration, menu slot wiring and 176x166 background were compiled by
    // Gradle into the jar (headless server cannot open a client display).
    const readText = (p) => (existsSync(resolve(exportDir, p)) ? readFileSync(resolve(exportDir, p), 'utf8') : '');
    const screenSrc = readText('src/client/java/com/blockia/firecraft/client/EmberChestScreen.java');
    const clientSrc = readText('src/client/java/com/blockia/firecraft/client/FirecraftClient.java');
    const menuSrc = readText('src/main/java/com/blockia/firecraft/menu/EmberChestMenu.java');
    const menusSrc = readText('src/main/java/com/blockia/firecraft/registry/ModMenus.java');
    const bgPng = readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/textures/gui/ember_chest.png'));
    const bgSize = pngSize(bgPng);
    const clientCheck = {
      screenExtendsContainerScreen: screenSrc.includes('extends AbstractContainerScreen<EmberChestMenu>'),
      screenBackgroundBlit: screenSrc.includes('GuiPipeline.TEXTURED') && screenSrc.includes('textures/gui/ember_chest.png') && screenSrc.includes('extractBackground(GuiGraphicsExtractor'),
      screenLabels: screenSrc.includes('extractLabels(GuiGraphicsExtractor') && screenSrc.includes('playerInventoryTitle'),
      screenDimensions: screenSrc.includes('super(menu, inventory, title, 176, 166);'),
      screenRegistered: clientSrc.includes('BuiltInClientRegistries.MENU_SCREEN') && clientSrc.includes('MenuScreens.register(screenRegistry, ModMenus.EMBER_CHEST, EmberChestScreen::new);'),
      menuSlots: (menuSrc.match(/new Slot\(container, /g) ?? []).length === 27 && menuSrc.includes('addStandardInventorySlots(playerInventory, 8, 84);'),
      shiftRules: menuSrc.includes('quickMoveStack(Player player, int index)') && menuSrc.includes('moveItemStackTo(stack, 27, 63, true)') && menuSrc.includes('moveItemStackTo(stack, 0, 27, false)'),
      menuRegistered: menusSrc.includes('BuiltInRegistries.MENU') && menusSrc.includes('new MenuType<>(EmberChestMenu::new, FeatureFlags.VANILLA_SET)'),
      backgroundPng: bgSize?.width === 176 && bgSize?.height === 166
    };
    const clientOk = Object.values(clientCheck).every(Boolean);
    writeFileSync(
      resolve(root, 'boot-logs/stage31-gui-client.json'),
      JSON.stringify({ clientCheck, ok: clientOk, backgroundPng: bgSize }, null, 2) + '\n'
    );

    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 240 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage31-gui-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia guis:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia guis:') + 'Blockia guis:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const badGuiLog =
      (lower.includes('failed to parse') && (lower.includes('menu') || lower.includes('gui'))) ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:menu') ||
      lower.includes('could not execute entrypoint');
    const cleanGuiLog = !badGuiLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modMenusClass = jarFiles.has('com/blockia/firecraft/registry/ModMenus.class');
    const menuClass = jarFiles.has('com/blockia/firecraft/menu/EmberChestMenu.class');
    const screenClass = jarFiles.has('com/blockia/firecraft/client/EmberChestScreen.class');
    const clientClass = jarFiles.has('com/blockia/firecraft/client/FirecraftClient.class');
    const bgInJar = jarFiles.has('assets/firecraft/textures/gui/ember_chest.png');
    const faInJar = jarFiles.has('assets/firecraft/lang/fa_ir.json');
    const enInJar = jarFiles.has('assets/firecraft/lang/en_us.json');
    const unzipText = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'utf8' }).stdout || '';
    let langOk = false;
    if (faInJar && enInJar) {
      const fa = JSON.parse(unzipText('assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(unzipText('assets/firecraft/lang/en_us.json'));
      langOk = fa['container.firecraft.ember_chest'] === 'صندوق اخگر' && en['container.firecraft.ember_chest'] === 'Ember Chest';
    }

    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      mobsOk: boot.mobsOk,
      worldgenOk: boot.worldgenOk,
      enchantmentsOk: boot.enchantmentsOk,
      effectsOk: boot.effectsOk,
      soundsOk: boot.soundsOk,
      guisOk: boot.guisOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      clientOk,
      clientCheck,
      modMenusClass,
      menuClass,
      screenClass,
      clientClass,
      bgInJar,
      langOk,
      entriesOk,
      cleanGuiLog,
      guiEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      guiLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage31-gui-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      boot.worldgenOk &&
      boot.enchantmentsOk &&
      boot.effectsOk &&
      boot.soundsOk === true &&
      boot.guisOk === true &&
      boot.cleanShutdown &&
      clientOk &&
      modMenusClass && menuClass && screenClass && clientClass &&
      bgInJar && langOk && entriesOk && cleanGuiLog;
    if (!ok) {
      console.error('gui boot log tail:');
      console.error((boot.logLines ?? []).slice(-70).join('\n'));
      process.exitCode = 1;
    }
  } finally {
    server.kill();
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
