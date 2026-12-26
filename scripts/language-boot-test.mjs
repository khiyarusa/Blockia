#!/usr/bin/env node
// Stage 18 gate: export + Gradle build the golden mod, boot it on a fresh
// headless Fabric 26.4.1 server and assert fa_ir + en_us lang files are
// complete in the jar with no missing translations.
import { spawn } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync, writeFileSync, existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4400;
const exportDir = '/tmp/blockia-language-boot-export';
const projectDir = '/tmp/blockia-language-boot-project';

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

  try {
    const exportRes = await fetch(`http://127.0.0.1:${port}/api/export`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, build: true, confirmOverwrite: true })
    }).then((r) => r.json());
    if (!exportRes.ok) {
      console.error('tags export/build failed:', exportRes.messageFa);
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
      copyFileSync(boot.logPath, resolve(root, 'boot-logs/stage18-language-boot.log'));
    }
    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      messageFa: boot.messageFa
    };
    writeFileSync(
      resolve(root, 'boot-logs/stage18-language-boot.json'),
      JSON.stringify(summary, null, 2) + '\n'
    );
    // Assert both language files shipped in jar and are complete.
    const { spawnSync } = await import('node:child_process');
    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const faInJar = jarFiles.has('assets/firecraft/lang/fa_ir.json');
    const enInJar = jarFiles.has('assets/firecraft/lang/en_us.json');
    const fa = JSON.parse(readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/lang/fa_ir.json'), 'utf8'));
    const en = JSON.parse(readFileSync(resolve(exportDir, 'src/main/resources/assets/firecraft/lang/en_us.json'), 'utf8'));
    const keys = ['item.firecraft.ember_shard', 'block.firecraft.ember_block', 'item.firecraft.ember_shard.tooltip'];
    const noEmpty = (obj) => Object.values(obj).every((v) => typeof v === 'string' && v.trim().length > 0);
    const sameKeys = keys.every((k) => typeof fa[k] === 'string' && typeof en[k] === 'string');
    const langOk =
      faInJar && enInJar && sameKeys && noEmpty(fa) && noEmpty(en) &&
      fa['item.firecraft.ember_shard'].includes('خرده') && en['block.firecraft.ember_block'].includes('Ember');
    summary.faInJar = faInJar;
    summary.enInJar = enInJar;
    summary.sameKeys = sameKeys;
    summary.langOk = langOk;
    writeFileSync(resolve(root, 'boot-logs/stage18-language-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.cleanShutdown &&
      langOk;
    if (!ok) {
      console.error('language boot log tail:');
      console.error((boot.logLines ?? []).slice(-30).join('\n'));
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
