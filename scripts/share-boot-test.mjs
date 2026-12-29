#!/usr/bin/env node
// Stage 50 gate: every original Blockia starter template applies cleanly in
// one transaction, exports/builds and boots a real headless Fabric 26.4.1
// server with registries/recipe checks and clean shutdown.
import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4498;
const projectDir = '/tmp/blockia-share-boot-project';
const TEMPLATES = ['ember_lantern_tpl', 'camp_bite_tpl', 'ember_tiles_tpl'];

async function main() {
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--project-dir', projectDir],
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
  const results = [];
  try {
    for (const templateId of TEMPLATES) {
      const exportDir = `/tmp/blockia-share-boot-export-${templateId}`;
      rmSync(exportDir, { recursive: true, force: true });
      const applied = await api('/templates/apply', { templateId });
      let entry = { templateId, state: 'failed', applied: applied.ok };
      if (!applied.ok) {
        entry.messageFa = applied.messageFa;
        results.push(entry);
        continue;
      }
      const exp = await api('/export', { dir: exportDir, build: true, confirmOverwrite: true, loader: 'fabric' });
      if (!exp.ok) {
        entry.messageFa = exp.messageFa;
        entry.exportLog = (exp.snapshot?.export?.logTail ?? []).slice(-30);
        results.push(entry);
        await api('/undo', {});
        continue;
      }
      const jarPath = exp.snapshot?.export?.jarPath ?? null;
      const bootRes = await api('/boot/run', { dir: exportDir, jar: jarPath, timeoutSecs: 300 });
      const boot = bootRes.snapshot?.boot ?? {};
      mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
      const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
      if (logFile) copyFileSync(logFile, resolve(root, `boot-logs/stage50-share-boot-${templateId}.log`));
      entry = {
        templateId,
        state: boot.state,
        doneSeen: boot.doneSeen,
        modLoaded: boot.modLoaded,
        registriesOk: boot.registriesOk,
        recipeOk: boot.recipeOk,
        cleanShutdown: boot.cleanShutdown,
        durationMs: boot.durationMs,
        applied: true,
        createdIds: applied.createdIds,
        jarPath,
        messageFa: boot.messageFa ?? null
      };
      results.push(entry);
      await api('/undo', {});
    }
    const ok = results.every((r) =>
      r.state === 'passed' && r.applied === true && r.doneSeen && r.modLoaded &&
      r.registriesOk && r.recipeOk && r.cleanShutdown
    );
    const summary = {
      state: ok ? 'passed' : 'failed',
      templateCount: results.length,
      templates: results
    };
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    writeFileSync(resolve(root, 'boot-logs/stage50-share-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    if (!ok) process.exitCode = 1;
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
