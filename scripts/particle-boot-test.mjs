#!/usr/bin/env node
// Stage 29 gate: export + Gradle build particle demo mod, client asset check
// (particle descriptions, every frame PNG present + 16x16, client provider
// classes/registration in source and jar), boot on fresh headless Fabric
// 26.4.1, verify logged particle entries and clean logs.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4425;
const exportDir = '/tmp/blockia-particle-boot-export';
const projectDir = '/tmp/blockia-particle-boot-project';
const EXPECTED = [
  'firecraft:ember_ash|spiral|color:#c9a38a|frames:3@5=15t|speed:0.04|emitter:item:firecraft:ember_shard',
  'firecraft:ember_sparkle|rise|color:#ff8a3c|frames:4@4=16t|speed:0.06|emitter:block:firecraft:ember_block'
];

function pngSize(buf) {
  if (buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--particle-demo', '--project-dir', projectDir],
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
    const snap = await fetch(`http://127.0.0.1:${port}/api/snapshot`).then((r) => r.json());
    const particles = Object.values(snap.project.nodes).filter((n) => n.kind === 'particle');
    const exportRes = await fetch(`http://127.0.0.1:${port}/api/export`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, build: true, confirmOverwrite: true })
    }).then((r) => r.json());
    if (!exportRes.ok) {
      console.error('particle export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }

    // Client asset check on the exported project before booting the server.
    const clientSource = existsSync(resolve(exportDir, 'src/client/java/com/blockia/firecraft/client/FirecraftClient.java'))
      ? readFileSync(resolve(exportDir, 'src/client/java/com/blockia/firecraft/client/FirecraftClient.java'), 'utf8')
      : '';
    const assetChecks = [];
    for (const p of particles) {
      const path = p.id.split(':')[1] ?? p.id;
      const descPath = resolve(exportDir, `src/main/resources/assets/firecraft/particles/${path}.json`);
      const desc = existsSync(descPath) ? JSON.parse(readFileSync(descPath, 'utf8')) : null;
      const textures = desc?.textures ?? [];
      const frameChecks = [];
      for (let i = 0; i < p.frameCount; i += 1) {
        const pngPath = resolve(exportDir, `src/main/resources/assets/firecraft/textures/particle/${path}_${i}.png`);
        const buf = existsSync(pngPath) ? readFileSync(pngPath) : Buffer.alloc(0);
        const sz = pngSize(buf);
        frameChecks.push({
          frame: i,
          sprite: textures[i] ?? null,
          present: buf.length > 0,
          size: sz,
          ok: !!sz && sz.width === 16 && sz.height === 16
        });
      }
      const pascal = path.split('_').map((s) => s.charAt(0).toUpperCase() + s.slice(1)).join('');
      const clientClass = `com/blockia/firecraft/client/${pascal}Particle.class`;
      const providerRegister = `Registry.register(BuiltInClientRegistries.PARTICLE_PROVIDER, ResourceKey.create(ClientRegistries.PARTICLE_PROVIDER, FirecraftMod.id("${path}")), ${path.toUpperCase()}Provider);`;
      assetChecks.push({
        id: p.id,
        frameCount: p.frameCount,
        frameTicks: p.frameTicks,
        totalTicks: p.frameCount * p.frameTicks,
        descriptionTextures: textures.length,
        descriptionOk: textures.length === p.frameCount && textures.every((t, i) => t === `firecraft:${path}_${i}`),
        frames: frameChecks,
        framesOk: frameChecks.every((f) => f.ok && f.sprite === `firecraft:${path}_${f.frame}`),
        clientSourceOk: clientSource.includes(providerRegister) && clientSource.includes(`${pascal}Particle`),
        clientClass
      });
    }
    const clientAssetSummary = {
      particles: assetChecks,
      ok: assetChecks.length === 2 && assetChecks.every((p) => p.descriptionOk && p.framesOk && p.clientSourceOk)
    };

    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 240 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage29-particle-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia particles:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia particles:') + 'Blockia particles:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const cleanLog = !(
      lower.includes('failed to parse') ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:particle_type') ||
      lower.includes('unknown particle') ||
      lower.includes('could not create particle')
    );
    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const clientClassesInJar = assetChecks.every((p) => jarFiles.has(p.clientClass));
    const modParticlesClass = jarFiles.has('com/blockia/firecraft/registry/ModParticles.class');
    const clientInitializerInJar = jarFiles.has('com/blockia/firecraft/client/FirecraftClient.class');
    const particleAssetsInJar =
      jarFiles.has('assets/firecraft/particles/ember_sparkle.json') &&
      jarFiles.has('assets/firecraft/particles/ember_ash.json') &&
      [0, 1, 2, 3].every((i) => jarFiles.has(`assets/firecraft/textures/particle/ember_sparkle_${i}.png`)) &&
      [0, 1, 2].every((i) => jarFiles.has(`assets/firecraft/textures/particle/ember_ash_${i}.png`));

    writeFileSync(
      resolve(root, 'boot-logs/stage29-particle-assets.json'),
      JSON.stringify({ ...clientAssetSummary, clientClassesInJar, modParticlesClass, clientInitializerInJar, particleAssetsInJar }, null, 2) + '\n'
    );

    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      mobsOk: boot.mobsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      clientAssetsOk: clientAssetSummary.ok,
      clientClassesInJar,
      modParticlesClass,
      clientInitializerInJar,
      particleAssetsInJar,
      entriesOk,
      cleanLog,
      particleEntries: entries,
      expectedEntries: EXPECTED,
      particleLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage29-particle-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      clientAssetSummary.ok &&
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      boot.cleanShutdown &&
      clientClassesInJar && modParticlesClass && clientInitializerInJar &&
      particleAssetsInJar && entriesOk && cleanLog;
    if (!ok) {
      console.error('particle boot log tail:');
      console.error((boot.logLines ?? []).slice(-50).join('\n'));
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
