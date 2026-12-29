#!/usr/bin/env node
// Stage 48 gate: migrate old-pin golden project with backup, export + Gradle
// build it, boot real headless Fabric 26.4.1 server, assert registries/recipe
// and clean shutdown so the migrated old-pin project really boots.
import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4494;
const exportDir = '/tmp/blockia-migration-boot-export';
const projectDir = '/tmp/blockia-migration-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--migration-demo', '--project-dir', projectDir],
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
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  try {
    const before = await api('/snapshot');
    const oldTarget = before.project.meta.target.minecraft;
    const migrated = await api('/migration/apply', { backup: true });
    if (!migrated.ok) {
      console.error('migration apply failed:', migrated.messageFa);
      process.exitCode = 1;
      return;
    }
    const backupFile = migrated.backupPath;
    const exportRes = await api('/export', { dir: exportDir, build: true, confirmOverwrite: true, loader: 'fabric' });
    let summary;
    if (!exportRes.ok) {
      summary = {
        state: 'failed',
        oldTarget,
        newTarget: migrated.snapshot.project.meta.target.minecraft,
        backupOk: Boolean(backupFile && existsSync(backupFile)),
        messageFa: exportRes.messageFa,
        exportLog: (exportRes.snapshot?.export?.logTail ?? []).slice(-40)
      };
      writeFileSync(resolve(root, 'boot-logs/stage48-migration-boot.json'), JSON.stringify(summary, null, 2) + '\n');
      console.log(JSON.stringify(summary, null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await api('/boot/run', { dir: exportDir, jar: jarPath, timeoutSecs: 300 });
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage48-migration-boot.log'));
    const backup = backupFile && existsSync(backupFile) ? JSON.parse(readFileSync(backupFile, 'utf8')) : null;
    const backupOk = Boolean(backup && backup.meta.target.minecraft === oldTarget);
    summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      oldTarget,
      newTarget: migrated.snapshot.project.meta.target.minecraft,
      backupOk,
      backupFile,
      jarPath,
      messageFa: boot.messageFa ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage48-migration-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok && boot.state === 'passed' && boot.doneSeen && boot.modLoaded &&
      boot.registriesOk && boot.recipeOk && boot.cleanShutdown &&
      oldTarget === '1.21.4' && summary.newTarget === '26.4.1' && backupOk;
    if (!ok) {
      console.error('migration boot log tail:');
      console.error((boot.logLines ?? []).slice(-60).join('\n'));
      process.exitCode = 1;
    }
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
