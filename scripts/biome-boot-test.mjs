#!/usr/bin/env node
// Stage 25 gate: export + Gradle build the biome demo mod (End + Nether custom
// biomes with pinned 26.4.1 JSON), boot on a fresh headless Fabric 26.4.1
// server and assert biome JSON files + ModBiomes.class in the jar, startup log
// entries, and a clean registry load / shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4415;
const exportDir = '/tmp/blockia-biome-boot-export';
const projectDir = '/tmp/blockia-biome-boot-project';
const EXPECTED_ENTRIES = [
  'firecraft:ember_grove|end|end_highlands:4.00|spawns:1|features:1',
  'firecraft:ember_wastes|nether|nether_climate|spawns:1|features:1'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--biome-demo', '--project-dir', projectDir],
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
      console.error('biome export/build failed:', exportRes.messageFa);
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
    if (logFile) {
      copyFileSync(logFile, resolve(root, 'boot-logs/stage25-biome-boot.log'));
    }
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const biomeLine = fullLog
      .split(/\r?\n/)
      .find((line) => line.includes('Blockia biomes:'));
    const entries = biomeLine
      ? biomeLine
          .slice(biomeLine.indexOf('Blockia biomes:') + 'Blockia biomes:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED_ENTRIES.length &&
      [...entries].sort().join('\n') === [...EXPECTED_ENTRIES].sort().join('\n');
    const lowerLog = fullLog.toLowerCase();
    const biomeParseErrors =
      lowerLog.includes('failed to parse') ||
      lowerLog.includes("couldn't parse") ||
      lowerLog.includes('errors in registry minecraft:worldgen/biome') ||
      lowerLog.includes('couldn\'t load biome') ||
      lowerLog.includes('unable to load biome');
    const cleanBiomeLog = !biomeParseErrors;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const groveJarPath = 'data/firecraft/worldgen/biome/ember_grove.json';
    const wastesJarPath = 'data/firecraft/worldgen/biome/ember_wastes.json';
    const groveInJar = jarFiles.has(groveJarPath);
    const wastesInJar = jarFiles.has(wastesJarPath);
    const biomesClassInJar = jarFiles.has('com/blockia/firecraft/registry/ModBiomes.class');
    const groveOut = groveInJar
      ? spawnSync('unzip', ['-p', jarPath, groveJarPath], { encoding: 'utf8' })
      : { stdout: '' };
    const wastesOut = wastesInJar
      ? spawnSync('unzip', ['-p', jarPath, wastesJarPath], { encoding: 'utf8' })
      : { stdout: '' };
    const groveJarJsonOk =
      (groveOut.stdout || '').includes('"minecraft:visual/sky_color": "#ffb36b"') &&
      (groveOut.stdout || '').includes('"minecraft:enderman"');
    const wastesJarJsonOk =
      (wastesOut.stdout || '').includes('"minecraft:magma_cube"') &&
      (wastesOut.stdout || '').includes('"minecraft:spring_lava"');

    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      mobsOk: boot.mobsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      biomesClassInJar,
      groveInJar,
      wastesInJar,
      groveJarJsonOk,
      wastesJarJsonOk,
      entriesOk,
      cleanBiomeLog,
      biomeEntries: entries,
      expectedEntries: EXPECTED_ENTRIES,
      biomeLogLine: biomeLine ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage25-biome-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      boot.cleanShutdown &&
      biomesClassInJar &&
      groveInJar &&
      wastesInJar &&
      groveJarJsonOk &&
      wastesJarJsonOk &&
      entriesOk &&
      cleanBiomeLog;
    if (!ok) {
      console.error('biome boot log tail:');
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
