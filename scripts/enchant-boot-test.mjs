#!/usr/bin/env node
// Stage 27 gate: export + Gradle build enchantment demo mod (two data-driven
// 26.4.1 enchantments with exclusive tags), boot on fresh headless Fabric
// 26.4.1, apply each enchantment to an item on a summoned mob via /enchant and
// assert the item data contains the enchantment id (BootView.enchantmentsOk),
// plus jar JSON/tag/ModEnchantments.class checks and clean enchantment log.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4419;
const exportDir = '/tmp/blockia-enchant-boot-export';
const projectDir = '/tmp/blockia-enchant-boot-project';
const EXPECTED = [
  'firecraft:ember_frost|damage_protection|max:4|weight:4|anvil:1|min:1+1|max:30+8|cost:10+8|items:#minecraft:enchantable/armor|slots:armor|exclusive:firecraft:ember_touch',
  'firecraft:ember_touch|damage|max:3|weight:5|anvil:2|min:1+0.5|max:25+10|cost:5+10|items:#minecraft:enchantable/durability|slots:mainhand|exclusive:firecraft:ember_frost'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--enchant-demo', '--project-dir', projectDir],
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
      console.error('enchant export/build failed:', exportRes.messageFa);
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
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage27-enchant-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia enchantments:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia enchantments:') + 'Blockia enchantments:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const enchantLogErrors =
      lower.includes('failed to parse') ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:enchantment') ||
      lower.includes('unknown enchantment') ||
      lower.includes('couldn\'t load enchantment');
    const cleanEnchantLog = !enchantLogErrors;
    const enchantmentsOk = boot.enchantmentsOk === true;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const touchJsonInJar = jarFiles.has('data/firecraft/enchantment/ember_touch.json');
    const frostJsonInJar = jarFiles.has('data/firecraft/enchantment/ember_frost.json');
    const touchTagInJar = jarFiles.has('data/firecraft/tags/enchantment/exclusive_set/ember_touch.json');
    const frostTagInJar = jarFiles.has('data/firecraft/tags/enchantment/exclusive_set/ember_frost.json');
    const javaInJar = jarFiles.has('com/blockia/firecraft/registry/ModEnchantments.class');
    const outTouch = touchJsonInJar
      ? spawnSync('unzip', ['-p', jarPath, 'data/firecraft/enchantment/ember_touch.json'], { encoding: 'utf8' })
      : { stdout: '' };
    const jarJsonOk =
      (outTouch.stdout || '').includes('"minecraft:damage"') &&
      (outTouch.stdout || '').includes('"translate": "enchantment.firecraft.ember_touch"') &&
      (outTouch.stdout || '').includes('"exclusive_set": "#firecraft:exclusive_set/ember_touch"');

    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      mobsOk: boot.mobsOk,
      worldgenOk: boot.worldgenOk,
      enchantmentsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      javaInJar,
      touchJsonInJar,
      frostJsonInJar,
      touchTagInJar,
      frostTagInJar,
      jarJsonOk,
      entriesOk,
      cleanEnchantLog,
      enchantEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      enchantLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage27-enchant-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      enchantmentsOk &&
      boot.cleanShutdown &&
      javaInJar && touchJsonInJar && frostJsonInJar && touchTagInJar && frostTagInJar &&
      jarJsonOk && entriesOk && cleanEnchantLog;
    if (!ok) {
      console.error('enchant boot log tail:');
      console.error((boot.logLines ?? []).slice(-60).join('\n'));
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
