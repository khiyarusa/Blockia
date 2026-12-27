#!/usr/bin/env node
// Stage 24 gate: export + Gradle build the spawn demo mod (overworld/nether,
// time/light rules, biome ids/tags), boot it on a fresh headless Fabric 26.4.1
// server, and assert the spawn entries printed by the generated mod initializer
// plus ModSpawns.class in the jar and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4413;
const exportDir = '/tmp/blockia-spawn-boot-export';
const projectDir = '/tmp/blockia-spawn-boot-project';
const EXPECTED_ENTRIES = [
  'firecraft:ember_golem|overworld|monster|minecraft:plains+#minecraft:is_forest|8|1-2|night|dark',
  'firecraft:ember_hound|overworld|creature|minecraft:forest|4|1-2|day|bright',
  'firecraft:ember_sheep|overworld|creature|minecraft:plains+minecraft:meadow|6|1-3|day|bright',
  'firecraft:ember_wraith|nether|monster|#minecraft:is_nether|10|1-2|any|dark'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--spawn-demo', '--project-dir', projectDir],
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
      console.error('spawn export/build failed:', exportRes.messageFa);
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
      copyFileSync(logFile, resolve(root, 'boot-logs/stage24-spawn-boot.log'));
    }
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const spawnLine = fullLog
      .split(/\r?\n/)
      .find((line) => line.includes('Blockia spawns:'));
    const entries = spawnLine
      ? spawnLine
          .slice(spawnLine.indexOf('Blockia spawns:') + 'Blockia spawns:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED_ENTRIES.length &&
      [...entries].sort().join('\n') === [...EXPECTED_ENTRIES].sort().join('\n');
    const noWrongDimensionDefault =
      entries.some((e) => e.startsWith('firecraft:ember_golem|overworld|monster|minecraft:plains+#minecraft:is_forest|')) &&
      entries.some((e) => e.startsWith('firecraft:ember_wraith|nether|monster|#minecraft:is_nether|')) &&
      !entries.some((e) => e.includes('|overworld|') && e.includes('#minecraft:is_nether')) &&
      !entries.some((e) => e.includes('|nether|') && e.includes('minecraft:plains'));

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const spawnsClassInJar = jarFiles.has('com/blockia/firecraft/registry/ModSpawns.class');
    const entitiesClassInJar = jarFiles.has('com/blockia/firecraft/registry/ModEntities.class') &&
      jarFiles.has('com/blockia/firecraft/entity/EmberWraith.class') &&
      jarFiles.has('com/blockia/firecraft/entity/EmberGolem.class');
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
      spawnsClassInJar,
      entitiesClassInJar,
      entriesOk,
      noWrongDimensionDefault,
      spawnEntries: entries,
      expectedEntries: EXPECTED_ENTRIES,
      spawnLogLine: spawnLine ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage24-spawn-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      spawnsClassInJar &&
      entitiesClassInJar &&
      entriesOk &&
      noWrongDimensionDefault;
    if (!ok) {
      console.error('spawn boot log tail:');
      console.error((boot.logLines ?? []).slice(-40).join('\n'));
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
