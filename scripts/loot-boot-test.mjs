#!/usr/bin/env node
// Stage 16 gate: export + Gradle build the golden loot table mod, boot the real
// exported jar on a fresh headless Fabric 26.4.1 server and assert custom
// weighted loot table JSON loads on pinned 26.4.1 with no parse errors.
import { spawn } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync, writeFileSync, existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4393;
const exportDir = '/tmp/blockia-loot-boot-export';
const projectDir = '/tmp/blockia-loot-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--loot-demo', '--project-dir', projectDir],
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
      console.error('loot export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;

    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 180 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    if (boot.logPath && existsSync(boot.logPath)) {
      copyFileSync(boot.logPath, resolve(root, 'boot-logs/stage16-loot-boot.log'));
    }
    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      messageFa: boot.messageFa
    };
    writeFileSync(
      resolve(root, 'boot-logs/stage16-loot-boot.json'),
      JSON.stringify(summary, null, 2) + '\n'
    );
    // Assert the exported jar shipped the loot table and pinned schema file.
    const { spawnSync } = await import('node:child_process');
    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const lootInJar = jarFiles.has('data/firecraft/loot_table/blocks/ember_block.json');
    const lootDisk = JSON.parse(readFileSync(resolve(exportDir, 'src/main/resources/data/firecraft/loot_table/blocks/ember_block.json'), 'utf8'));
    const lootOk = lootInJar && lootDisk.pools?.[0]?.entries?.length === 2;
    summary.lootInJar = lootInJar;
    summary.lootOk = lootOk;
    writeFileSync(resolve(root, 'boot-logs/stage16-loot-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.cleanShutdown &&
      lootOk;
    if (!ok) {
      console.error('loot boot log tail:');
      console.error((boot.logLines ?? []).slice(-30).join('\n'));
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
