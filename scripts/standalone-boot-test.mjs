#!/usr/bin/env node
// Stage 43 gate: export standalone packs and boot the datapack zip on a real
// vanilla-profile 26.4.1 server (no mods): assert enabled, reload, loaded
// advancements, real enchant/feature/dimension commands, clean log + exit.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4483;
const exportDir = '/tmp/blockia-standalone-boot-export';
const projectDir = '/tmp/blockia-standalone-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--standalone-demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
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
    const exportRes = await fetch(`http://127.0.0.1:${port}/api/standalone/export`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, confirmOverwrite: true })
    }).then((r) => r.json());
    if (!exportRes.ok) {
      console.error('standalone export failed:', exportRes.messageFa);
      process.exitCode = 1;
      return;
    }
    const view = exportRes.snapshot.standalone;
    const dpZip = resolve(exportDir, view.datapackZipName);
    const rpZip = resolve(exportDir, view.resourcepackZipName);
    const list = spawnSync('unzip', ['-Z1', dpZip], { encoding: 'utf8' });
    const entries = new Set((list.stdout || '').split('\n').map((l) => l.trim()).filter(Boolean));
    const zipOk =
      entries.has('pack.mcmeta') &&
      entries.has('data/firecraft/tags/item/vanilla_fuels.json') &&
      entries.has('data/firecraft/enchantment/vanilla_touch.json') &&
      entries.has('data/firecraft/advancement/vanilla_root.json') &&
      entries.has('data/firecraft/dimension/vanilla_realm.json') &&
      entries.has('data/firecraft/dimension_type/vanilla_realm_type.json') &&
      entries.has('data/firecraft/worldgen/biome/vanilla_grove.json') &&
      entries.has('data/firecraft/worldgen/feature/vanilla_ore.json') &&
      entries.has('data/firecraft/worldgen/placed_feature/vanilla_ore.json') &&
      entries.has('data/firecraft/worldgen/structure/vanilla_ruin.json') &&
      entries.has('data/firecraft/structure/vanilla_ruin.nbt') &&
      !entries.has('data/firecraft/recipe/ember_block_from_shards.json') &&
      !entries.has('data/firecraft/dimension_portal/vanilla_realm.json');
    const rpList = spawnSync('unzip', ['-Z1', rpZip], { encoding: 'utf8' });
    const rpEntries = new Set((rpList.stdout || '').split('\n').map((l) => l.trim()).filter(Boolean));
    const rpZipOk =
      rpEntries.has('pack.mcmeta') &&
      rpEntries.has('provenance.json') &&
      rpEntries.has('assets/firecraft/lang/en_us.json') &&
      !rpEntries.has('assets/firecraft/textures/block/copied_vanilla.png');
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/standalone/boot`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ timeoutSecs: 300 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.standalone?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    if (boot.logPath && existsSync(boot.logPath)) {
      copyFileSync(boot.logPath, resolve(root, 'boot-logs/stage43-standalone-boot.log'));
    }
    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      datapackEnabled: boot.datapackEnabled,
      reloaded: boot.reloaded,
      advancementsLoaded: boot.advancementsLoaded,
      enchantmentsOk: boot.enchantmentsOk,
      featuresOk: boot.featuresOk,
      dimensionsOk: boot.dimensionsOk,
      cleanLog: boot.cleanLog,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      packZipName: boot.packZipName,
      datapackFormat: view.datapackFormat,
      resourcepackFormat: view.resourcepackFormat,
      zipOk,
      rpZipOk,
      included: {
        enchantments: view.warnings.filter((w) => w.code === 'standalone.lang_needs_resourcepack').length > 0
      },
      messageFa: boot.messageFa ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage43-standalone-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      zipOk && rpZipOk && bootRes.ok && boot.state === 'passed' &&
      boot.doneSeen && boot.datapackEnabled && boot.reloaded && boot.advancementsLoaded &&
      boot.enchantmentsOk && boot.featuresOk && boot.dimensionsOk && boot.cleanLog && boot.cleanShutdown;
    if (!ok) {
      console.error('standalone boot log tail:');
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
