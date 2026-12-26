#!/usr/bin/env node
// Stage 09 gate: export + Gradle build the slice mod, then boot the real
// exported jar on a fresh headless Fabric 26.4.1 server and assert:
// server Done, mod loaded, registered ids resolve, recipe loads, clean stop.
import { spawn } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4381;
const exportDir = '/tmp/blockia-boot-export';
const projectDir = '/tmp/blockia-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--project-dir', projectDir],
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

  const exportRes = await fetch(`http://127.0.0.1:${port}/api/export`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ dir: exportDir, build: true, confirmOverwrite: true })
  }).then((r) => r.json());
  if (!exportRes.ok) {
    console.error('export/build failed:', exportRes.messageFa);
    console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
    server.kill();
    process.exit(1);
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
    copyFileSync(boot.logPath, resolve(root, 'boot-logs/stage09-boot.log'));
  }
  const summary = {
    state: boot.state,
    doneSeen: boot.doneSeen,
    modLoaded: boot.modLoaded,
    registriesOk: boot.registriesOk,
    recipeOk: boot.recipeOk,
    cleanShutdown: boot.cleanShutdown,
    durationMs: boot.durationMs,
    messageFa: boot.messageFa
  };
  writeFileSync(resolve(root, 'boot-logs/stage09-boot.json'), JSON.stringify(summary, null, 2) + '\n');
  console.log(JSON.stringify(summary, null, 2));
  server.kill();
  const ok =
    bootRes.ok &&
    boot.doneSeen &&
    boot.modLoaded &&
    boot.registriesOk &&
    boot.recipeOk &&
    boot.cleanShutdown;
  if (!ok) {
    console.error('boot log tail:');
    console.error((boot.logLines ?? []).slice(-25).join('\n'));
    process.exit(1);
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
