#!/usr/bin/env node
// Stage 33 gate: export + Gradle build crop demo mod, verify jar classes/stage
// assets/seed item/loot, boot on fresh headless Fabric 26.4.1, assert crop
// bonemeal/growth/per-stage drops in harness, logs and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4440;
const exportDir = '/tmp/blockia-crop-boot-export';
const projectDir = '/tmp/blockia-crop-boot-project';
const EXPECTED = [
  'firecraft:ember_crop|stages:4|growth:6|light:9|farmland:true:minecraft:farmland|bonemeal:true:2|seed:firecraft:ember_seeds|leaf:#4c9a53|fruit:#ff8a3c|drops:3'
];

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--crop-demo', '--project-dir', projectDir],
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
      console.error('crop export/build failed:', exportRes.messageFa);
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
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage33-crop-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia crops:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia crops:') + 'Blockia crops:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const badCropLog =
      (lower.includes('failed to parse') && (lower.includes('loot') || lower.includes('block state'))) ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:block') ||
      lower.includes('could not execute entrypoint');
    const cleanCropLog = !badCropLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modCropsClass = jarFiles.has('com/blockia/firecraft/registry/ModCrops.class');
    const cropClass = jarFiles.has('com/blockia/firecraft/block/EmberCropBlock.class');
    const modItemsClass = jarFiles.has('com/blockia/firecraft/registry/ModItems.class');
    const blockstate = jarFiles.has('assets/firecraft/blockstates/ember_crop.json');
    const stageModels = [0, 1, 2, 3].every((i) => jarFiles.has(`assets/firecraft/models/block/ember_crop_stage${i}.json`));
    const stageTextures = [0, 1, 2, 3].every((i) => jarFiles.has(`assets/firecraft/textures/block/ember_crop_stage${i}.png`));
    const seedModel = jarFiles.has('assets/firecraft/models/item/ember_seeds.json');
    const seedTexture = jarFiles.has('assets/firecraft/textures/item/ember_seeds.png');
    const lootInJar = jarFiles.has('data/firecraft/loot_table/blocks/ember_crop.json');
    const unzipBuf = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'buffer' }).stdout;
    const unzipText = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'utf8' }).stdout || '';
    let assetsOk = false;
    let langOk = false;
    if (blockstate && stageTextures && seedTexture && lootInJar) {
      const bs = JSON.parse(unzipText('assets/firecraft/blockstates/ember_crop.json'));
      const loot = JSON.parse(unzipText('data/firecraft/loot_table/blocks/ember_crop.json'));
      const fa = JSON.parse(unzipText('assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(unzipText('assets/firecraft/lang/en_us.json'));
      const stagePngsOk = [0, 1, 2, 3].every((i) => {
        const sz = pngSize(unzipBuf(`assets/firecraft/textures/block/ember_crop_stage${i}.png`));
        return sz?.width === 16 && sz?.height === 16;
      });
      const seedPngOk = pngSize(unzipBuf('assets/firecraft/textures/item/ember_seeds.png'))?.width === 16;
      const bsOk = Object.keys(bs.variants).length === 4 && bs.variants['age=3'].model === 'firecraft:block/ember_crop_stage3';
      const lootOk =
        loot.pools.length === 3 &&
        loot.pools[1].condition.type === 'minecraft:match_block' &&
        loot.pools[1].condition.state.age === '3' &&
        loot.pools[1].entries[0].name === 'firecraft:ember_shard';
      assetsOk = stagePngsOk && seedPngOk && bsOk && lootOk;
      langOk =
        fa['block.firecraft.ember_crop'] === 'گیاه اخگر' &&
        fa['item.firecraft.ember_seeds'] === 'دانهٔ گیاه اخگر' &&
        en['item.firecraft.ember_seeds'] === 'Ember Crop Seeds';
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
      machinesOk: boot.machinesOk,
      cropsOk: boot.cropsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modCropsClass,
      cropClass,
      modItemsClass,
      blockstate,
      stageModels,
      stageTextures,
      seedModel,
      seedTexture,
      lootInJar,
      assetsOk,
      langOk,
      entriesOk,
      cleanCropLog,
      cropEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      cropLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage33-crop-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      boot.cropsOk === true &&
      boot.cleanShutdown &&
      modCropsClass && cropClass && modItemsClass && blockstate && stageModels && stageTextures &&
      seedModel && seedTexture && lootInJar && assetsOk && langOk && entriesOk && cleanCropLog;
    if (!ok) {
      console.error('crop boot log tail:');
      console.error((boot.logLines ?? []).slice(-80).join('\n'));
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
