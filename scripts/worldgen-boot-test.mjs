#!/usr/bin/env node
// Stage 26 gate: export + Gradle build worldgen demo mod (ore/tree/flower
// features + ember_ruin jigsaw structure with chest loot), boot on a fresh
// headless Fabric 26.4.1 world (fixed seed) and assert: ore feature actually
// generates blocks in-world (BootView worldgenOk harness), structure JSON/NBT
// + ModWorldgen.class in jar, startup feature/structure entries, clean
// worldgen registry log, clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4417;
const exportDir = '/tmp/blockia-worldgen-boot-export';
const projectDir = '/tmp/blockia-worldgen-boot-project';
const EXPECTED_FEATURES = [
  'firecraft:ember_flower|flower|block:minecraft:poppy|count:6|biomes:#minecraft:is_overworld|overworld',
  'firecraft:ember_ore|ore|block:firecraft:ember_ore_block|replace:minecraft:stone|y:0..48|veins:4|size:5|discard:0.00|biomes:#minecraft:is_overworld|overworld',
  'firecraft:ember_tree|tree|block:minecraft:oak_log|leaves:minecraft:oak_leaves|height:4|count:1|biomes:#minecraft:is_overworld|overworld'
];
const EXPECTED_STRUCTURES = [
  'firecraft:ember_ruin|structure|spacing:32|separation:8|salt:1234567|size:1|template:2x2x2|blocks:4|loot:minecraft:chests/simple_dungeon|biomes:#minecraft:is_overworld|overworld'
];

function parseEntries(line, prefix) {
  if (!line) return [];
  return line
    .slice(line.indexOf(prefix) + prefix.length)
    .trim()
    .split(';')
    .map((s) => s.trim())
    .filter(Boolean);
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--worldgen-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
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
  if (!healthy) throw new Error('devserver did not start: ' + serverLog);

  try {
    const exportRes = await fetch(`http://127.0.0.1:${port}/api/export`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, build: true, confirmOverwrite: true })
    }).then((r) => r.json());
    if (!exportRes.ok) {
      console.error('worldgen export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 240 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage26-worldgen-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const featureLine = fullLog.split(/\r?\n/).find((line) => line.includes('Blockia features:'));
    const structureLine = fullLog.split(/\r?\n/).find((line) => line.includes('Blockia structures:'));
    const featureEntries = parseEntries(featureLine, 'Blockia features:');
    const structureEntries = parseEntries(structureLine, 'Blockia structures:');
    const featuresOk =
      featureEntries.length === EXPECTED_FEATURES.length &&
      [...featureEntries].sort().join('\n') === [...EXPECTED_FEATURES].sort().join('\n');
    const structuresOk =
      structureEntries.length === EXPECTED_STRUCTURES.length &&
      [...structureEntries].sort().join('\n') === [...EXPECTED_STRUCTURES].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const worldgenLogErrors =
      lower.includes('failed to parse') ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:worldgen') ||
      lower.includes('unable to load worldgen') ||
      lower.includes('couldn\'t load biome');
    const cleanWorldgenLog = !worldgenLogErrors;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const oreCfgInJar = jarFiles.has('data/firecraft/worldgen/feature/ember_ore.json');
    const orePlacedInJar = jarFiles.has('data/firecraft/worldgen/placed_feature/ember_ore.json');
    const treeInJar = jarFiles.has('data/firecraft/worldgen/feature/ember_tree.json');
    const flowerInJar = jarFiles.has('data/firecraft/worldgen/feature/ember_flower.json');
    const structureInJar = jarFiles.has('data/firecraft/worldgen/structure/ember_ruin.json');
    const structureSetInJar = jarFiles.has('data/firecraft/worldgen/structure_set/ember_ruin.json');
    const poolInJar = jarFiles.has('data/firecraft/worldgen/template_pool/ember_ruin/start.json');
    const tagInJar = jarFiles.has('data/firecraft/tags/worldgen/biome/has_structure/ember_ruin.json');
    const nbtInJar = jarFiles.has('data/firecraft/structure/ember_ruin.nbt');
    const worldgenClassInJar = jarFiles.has('com/blockia/firecraft/registry/ModWorldgen.class');
    const nbtOut = nbtInJar
      ? spawnSync('unzip', ['-p', jarPath, 'data/firecraft/structure/ember_ruin.nbt'], { encoding: 'buffer' })
      : { stdout: Buffer.alloc(0) };
    const nbtBytes = nbtOut.stdout || Buffer.alloc(0);
    const nbtOk =
      nbtBytes.length > 20 &&
      nbtBytes[0] === 0x1f &&
      nbtBytes[1] === 0x8b &&
      nbtBytes.toString('utf8').includes('minecraft:chests/simple_dungeon');
    const worldgenOk = boot.worldgenOk === true;

    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      mobsOk: boot.mobsOk,
      worldgenOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      seed: 'blockia',
      worldgenClassInJar,
      oreCfgInJar,
      orePlacedInJar,
      treeInJar,
      flowerInJar,
      structureInJar,
      structureSetInJar,
      poolInJar,
      tagInJar,
      nbtInJar,
      nbtOk,
      featuresOk,
      structuresOk,
      cleanWorldgenLog,
      featureEntries,
      structureEntries,
      featureLine: featureLine ?? null,
      structureLine: structureLine ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage26-worldgen-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      worldgenOk &&
      boot.cleanShutdown &&
      worldgenClassInJar && oreCfgInJar && orePlacedInJar && treeInJar && flowerInJar &&
      structureInJar && structureSetInJar && poolInJar && tagInJar && nbtInJar && nbtOk &&
      featuresOk && structuresOk && cleanWorldgenLog;
    if (!ok) {
      console.error('worldgen boot log tail:');
      console.error((boot.logLines ?? []).slice(-50).join('\n'));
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
