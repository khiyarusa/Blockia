#!/usr/bin/env node
// Stage 38 gate: export + Gradle build config demo mod, client check (compiled
// ConfigScreen/source registration), headless Fabric boot asserting defaults,
// clamp logging, generated config file and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4457;
const exportDir = '/tmp/blockia-config-boot-export';
const projectDir = '/tmp/blockia-config-boot-project';
const EXPECTED = [
  'ember_glow|type:float|default:0.5|range:0..1|side:common|restart:false;greeting|type:string|default:سلام از بلاکیا|range:any|side:client|restart:false;max_ember_blocks|type:int|default:8|range:1..64|side:common|restart:true;show_hints|type:bool|default:true|range:any|side:client|restart:false'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--config-demo', '--project-dir', projectDir],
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
      console.error('config export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const srcPath = (p) => resolve(exportDir, p);
    const readText = (p) => readFileSync(srcPath(p), 'utf8');
    let clientCheck = {
      configScreenSource: false,
      configScreenCompiled: false,
      clientRegistration: false,
      clientCompiled: false,
      defaultsMatchIr: false,
      probeSource: false
    };
    try {
      const screen = readText('src/client/java/com/blockia/firecraft/client/ConfigScreen.java');
      const client = readText('src/client/java/com/blockia/firecraft/client/FirecraftClient.java');
      const cfg = readText('src/main/java/com/blockia/firecraft/config/ModConfig.java');
      const probe = readText('src/main/java/com/blockia/firecraft/config/BlockiaConfigProbe.java');
      clientCheck = {
        ...clientCheck,
        configScreenSource: screen.includes('public class ConfigScreen extends Screen') && screen.includes('ModConfig.keys()') && screen.includes('extractRenderState'),
        clientRegistration: client.includes('ClientCommandRegistrationCallback.EVENT.register') && client.includes('blockia_config') && client.includes('new ConfigScreen()'),
        defaultsMatchIr: cfg.includes('DEFAULTS = { "0.5", "سلام از بلاکیا", "8", "true" }') && cfg.includes('MINS = { 0, 0, 1, 0 }') && cfg.includes('MAXS = { 1, 0, 64, 1 }'),
        probeSource: probe.includes('blockia_config_probe') && probe.includes('clamped values ')
      };
    } catch {}
    writeFileSync(
      resolve(root, 'boot-logs/stage38-config-client.json'),
      JSON.stringify({ clientCheck, ok: Object.values(clientCheck).every(Boolean) }, null, 2) + '\n'
    );

    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 300 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage38-config-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia config:'));
    const entriesText = line
      ? line.slice(line.indexOf('Blockia config:') + 'Blockia config:'.length).trim()
      : '';
    const entriesOk = entriesText === EXPECTED[0];
    const wroteDefaults = fullLog.includes('Blockia config wrote defaults: firecraft.json');
    const clampLogged = fullLog.includes('Blockia config clamped ember_glow');
    const defaultsProbe = fullLog.includes('Blockia config values ember_glow=0.5;greeting=سلام از بلاکیا;max_ember_blocks=8;show_hints=true');
    const clampProbe = fullLog.includes('Blockia config clamped values ember_glow=1;greeting=سلام از بلاکیا;max_ember_blocks=64;show_hints=true');
    const lower = fullLog.toLowerCase();
    const badConfigLog =
      lower.includes('blockia config load failed') ||
      lower.includes('blockia config save failed') ||
      lower.includes('could not execute entrypoint');
    const cleanConfigLog = !badConfigLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modConfigClass = jarFiles.has('com/blockia/firecraft/config/ModConfig.class');
    const probeClass = jarFiles.has('com/blockia/firecraft/config/BlockiaConfigProbe.class');
    const screenClass = jarFiles.has('com/blockia/firecraft/client/ConfigScreen.class');
    const clientClass = jarFiles.has('com/blockia/firecraft/client/FirecraftClient.class');
    clientCheck.configScreenCompiled = screenClass;
    clientCheck.clientCompiled = clientClass;
    const clientOk = Object.values(clientCheck).every(Boolean);
    writeFileSync(
      resolve(root, 'boot-logs/stage38-config-client.json'),
      JSON.stringify({ clientCheck, ok: clientOk }, null, 2) + '\n'
    );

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
      configOk: boot.configOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modConfigClass,
      probeClass,
      screenClass,
      clientClass,
      clientOk,
      clientCheck,
      entriesOk,
      wroteDefaults,
      clampLogged,
      defaultsProbe,
      clampProbe,
      cleanConfigLog,
      configEntries: entriesText ? entriesText.split(';') : [],
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      configLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage38-config-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      boot.configOk === true &&
      boot.cleanShutdown &&
      modConfigClass && probeClass && screenClass && clientClass && clientOk &&
      entriesOk && wroteDefaults && clampLogged && defaultsProbe && clampProbe && cleanConfigLog;
    if (!ok) {
      console.error('config boot log tail:');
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
