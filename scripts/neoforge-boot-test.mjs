#!/usr/bin/env node
// Stage 47 gate: export the same golden slice mod for NeoForge, build the real
// NeoForge jar, verify shared data/assets byte-identical to Fabric golden,
// install a real NeoForge 26.4.1.7-beta server in an isolated temp folder,
// boot the same golden mod, assert registry parity log + clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { request as httpRequest } from 'node:http';
import { join, relative, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4489;
const exportDir = '/tmp/blockia-neoforge-boot-export';
const projectDir = '/tmp/blockia-neoforge-boot-project';
const cacheBase = process.env.BLOCKIA_BOOT_CACHE || '/tmp/blockia-boot-cache';
const neoVersion = '26.4.1.7-beta';
const serverDir = resolve(cacheBase, `neoforge-${neoVersion}-server`);
const installerJar = resolve(cacheBase, `neoforge-${neoVersion}-installer.jar`);

function javaBin() {
  const home = process.env.JAVA_HOME;
  if (home && existsSync(join(home, 'bin', 'java'))) return join(home, 'bin', 'java');
  return 'java';
}

function postJson(path, payload, timeoutMs = 1200000) {
  return new Promise((resolvePromise, reject) => {
    const data = JSON.stringify(payload);
    const req = httpRequest(
      {
        host: '127.0.0.1',
        port,
        path,
        method: 'POST',
        headers: { 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(data) },
        timeout: timeoutMs
      },
      (res) => {
        const chunks = [];
        res.on('data', (c) => chunks.push(c));
        res.on('end', () => {
          try {
            resolvePromise(JSON.parse(Buffer.concat(chunks).toString('utf8')));
          } catch (e) {
            reject(new Error(`bad JSON response: ${e}`));
          }
        });
      }
    );
    req.on('timeout', () => req.destroy(new Error('request timeout')));
    req.on('error', reject);
    req.end(data);
  });
}

function walk(dir) {
  const out = [];
  for (const entry of readdirSync(dir)) {
    const p = join(dir, entry);
    if (statSync(p).isDirectory()) out.push(...walk(p));
    else out.push(p);
  }
  return out;
}

async function ensureInstaller() {
  mkdirSync(cacheBase, { recursive: true });
  if (existsSync(installerJar)) return;
  const url = `https://maven.neoforged.net/releases/net/neoforged/neoforge/${neoVersion}/neoforge-${neoVersion}-installer.jar`;
  const res = await fetch(url);
  if (!res.ok) throw new Error(`installer download failed: HTTP ${res.status}`);
  const buf = Buffer.from(await res.arrayBuffer());
  if (buf.length < 100000) throw new Error('installer download too small');
  writeFileSync(installerJar, buf);
}

async function ensureServer() {
  const argsTxt = join(serverDir, 'libraries/net/neoforged/neoforge', neoVersion, 'unix_args.txt');
  if (existsSync(argsTxt)) return argsTxt;
  await ensureInstaller();
  rmSync(serverDir, { recursive: true, force: true });
  mkdirSync(serverDir, { recursive: true });
  const java = javaBin();
  const run = spawnSync(java, ['-Xmx512m', '-jar', installerJar, '--installServer', serverDir], {
    cwd: serverDir,
    encoding: 'utf8',
    timeout: 600000
  });
  if (run.status !== 0 || !existsSync(argsTxt)) {
    throw new Error(`NeoForge server install failed (${run.status}): ${(run.stdout || '') + (run.stderr || '')}`.slice(-2000));
  }
  return argsTxt;
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--project-dir', projectDir],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let devLog = '';
  server.stderr.on('data', (d) => (devLog += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + devLog);
  let summary = { state: 'failed' };
  try {
    const exportRes = await postJson('/api/export', {
      dir: exportDir,
      build: true,
      confirmOverwrite: true,
      loader: 'neoforge'
    });
    if (!exportRes.ok) {
      console.error('neoforge export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify((exportRes.snapshot?.export?.logTail ?? []).slice(-40), null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const jarOk =
      jarFiles.has('com/blockia/firecraft/FirecraftMod.class') &&
      jarFiles.has('com/blockia/firecraft/registry/ModBlocks.class') &&
      jarFiles.has('com/blockia/firecraft/registry/ModItems.class') &&
      jarFiles.has('com/blockia/firecraft/block/EmberBlock.class') &&
      jarFiles.has('META-INF/neoforge.mods.toml') &&
      jarFiles.has('assets/firecraft/lang/fa_ir.json') &&
      jarFiles.has('assets/firecraft/textures/block/ember_crystal.png') &&
      jarFiles.has('data/firecraft/recipe/ember_block_from_shards.json') &&
      !jarFiles.has('fabric.mod.json');

    // Shared data/assets parity against committed Fabric golden mod.
    const goldenRes = resolve(root, 'golden/slice-mod/src/main/resources');
    const sharedFiles = walk(goldenRes)
      .map((p) => relative(goldenRes, p))
      .filter((rel) => rel !== 'fabric.mod.json');
    const diffs = [];
    for (const rel of sharedFiles) {
      const exported = resolve(exportDir, 'src/main/resources', rel);
      if (!existsSync(exported)) {
        diffs.push(`missing:${rel}`);
        continue;
      }
      if (!readFileSync(exported).equals(readFileSync(resolve(goldenRes, rel)))) diffs.push(`diff:${rel}`);
    }
    const sharedParityOk = sharedFiles.length >= 10 && diffs.length === 0 && !existsSync(resolve(exportDir, 'src/main/resources/fabric.mod.json'));

    // Fabric golden boot evidence from stage 09 in the same CI run (when present).
    const fabricBootPath = resolve(root, 'boot-logs/stage09-boot.json');
    let fabricBootOk = false;
    if (existsSync(fabricBootPath)) {
      try {
        const fb = JSON.parse(readFileSync(fabricBootPath, 'utf8'));
        fabricBootOk = fb.state === 'passed' && fb.modLoaded === true && fb.registriesOk === true && fb.recipeOk === true;
      } catch {}
    }

    const argsTxt = await ensureServer();
    rmSync(join(serverDir, 'world'), { recursive: true, force: true });
    rmSync(join(serverDir, 'mods'), { recursive: true, force: true });
    mkdirSync(join(serverDir, 'mods'), { recursive: true });
    writeFileSync(join(serverDir, 'mods', 'firecraft-1.0.0.jar'), readFileSync(jarPath));
    writeFileSync(join(serverDir, 'eula.txt'), 'eula=true\n');
    writeFileSync(
      join(serverDir, 'server.properties'),
      'online-mode=false\nlevel-name=world\nlevel-type=minecraft\\:flat\nspawn-protection=0\nmax-players=2\nview-distance=3\nsimulation-distance=3\nsync-chunk-writes=false\n'
    );
    const started = Date.now();
    const proc = spawn(
      javaBin(),
      ['-Xmx1400m', `@libraries/net/neoforged/neoforge/${neoVersion}/unix_args.txt`, 'nogui'],
      { cwd: serverDir, stdio: ['pipe', 'pipe', 'pipe'] }
    );
    let log = '';
    proc.stdout.on('data', (d) => (log += String(d)));
    proc.stderr.on('data', (d) => (log += String(d)));
    let stopped = false;
    let exited = false;
    proc.on('exit', () => (exited = true));
    const deadline = Date.now() + 180000;
    while (Date.now() < deadline) {
      if (log.includes('Done (') && log.includes('Blockia neoforge parity:') && !stopped) {
        stopped = true;
        await sleep(1200);
        proc.stdin.write('stop\n');
      }
      if (log.includes('Stopping server')) break;
      if (exited) break;
      await sleep(300);
    }
    if (!stopped) {
      proc.kill('SIGKILL');
      await sleep(500);
    }
    const exitDeadline = Date.now() + 30000;
    while (!exited && Date.now() < exitDeadline) await sleep(200);
    if (!exited) proc.kill('SIGKILL');
    const cleanShutdown = log.includes('Stopping server') && exited;
    const modLoaded = log.includes('Loaded firecraft 1.0.0') && !/NoClassDefFoundError:.*firecraft|ClassNotFoundException:.*firecraft|Failed to load mod.*firecraft/i.test(log);
    const doneSeen = log.includes('Done (');
    const parityMatch = log.match(/Blockia neoforge parity: ([^\r\n]+)/);
    const parityText = parityMatch ? parityMatch[1].trim() : '';
    const parityLine = parityMatch ? parityMatch[0].trim() : null;
    const expectedFacts = [
      'item:firecraft:ember_shard=true',
      'block:firecraft:ember_block=true',
      'item:firecraft:ember_block=true',
      'recipe:firecraft:ember_block_from_shards=true',
      'lang:firecraft:fa_ir=true',
      'lang:firecraft:en_us=true'
    ];
    const parityOk = expectedFacts.every((f) => parityText.includes(f)) && !parityText.includes('=false');
    const firecraftErrors = log
      .split(/\r?\n/)
      .filter((l) => /\[firecraft\/\]:.*(ERROR|Exception)|Failed to load mod.*firecraft|Crash report/i.test(l));
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    writeFileSync(resolve(root, 'boot-logs/stage47-neoforge-boot.log'), log);
    summary = {
      state: jarOk && sharedParityOk && fabricBootOk && modLoaded && doneSeen && parityOk && cleanShutdown && firecraftErrors.length === 0 ? 'passed' : 'failed',
      doneSeen,
      modLoaded,
      parityOk,
      parityLine,
      jarOk,
      sharedParityOk,
      sharedFileCount: sharedFiles.length,
      sharedDiffs: diffs,
      fabricGoldenBootOk: fabricBootOk,
      cleanShutdown,
      firecraftErrors,
      durationMs: Date.now() - started,
      loader: 'neoforge',
      neoforgeVersion: neoVersion,
      messageFa: 'مود طلایی همون پروژه روی سرور واقعی NeoForge بالا اومد، شناسه‌ها با Fabric یکی بودن و سرور تمیز خاموش شد.'
    };
    writeFileSync(resolve(root, 'boot-logs/stage47-neoforge-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    if (summary.state !== 'passed') {
      console.error('neoforge boot log tail:');
      console.error(log.split(/\r?\n/).slice(-80).join('\n'));
      process.exitCode = 1;
    }
  } finally {
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
