#!/usr/bin/env node
// Stage 20 gate: export + Gradle build the mob fixture, boot it on a fresh
// headless Fabric 26.4.1 server, assert entity registration + attributes +
// spawn egg item + renderer class and loot table shipped.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync, writeFileSync, existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4404;
const exportDir = '/tmp/blockia-mob-boot-export';
const projectDir = '/tmp/blockia-mob-boot-project';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--mob-demo', '--project-dir', projectDir],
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
      console.error('mob export/build failed:', exportRes.messageFa);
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
      copyFileSync(boot.logPath, resolve(root, 'boot-logs/stage20-mob-boot.log'));
    }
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
      messageFa: boot.messageFa
    };
    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const entityClassInJar = jarFiles.has('com/blockia/firecraft/entity/EmberGolem.class');
    const entitiesClassInJar = jarFiles.has('com/blockia/firecraft/registry/ModEntities.class');
    const rendererClassInJar = jarFiles.has('com/blockia/firecraft/client/EmberGolemRenderer.class');
    const eggTextureInJar = jarFiles.has('assets/firecraft/textures/item/ember_golem_spawn_egg.png');
    const entityTextureInJar = jarFiles.has('assets/firecraft/textures/entity/ember_golem.png');
    const lootInJar = jarFiles.has('data/firecraft/loot_table/entities/ember_golem.json');
    const fa = JSON.parse(readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/lang/fa_ir.json'), 'utf8'));
    const en = JSON.parse(readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/lang/en_us.json'), 'utf8'));
    const langOk =
      fa['entity.firecraft.ember_golem'] === 'گولم اخگر' &&
      en['entity.firecraft.ember_golem'] === 'Ember Golem' &&
      fa['item.firecraft.ember_golem_spawn_egg'] === 'تخم اسپاون گولم اخگر' &&
      en['item.firecraft.ember_golem_spawn_egg'] === 'Ember Golem Spawn Egg';
    const rendererJava = readFileSync(
      resolve(exportDir, 'src/client/java/com/blockia/firecraft/client/EmberGolemRenderer.java'),
      'utf8'
    );
    const rendererOk =
      rendererJava.includes('EntityRenderState') &&
      rendererJava.includes('textures/entity/ember_golem.png');
    summary.entityClassInJar = entityClassInJar;
    summary.entitiesClassInJar = entitiesClassInJar;
    summary.rendererClassInJar = rendererClassInJar;
    summary.eggTextureInJar = eggTextureInJar;
    summary.entityTextureInJar = entityTextureInJar;
    summary.lootInJar = lootInJar;
    summary.langOk = langOk;
    summary.rendererOk = rendererOk;
    writeFileSync(resolve(root, 'boot-logs/stage20-mob-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      boot.cleanShutdown &&
      entityClassInJar && entitiesClassInJar && rendererClassInJar &&
      eggTextureInJar && entityTextureInJar && lootInJar && langOk && rendererOk;
    if (!ok) {
      console.error('mob boot log tail:');
      console.error((boot.logLines ?? []).slice(-40).join('\n'));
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
