#!/usr/bin/env node
// Stage 32 gate: export + Gradle build machine demo mod, verify jar/langs/
// textures, boot on fresh headless Fabric 26.4.1, assert machine processing,
// comparator, persistence reload and hopper extraction in boot harness, clean log.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4434;
const exportDir = '/tmp/blockia-machine-boot-export';
const projectDir = '/tmp/blockia-machine-boot-project';
const EXPECTED = [
  'firecraft:ember_furnace|furnace|slots:3|in:0|fuel:1|out:2|processes:1|fuel:minecraft:coal:200|redstone:ignored|comparator:true|persist:true|gui:firecraft:ember_furnace_gui'
];

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--machine-demo', '--project-dir', projectDir],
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
      console.error('machine export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 300 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage32-machine-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia machines:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia machines:') + 'Blockia machines:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const badMachineLog =
      (lower.includes('failed to parse') && (lower.includes('block_entity_type') || lower.includes('menu') || lower.includes('block state'))) ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:block_entity_type') ||
      lower.includes('errors in registry minecraft:menu') ||
      lower.includes('could not execute entrypoint');
    const cleanMachineLog = !badMachineLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modMachinesClass = jarFiles.has('com/blockia/firecraft/registry/ModMachines.class');
    const modMachineBlocksClass = jarFiles.has('com/blockia/firecraft/registry/ModMachineBlocks.class');
    const blockClass = jarFiles.has('com/blockia/firecraft/block/EmberFurnaceBlock.class');
    const beClass = jarFiles.has('com/blockia/firecraft/blockentity/EmberFurnaceBlockEntity.class');
    const menuClass = jarFiles.has('com/blockia/firecraft/menu/EmberFurnaceMenu.class');
    const screenClass = jarFiles.has('com/blockia/firecraft/client/EmberFurnaceScreen.class');
    const assetsInJar =
      jarFiles.has('assets/firecraft/textures/block/ember_furnace.png') &&
      jarFiles.has('assets/firecraft/blockstates/ember_furnace.json') &&
      jarFiles.has('assets/firecraft/models/block/ember_furnace.json') &&
      jarFiles.has('assets/firecraft/models/item/ember_furnace.json') &&
      jarFiles.has('assets/firecraft/textures/gui/ember_furnace_gui.png') &&
      jarFiles.has('data/firecraft/loot_table/blocks/ember_furnace.json');
    const unzipBuf = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'buffer' }).stdout;
    const unzipText = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'utf8' }).stdout || '';
    const bgPng = jarFiles.has('assets/firecraft/textures/gui/ember_furnace_gui.png')
      ? pngSize(unzipBuf('assets/firecraft/textures/gui/ember_furnace_gui.png'))
      : null;
    const blockPng = jarFiles.has('assets/firecraft/textures/block/ember_furnace.png')
      ? pngSize(unzipBuf('assets/firecraft/textures/block/ember_furnace.png'))
      : null;
    const fa = JSON.parse(unzipText('assets/firecraft/lang/fa_ir.json'));
    const en = JSON.parse(unzipText('assets/firecraft/lang/en_us.json'));
    const langOk =
      fa['block.firecraft.ember_furnace'] === 'کورهٔ اخگر' &&
      fa['container.firecraft.ember_furnace'] === 'کورهٔ اخگر' &&
      en['block.firecraft.ember_furnace'] === 'Ember Furnace' &&
      bgPng?.width === 176 &&
      bgPng?.height === 130 &&
      blockPng?.width === 16 &&
      blockPng?.height === 16;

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
      machinesOk: boot.machinesOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modMachinesClass,
      modMachineBlocksClass,
      blockClass,
      beClass,
      menuClass,
      screenClass,
      assetsInJar,
      langOk,
      entriesOk,
      cleanMachineLog,
      machineEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      machineLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage32-machine-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      boot.machinesOk === true &&
      boot.cleanShutdown &&
      modMachinesClass && modMachineBlocksClass && blockClass && beClass && menuClass && screenClass &&
      assetsInJar && langOk && entriesOk && cleanMachineLog;
    if (!ok) {
      console.error('machine boot log tail:');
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
