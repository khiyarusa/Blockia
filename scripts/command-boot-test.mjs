#!/usr/bin/env node
// Stage 35 gate: export + Gradle build command demo mod, verify Brigadier
// tree/registration/Persian support, boot fresh headless Fabric 26.4.1, assert
// commands execute, bad integer gets a Persian error, logged entry & clean exit.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4447;
const exportDir = '/tmp/blockia-command-boot-export';
const projectDir = '/tmp/blockia-command-boot-project';
const EXPECTED = [
  'firecraft:ember_cmd|literal:ember_cmd|perm:gamemasters|branches:5|args:8|actions:message,sum,heal_player,give_item,message'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--command-demo', '--project-dir', projectDir],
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
      console.error('command export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const srcPath = (p) => resolve(exportDir, p);
    let sourceOk = false;
    try {
      const modCommands = readFileSync(srcPath('src/main/java/com/blockia/firecraft/registry/ModCommands.java'), 'utf8');
      const support = readFileSync(srcPath('src/main/java/com/blockia/firecraft/command/BlockiaCommandSupport.java'), 'utf8');
      const mainSrc = readFileSync(srcPath('src/main/java/com/blockia/firecraft/FirecraftMod.java'), 'utf8');
      sourceOk =
        modCommands.includes('Commands.literal("ember_cmd")') &&
        modCommands.includes('.requires(Commands.hasPermission(CommandPermissionLevels.LEVEL_GAMEMASTERS))') &&
        modCommands.includes('Commands.literal("greet")') &&
        modCommands.includes('.suggests(SuggestLiteralString.suggestLiteral("ember", "spark"))') &&
        modCommands.includes('BlockiaCommandSupport.integer(ctx, "count", 1, 9)') &&
        modCommands.includes('BlockiaCommandSupport.choice(ctx, "word", new String[]{"ember", "spark"})') &&
        modCommands.includes('final int result = arg_a + arg_b;') &&
        modCommands.includes('arg_target.setHealth(arg_target.getMaxHealth());') &&
        modCommands.includes('BuiltInRegistries.ITEM.getValue(Identifier.fromNamespaceAndPath("firecraft", "ember_shard"))') &&
        modCommands.includes('Blockia commands:') &&
        support.includes('عدد «') &&
        support.includes('بازیکن «') &&
        mainSrc.includes('CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) -> ModCommands.register(dispatcher));');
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
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage35-command-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia commands:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia commands:') + 'Blockia commands:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const badCommandLog =
      lower.includes('unknown or incomplete command') ||
      lower.includes('could not execute entrypoint') ||
      lower.includes('failed to parse command') ||
      lower.includes('error executing command');
    const cleanCommandLog = !badCommandLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modCommandsClass = jarFiles.has('com/blockia/firecraft/registry/ModCommands.class');
    const supportClass = jarFiles.has('com/blockia/firecraft/command/BlockiaCommandSupport.class');
    const mainClass = jarFiles.has('com/blockia/firecraft/FirecraftMod.class');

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
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modCommandsClass,
      supportClass,
      mainClass,
      sourceOk,
      entriesOk,
      cleanCommandLog,
      commandEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      commandLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage35-command-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      boot.fluidsOk === true &&
      boot.commandsOk === true &&
      boot.cleanShutdown &&
      modCommandsClass && supportClass && mainClass && sourceOk && entriesOk && cleanCommandLog;
    if (!ok) {
      console.error('command boot log tail:');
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
