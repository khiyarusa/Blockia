#!/usr/bin/env node
// Stage 54 gate: kitchen-sink GameTest-style in-world assertions run in CI
// boot job on a real headless Fabric 26.4.1 server; harness excluded from jar.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4505;
const exportDir = '/tmp/blockia-gametest-boot-export';
const projectDir = '/tmp/blockia-gametest-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--gametest-demo', '--project-dir', projectDir],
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
    const exp = await api('/export', { dir: exportDir, build: true, confirmOverwrite: true, loader: 'fabric' });
    if (!exp.ok) {
      console.error('gametest export/build failed:', exp.messageFa);
      process.exitCode = 1;
      return;
    }
    const jarPath = exp.snapshot?.export?.jarPath ?? null;
    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = (list.stdout || '').split('\n').map((s) => s.trim());
    const jarNoHarness = !jarFiles.some((f) => /(^|\/)gametest\/|BlockiaGameTests/i.test(f));
    const bootRes = await api('/boot/run', { dir: exportDir, jar: jarPath, timeoutSecs: 300 });
    const boot = bootRes.snapshot?.boot ?? {};
    const reportRes = await api('/gametest/report');
    const report = reportRes.report;
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage54-gametest-boot.log'));
    const kinds = [...new Set((report.tests ?? []).map((t) => t.nodeKind))];
    const summary = {
      state: bootRes.ok && boot.state === 'passed' && report.allPassed && jarNoHarness ? 'passed' : 'failed',
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      mobsOk: boot.mobsOk,
      machinesOk: boot.machinesOk,
      componentsOk: boot.componentsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      gameTestsTotal: report.total,
      gameTestsPassed: report.passed,
      gameTestsFailed: report.failed,
      testKinds: kinds,
      harnessExcluded: report.harnessExcludedFromJar,
      jarNoHarness,
      jarPath,
      messageFa: boot.messageFa ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage54-gametest-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    if (summary.state !== 'passed') {
      console.error('gametest boot log tail:');
      console.error((boot.logLines ?? []).slice(-60).join('\n'));
      process.exitCode = 1;
    }
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
