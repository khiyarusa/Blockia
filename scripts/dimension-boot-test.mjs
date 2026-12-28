#!/usr/bin/env node
// Stage 37 gate: export + Gradle build dimension demo mod, verify jar
// dimension/dimension_type JSON + summary class, boot fresh headless Fabric
// 26.4.1, assert real command inside custom dimension + log entries and clean exit.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4454;
const exportDir = '/tmp/blockia-dimension-boot-export';
const projectDir = '/tmp/blockia-dimension-boot-project';
const EXPECTED = [
  'firecraft:ember_realm|type:firecraft:ember_realm_type|skylight:true|ceiling:false|fixedtime:false|scale:1|minY:0|height:256|logical:256|sky:#6a8cff|fog:#b0c8ff|ambient:#101018|ambientLight:0.20|gen:flat|top:minecraft:grass_block|portal:firecraft:ember_block'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--dimension-demo', '--project-dir', projectDir],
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
      console.error('dimension export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const srcPath = (p) => resolve(exportDir, p);
    let sourceOk = false;
    try {
      const dimJson = JSON.parse(readFileSync(srcPath('src/main/resources/data/firecraft/dimension/ember_realm.json'), 'utf8'));
      const typeJson = JSON.parse(readFileSync(srcPath('src/main/resources/data/firecraft/dimension_type/ember_realm_type.json'), 'utf8'));
      const modDim = readFileSync(srcPath('src/main/java/com/blockia/firecraft/registry/ModDimensions.java'), 'utf8');
      const mainSrc = readFileSync(srcPath('src/main/java/com/blockia/firecraft/FirecraftMod.java'), 'utf8');
      sourceOk =
        dimJson.type === 'firecraft:ember_realm_type' &&
        dimJson.generator?.type === 'minecraft:flat' &&
        dimJson.generator?.settings?.layers?.some((l) => l.block === 'minecraft:grass_block') &&
        typeJson.has_skylight === true &&
        typeJson.has_ceiling === false &&
        typeJson.attributes?.['minecraft:visual/sky_color'] === '#6a8cff' &&
        typeJson.attributes?.['minecraft:visual/fog_color'] === '#b0c8ff' &&
        typeJson.attributes?.['minecraft:visual/ambient_light_color'] === '#101018' &&
        modDim.includes('Blockia dimensions:') &&
        modDim.includes('portal:firecraft:ember_block') &&
        mainSrc.includes('ModDimensions.log();');
    } catch {}

    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 300 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage37-dimension-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia dimensions:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia dimensions:') + 'Blockia dimensions:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const badDimensionLog =
      (lower.includes('failed to parse') && (lower.includes('dimension') || lower.includes('dimension_type'))) ||
      lower.includes("couldn't parse") ||
      lower.includes('unknown dimension') ||
      lower.includes('could not execute entrypoint');
    const cleanDimensionLog = !badDimensionLog;
    const dimensionCommandLog = fullLog.includes('Changed the block at 0, 128, 0');

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modDimensionsClass = jarFiles.has('com/blockia/firecraft/registry/ModDimensions.class');
    const modItemsClass = jarFiles.has('com/blockia/firecraft/registry/ModItems.class');
    const dimensionInJar = jarFiles.has('data/firecraft/dimension/ember_realm.json');
    const typeInJar = jarFiles.has('data/firecraft/dimension_type/ember_realm_type.json');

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
      fluidsOk: boot.fluidsOk,
      commandsOk: boot.commandsOk,
      advancementsOk: boot.advancementsOk,
      dimensionsOk: boot.dimensionsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modDimensionsClass,
      modItemsClass,
      dimensionInJar,
      typeInJar,
      sourceOk,
      entriesOk,
      cleanDimensionLog,
      dimensionCommandLog,
      dimensionEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      dimensionLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage37-dimension-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      boot.soundsOk &&
      boot.guisOk &&
      boot.machinesOk &&
      boot.cropsOk &&
      boot.fluidsOk &&
      boot.commandsOk === true &&
      boot.advancementsOk === true &&
      boot.dimensionsOk === true &&
      boot.cleanShutdown &&
      modDimensionsClass && modItemsClass && dimensionInJar && typeInJar &&
      sourceOk && entriesOk && cleanDimensionLog && dimensionCommandLog;
    if (!ok) {
      console.error('dimension boot log tail:');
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
