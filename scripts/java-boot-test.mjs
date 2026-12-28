#!/usr/bin/env node
// Stage 39 gate: export/build direct Java demo, assert custom/ file survives
// re-export untouched, compile in jar, boot fresh headless Fabric 26.4.1 clean.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4466;
const exportDir = '/tmp/blockia-java-boot-export';
const projectDir = '/tmp/blockia-java-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--java-demo', '--project-dir', projectDir],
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
      console.error('java export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const customPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/custom/EmberHelper.java');
    const sourceBefore = existsSync(customPath) ? readFileSync(customPath, 'utf8') : '';
    const sourceOk =
      sourceBefore.startsWith('// BLOCKIA-CUSTOM') &&
      sourceBefore.includes('package com.blockia.firecraft.custom;') &&
      sourceBefore.includes('public final class EmberHelper');
    // Plant a user-owned sibling file; re-export must preserve both custom files.
    const unownedPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/custom/UserOwn.java');
    writeFileSync(unownedPath, '// user-owned file that codegen never owns\n');
    const again = await fetch(`http://127.0.0.1:${port}/api/export`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, build: false, confirmOverwrite: true })
    }).then((r) => r.json());
    const sourceAfter = existsSync(customPath) ? readFileSync(customPath, 'utf8') : '';
    const reexportOk =
      again.ok === true && sourceAfter === sourceBefore && existsSync(unownedPath);
    rmSync(unownedPath, { force: true });

    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 300 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage39-java-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const lower = fullLog.toLowerCase();
    const cleanJavaLog = !(
      lower.includes('could not execute entrypoint') ||
      lower.includes('compile failed') ||
      lower.includes('java compiler error')
    );

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const customClassInJar = jarFiles.has('com/blockia/firecraft/custom/EmberHelper.class');
    const mainClassInJar = jarFiles.has('com/blockia/firecraft/FirecraftMod.class');
    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      customClassInJar,
      mainClassInJar,
      sourceOk,
      reexportOk,
      cleanJavaLog,
      messageFa: boot.messageFa ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage39-java-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok && boot.doneSeen && boot.modLoaded && boot.registriesOk && boot.recipeOk &&
      boot.componentsOk && boot.cleanShutdown && customClassInJar && mainClassInJar &&
      sourceOk && reexportOk && cleanJavaLog;
    if (!ok) {
      console.error('java boot log tail:');
      console.error((boot.logLines ?? []).slice(-80).join('\n'));
      process.exitCode = 1;
    }
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
