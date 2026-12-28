#!/usr/bin/env node
// Stage 36 gate: export + Gradle build advancement demo mod, verify jar
// advancement JSON/lang/probe/summary class, boot fresh headless Fabric
// 26.4.1, assert FakePlayer triggers grant both advancements + recipe reward,
// logged entries and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4449;
const exportDir = '/tmp/blockia-advancement-boot-export';
const projectDir = '/tmp/blockia-advancement-boot-project';
const EXPECTED = [
  'firecraft:ember_crafter|parent:firecraft:ember_root|trigger:craft_recipe:firecraft:ember_block_from_shards|icon:firecraft:ember_block|frame:goal|xp:25|recipes:',
  'firecraft:ember_root|parent:none|trigger:obtain_item:firecraft:ember_shard|icon:firecraft:ember_shard|frame:task|xp:10|recipes:firecraft:ember_block_from_shards'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--advancement-demo', '--project-dir', projectDir],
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
      console.error('advancement export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const srcPath = (p) => resolve(exportDir, p);
    let sourceOk = false;
    try {
      const rootJson = JSON.parse(readFileSync(srcPath('src/main/resources/data/firecraft/advancement/ember_root.json'), 'utf8'));
      const childJson = JSON.parse(readFileSync(srcPath('src/main/resources/data/firecraft/advancement/ember_crafter.json'), 'utf8'));
      const modAdv = readFileSync(srcPath('src/main/java/com/blockia/firecraft/registry/ModAdvancements.java'), 'utf8');
      const mainSrc = readFileSync(srcPath('src/main/java/com/blockia/firecraft/FirecraftMod.java'), 'utf8');
      const fa = JSON.parse(readFileSync(srcPath('src/main/resources/assets/firecraft/lang/fa_ir.json'), 'utf8'));
      const en = JSON.parse(readFileSync(srcPath('src/main/resources/assets/firecraft/lang/en_us.json'), 'utf8'));
      sourceOk =
        rootJson.display?.icon?.id === 'firecraft:ember_shard' &&
        rootJson.criteria?.obtain_item?.trigger === 'minecraft:inventory_changed' &&
        rootJson.rewards?.experience === 10 &&
        rootJson.rewards?.recipes?.[0] === 'firecraft:ember_block_from_shards' &&
        childJson.parent === 'firecraft:ember_root' &&
        childJson.criteria?.craft_recipe?.trigger === 'minecraft:recipe_unlocked' &&
        childJson.display?.frame === 'goal' &&
        modAdv.includes('Blockia advancements:') &&
        mainSrc.includes('ModAdvancements.log();') &&
        fa['advancements.firecraft.ember_root.title'] === 'اولین اخگر' &&
        en['advancements.firecraft.ember_crafter.title'] === 'Ember Builder';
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
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage36-advancement-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia advancements:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia advancements:') + 'Blockia advancements:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const probeRoot = fullLog.includes('Blockia advancement firecraft:ember_root: done=true recipes=true');
    const probeChild = fullLog.includes('Blockia advancement firecraft:ember_crafter: done=true recipes=true');
    const lower = fullLog.toLowerCase();
    const badAdvancementLog =
      (lower.includes('failed to parse') && lower.includes('advancement')) ||
      lower.includes("couldn't parse") ||
      lower.includes('could not execute entrypoint') ||
      lower.includes('unknown advancement');
    const cleanAdvancementLog = !badAdvancementLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modAdvancementsClass = jarFiles.has('com/blockia/firecraft/registry/ModAdvancements.class');
    const bootProbeClass = jarFiles.has('com/blockia/firecraft/boot/BlockiaBootProbe.class');
    const modItemsClass = jarFiles.has('com/blockia/firecraft/registry/ModItems.class');
    const rootInJar = jarFiles.has('data/firecraft/advancement/ember_root.json');
    const childInJar = jarFiles.has('data/firecraft/advancement/ember_crafter.json');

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
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modAdvancementsClass,
      bootProbeClass,
      modItemsClass,
      rootInJar,
      childInJar,
      sourceOk,
      entriesOk,
      probeRoot,
      probeChild,
      cleanAdvancementLog,
      advancementEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      advancementLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage36-advancement-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      boot.cleanShutdown &&
      modAdvancementsClass && bootProbeClass && modItemsClass && rootInJar && childInJar &&
      sourceOk && entriesOk && probeRoot && probeChild && cleanAdvancementLog;
    if (!ok) {
      console.error('advancement boot log tail:');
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
