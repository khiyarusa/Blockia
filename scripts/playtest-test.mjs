#!/usr/bin/env node
// Stage 56 gate: export + build golden slice jar, run client playtest preflight
// against the real jar, assert asset checks pass, missing models = failure,
// isolated test world outside user saves, and clean preflight shutdown.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4510;
const exportDir = '/tmp/blockia-playtest-export';
const projectDir = '/tmp/blockia-playtest-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + log);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  let metrics = { ok: false };
  try {
    const exp = await api('/export', { dir: exportDir, build: true, confirmOverwrite: true, loader: 'fabric' });
    const jarPath = exp.snapshot?.export?.jarPath ?? null;
    const missingJar = await api('/playtest/run', { dir: '/tmp/blockia-playtest-missing', jarPath: '/tmp/blockia-no-such.jar' });
    const missingJarOk = missingJar.ok === false && missingJar.messageFa.includes('jar') || missingJar.messageFa.includes('jar');
    const res = await api('/playtest/run', { dir: '/tmp/blockia-playtest-world', jarPath });
    const r = res.report;
    const checksOk = r.checks.every((c) => c.ok && c.labelFa.length > 3 && c.detailFa.length > 3);
    const isolatedOk = r.isolatedWorld && Boolean(r.isolatedWorldPath) && r.isolatedWorldPath.startsWith('/tmp/') &&
      existsSync(`${r.isolatedWorldPath}/.blockia-isolated-playtest`) &&
      existsSync(`${r.isolatedWorldPath}/../../options.txt`);
    const modelMissingFail = r.missingModels.length === 0 && r.missingTextures.length === 0 && r.missingModelLogErrors === 0;
    const reportOk = exp.ok === true && Boolean(jarPath) && existsSync(jarPath) &&
      res.ok === true && r.state === 'passed' && r.mode === 'dev-server-asset-preflight' &&
      r.clientAssetsOk && r.titleReady && r.cleanShutdown && r.jarPath === jarPath;
    metrics = { ok: false, exportOk: exp.ok === true, reportOk, checksOk, isolatedOk, modelMissingFail, missingJarOk, mode: r.mode, checkCount: r.checks.length, world: r.isolatedWorldPath };
    metrics.ok = Object.entries(metrics).filter(([k]) => !['ok', 'mode', 'checkCount', 'world'].includes(k)).every(([, v]) => v === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/playtest-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
