#!/usr/bin/env node
// Stage 45 gate: export + Gradle build profession demo, verify jar classes/data,
// boot real headless Fabric 26.4.1: custom profession + 9 trade/trade_set/POI
// registry keys load (professionsOk), summoned villager keeps custom profession,
// clean log and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4487;
const exportDir = '/tmp/blockia-profession-boot-export';
const projectDir = '/tmp/blockia-profession-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--profession-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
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
      console.error('profession export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const jarOk =
      jarFiles.has('com/blockia/firecraft/registry/ModProfessions.class') &&
      jarFiles.has('data/firecraft/villager_trade/ember_smith/1/shards_for_emerald.json') &&
      jarFiles.has('data/firecraft/trade_set/ember_smith/level_1.json') &&
      jarFiles.has('data/firecraft/tags/villager_trade/ember_smith/level_1.json') &&
      jarFiles.has('data/minecraft/tags/point_of_interest_type/acquirable_job_site.json') &&
      jarFiles.has('data/firecraft/villager_trade/wandering_trader/emerald_for_amber.json') &&
      jarFiles.has('assets/firecraft/lang/fa_ir.json');
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 300 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage45-profession-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const professionLine = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia professions:')) ?? null;
    const professionEntriesOk = Boolean(
      professionLine &&
      professionLine.includes('firecraft:ember_smith|villager|workstation:firecraft:ember_block|sound:minecraft:entity.villager.work_toolsmith|amount:2|trades:3|levels:1,2|wandering:0') &&
      professionLine.includes('firecraft:ember_wanderer|wandering_trader|workstation:none|sound:|amount:2|trades:2|levels:-|wandering:2')
    );
    const probeLine = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia professions probe:')) ?? null;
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
      redstonesOk: boot.redstonesOk,
      professionsOk: boot.professionsOk,
      cropsOk: boot.cropsOk,
      fluidsOk: boot.fluidsOk,
      commandsOk: boot.commandsOk,
      advancementsOk: boot.advancementsOk,
      dimensionsOk: boot.dimensionsOk,
      configOk: boot.configOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      jarOk,
      professionEntriesOk,
      professionLine,
      probeLine,
      messageFa: boot.messageFa ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage45-profession-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      jarOk && professionEntriesOk && bootRes.ok && boot.state === 'passed' &&
      boot.doneSeen && boot.modLoaded && boot.registriesOk && boot.recipeOk &&
      boot.machinesOk && boot.redstonesOk && boot.professionsOk && boot.cleanShutdown;
    if (!ok) {
      console.error('profession boot log tail:');
      console.error((boot.logLines ?? []).slice(-80).join('\n'));
      process.exitCode = 1;
    }
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
