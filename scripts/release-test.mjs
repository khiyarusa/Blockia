#!/usr/bin/env node
// Stage 57 gate: verify release package checksums/manifest signed:false,
// extract to a fresh directory, start the packaged binary with a fresh empty
// workspace, and assert first-run UI/API health without touching user data.
import { createHash } from 'node:crypto';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const releaseDir = resolve(root, 'release');
function sha256(file) { return createHash('sha256').update(readFileSync(file)).digest('hex'); }

async function main() {
  const manifestPath = resolve(releaseDir, 'release-manifest.json');
  if (!existsSync(manifestPath)) throw new Error('run scripts/release-package.mjs first');
  const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
  const tarball = resolve(releaseDir, manifest.artifact);
  const shaOk = existsSync(tarball) && sha256(tarball) === manifest.artifactSha256 &&
    readFileSync(resolve(releaseDir, 'SHA256SUMS'), 'utf8').includes(manifest.artifactSha256) &&
    manifest.signed === false && Array.isArray(manifest.files) && manifest.files.length >= 5 &&
    !JSON.stringify(manifest).match(/api[_-]?key|secret|password/i);
  const extractDir = '/tmp/blockia-release-test-install';
  const workspace = '/tmp/blockia-release-test-fresh-workspace';
  rmSync(extractDir, { recursive: true, force: true });
  rmSync(workspace, { recursive: true, force: true });
  mkdirSync(extractDir, { recursive: true });
  execFileSync('tar', ['-xzf', tarball, '-C', extractDir]);
  const port = 4588;
  const server = spawn(resolve(extractDir, 'blockia'), ['--port', String(port), '--dist', resolve(extractDir, 'dist'), '--project-dir', workspace], { cwd: extractDir, stdio: ['ignore', 'pipe', 'pipe'] });
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  server.stdout.on('data', (d) => (log += String(d)));
  try {
    let healthy = false;
    for (let i = 0; i < 100; i += 1) {
      try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
      await sleep(100);
    }
    const html = healthy ? await fetch(`http://127.0.0.1:${port}/`).then((r) => r.text()) : '';
    const snap = healthy ? await fetch(`http://127.0.0.1:${port}/api/snapshot`).then((r) => r.json()) : {};
    const healthOk = healthy && html.includes('<div id="app">') && html.includes('assets/');
    const firstRunOk = healthy && snap.appName === 'Blockia' && snap.target.includes('26.4.1') &&
      snap.validation && Array.isArray(snap.validation.errors) && snap.publish && Boolean(snap.project) &&
      existsSync(resolve(extractDir, 'launch.sh')) && existsSync(resolve(extractDir, 'INSTALL.txt'));
    const launchText = readFileSync(resolve(extractDir, 'INSTALL.txt'), 'utf8');
    const signingHonest = manifest.signed === false && launchText.includes('NOT code-signed') && launchText.includes('SHA-256');
    const metrics = { ok: false, version: manifest.version, target: manifest.target, artifactBytes: manifest.artifactBytes, signed: manifest.signed, shaOk, healthOk, firstRunOk, signingHonest, launchSh: existsSync(resolve(extractDir, 'launch.sh')), files: manifest.files.length };
    metrics.ok = shaOk && healthOk && firstRunOk && signingHonest;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/release-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
