#!/usr/bin/env node
// Stage 28 gate: export + Gradle build effect demo mod (two custom MobEffects
// with attribute modifiers, tick overrides, potions, brewing recipe, icon
// textures), boot on fresh headless Fabric 26.4.1, assert each effect applies
// and ticks in the harness, jar classes/assets/recipes and clean logs.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4423;
const exportDir = '/tmp/blockia-effect-boot-export';
const projectDir = '/tmp/blockia-effect-boot-project';
const EXPECTED = [
  'firecraft:ember_scorch|harmful|color:#c22a1a|attr:MovementSpeed|amount:-0.20|op:add_multiplied_base|tick:harm:2.00:20|duration:10|icon:generated|brew:none+none',
  'firecraft:ember_warmth|beneficial|color:#ff8a3c|attr:MaxHealth|amount:4.00|op:add_value|tick:heal:1.00:10|duration:30|icon:texture|brew:minecraft:awkward+firecraft:ember_shard'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--effect-demo', '--project-dir', projectDir],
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
      console.error('effect export/build failed:', exportRes.messageFa);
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
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage28-effect-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia effects:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia effects:') + 'Blockia effects:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const effectLogErrors =
      lower.includes('failed to parse') ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:mob_effect') ||
      lower.includes('errors in registry minecraft:potion') ||
      lower.includes('unknown effect') ||
      lower.includes('failed to load effect');
    const cleanEffectLog = !effectLogErrors;
    const effectsOk = boot.effectsOk === true;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modEffectsClass = jarFiles.has('com/blockia/firecraft/registry/ModEffects.class');
    const warmthClass = jarFiles.has('com/blockia/firecraft/effect/EmberWarmthEffect.class');
    const scorchClass = jarFiles.has('com/blockia/firecraft/effect/EmberScorchEffect.class');
    const warmPng = jarFiles.has('assets/firecraft/textures/mob_effect/ember_warmth.png');
    const scorchPng = jarFiles.has('assets/firecraft/textures/mob_effect/ember_scorch.png');
    const brewInJar = jarFiles.has('data/firecraft/recipe/brewing/potion_ember_warmth.json');
    const brewOut = brewInJar
      ? spawnSync('unzip', ['-p', jarPath, 'data/firecraft/recipe/brewing/potion_ember_warmth.json'], { encoding: 'utf8' })
      : { stdout: '' };
    const brewOk =
      (brewOut.stdout || '').includes('"type": "minecraft:brewing"') &&
      (brewOut.stdout || '').includes('"potion": "firecraft:ember_warmth"') &&
      (brewOut.stdout || '').includes('"item": "firecraft:ember_shard"');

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
      effectsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modEffectsClass,
      warmthClass,
      scorchClass,
      warmPng,
      scorchPng,
      brewInJar,
      brewOk,
      entriesOk,
      cleanEffectLog,
      effectEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      effectLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage28-effect-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      effectsOk &&
      boot.cleanShutdown &&
      modEffectsClass && warmthClass && scorchClass && warmPng && scorchPng &&
      brewInJar && brewOk && entriesOk && cleanEffectLog;
    if (!ok) {
      console.error('effect boot log tail:');
      console.error((boot.logLines ?? []).slice(-70).join('\n'));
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
