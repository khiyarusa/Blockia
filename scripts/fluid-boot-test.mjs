#!/usr/bin/env node
// Stage 34 gate: export + Gradle build fluid demo mod, verify jar classes,
// animated still/flow textures + mcmeta, bucket item, blockstate/model/lang and
// client fluid renderer wiring, boot on fresh headless Fabric 26.4.1, assert
// source/flow/bucket placement in harness, logs and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4443;
const exportDir = '/tmp/blockia-fluid-boot-export';
const projectDir = '/tmp/blockia-fluid-boot-project';
const EXPECTED = [
  'firecraft:ember_fluid|color:#3aa6e0|viscosity:4|frames:8|ticks:2|bucket:firecraft:ember_bucket|block:true|delay:8|dropoff:1|slope:3'
];

function pngSize(buf) {
  if (!buf || buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--fluid-demo', '--project-dir', projectDir],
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
      console.error('fluid export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const srcPath = (p) => resolve(exportDir, p);
    let clientSourceOk = false;
    let serverSourceOk = false;
    try {
      const clientSrc = readFileSync(srcPath('src/client/java/com/blockia/firecraft/client/FirecraftClient.java'), 'utf8');
      const fluidSrc = readFileSync(srcPath('src/main/java/com/blockia/firecraft/block/EmberFluid.java'), 'utf8');
      const blockSrc = readFileSync(srcPath('src/main/java/com/blockia/firecraft/block/EmberFluidBlock.java'), 'utf8');
      clientSourceOk =
        clientSrc.includes('FluidRenderingRegistry.register(ModFluids.EMBER_FLUID, new FluidModel.Unbaked(') &&
        clientSrc.includes('withForceTranslucent(true)') &&
        clientSrc.includes('block/ember_fluid_still') &&
        clientSrc.includes('block/ember_fluid_flow');
      serverSourceOk =
        fluidSrc.includes('public class EmberFluid extends FlowingFluid') &&
        fluidSrc.includes('FLOW_DELAY = 8;') &&
        fluidSrc.includes('DROP_OFF = 1;') &&
        fluidSrc.includes('SLOPE_FIND_DISTANCE = 3;') &&
        blockSrc.includes('public class EmberFluidBlock extends LiquidBlock');
    } catch {}
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 300 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage34-fluid-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia fluids:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia fluids:') + 'Blockia fluids:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const badFluidLog =
      (lower.includes('failed to parse') && (lower.includes('fluid') || lower.includes('block state'))) ||
      lower.includes("couldn't parse") ||
      lower.includes('unable to load blockstate') ||
      lower.includes('missing model') ||
      lower.includes('errors in registry minecraft:block') ||
      lower.includes('could not execute entrypoint');
    const cleanFluidLog = !badFluidLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modFluidsClass = jarFiles.has('com/blockia/firecraft/registry/ModFluids.class');
    const modFluidBlocksClass = jarFiles.has('com/blockia/firecraft/registry/ModFluidBlocks.class');
    const fluidClass = jarFiles.has('com/blockia/firecraft/block/EmberFluid.class');
    const fluidBlockClass = jarFiles.has('com/blockia/firecraft/block/EmberFluidBlock.class');
    const modItemsClass = jarFiles.has('com/blockia/firecraft/registry/ModItems.class');
    const clientClass = jarFiles.has('com/blockia/firecraft/client/FirecraftClient.class');
    const blockstate = jarFiles.has('assets/firecraft/blockstates/ember_fluid.json');
    const blockModel = jarFiles.has('assets/firecraft/models/block/ember_fluid.json');
    const stillPng = jarFiles.has('assets/firecraft/textures/block/ember_fluid_still.png');
    const stillMeta = jarFiles.has('assets/firecraft/textures/block/ember_fluid_still.png.mcmeta');
    const flowPng = jarFiles.has('assets/firecraft/textures/block/ember_fluid_flow.png');
    const flowMeta = jarFiles.has('assets/firecraft/textures/block/ember_fluid_flow.png.mcmeta');
    const bucketModel = jarFiles.has('assets/firecraft/models/item/ember_bucket.json');
    const bucketTexture = jarFiles.has('assets/firecraft/textures/item/ember_bucket.png');
    const unzipBuf = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'buffer' }).stdout;
    const unzipText = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'utf8' }).stdout || '';
    let assetsOk = false;
    let langOk = false;
    if (blockstate && blockModel && stillPng && stillMeta && flowPng && flowMeta && bucketModel && bucketTexture) {
      const bs = JSON.parse(unzipText('assets/firecraft/blockstates/ember_fluid.json'));
      const model = JSON.parse(unzipText('assets/firecraft/models/block/ember_fluid.json'));
      const stillMetaJson = JSON.parse(unzipText('assets/firecraft/textures/block/ember_fluid_still.png.mcmeta'));
      const flowMetaJson = JSON.parse(unzipText('assets/firecraft/textures/block/ember_fluid_flow.png.mcmeta'));
      const bucketModelJson = JSON.parse(unzipText('assets/firecraft/models/item/ember_bucket.json'));
      const fa = JSON.parse(unzipText('assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(unzipText('assets/firecraft/lang/en_us.json'));
      const stillSize = pngSize(unzipBuf('assets/firecraft/textures/block/ember_fluid_still.png'));
      const flowSize = pngSize(unzipBuf('assets/firecraft/textures/block/ember_fluid_flow.png'));
      const bucketSize = pngSize(unzipBuf('assets/firecraft/textures/item/ember_bucket.png'));
      const framesOk =
        stillSize?.width === 16 && stillSize?.height === 128 &&
        flowSize?.width === 32 && flowSize?.height === 256 &&
        stillMetaJson.animation?.frametime === 2 &&
        flowMetaJson.animation?.frametime === 2;
      const bsOk =
        Object.keys(bs.variants ?? {}).length === 16 &&
        bs.variants['level=0'].model === 'firecraft:block/ember_fluid';
      const modelOk = model.textures?.all === 'firecraft:block/ember_fluid_still';
      const bucketOk =
        bucketSize?.width === 16 && bucketSize?.height === 16 &&
        bucketModelJson.textures?.layer0 === 'firecraft:item/ember_bucket';
      assetsOk = framesOk && bsOk && modelOk && bucketOk;
      langOk =
        fa['block.firecraft.ember_fluid'] === 'آب اخگر' &&
        fa['fluid_type.firecraft.ember_fluid'] === 'آب اخگر' &&
        fa['item.firecraft.ember_bucket'] === 'سطل آب اخگر' &&
        en['item.firecraft.ember_bucket'] === 'Ember Fluid Bucket';
    }

    const summary = {
      state: boot.state,
      doneSeen: boot.doneSeen,
      modLoaded: boot.modLoaded,
      registriesOk: boot.registriesOk,
      recipeOk: boot.recipeOk,
      componentsOk: boot.componentsOk,
      mobsOk: boot.mobsOk,
      worldgenOk: boot.worldgenOk,
      enchantmentsOk: boot.enchantmentsOk,
      effectsOk: boot.effectsOk,
      soundsOk: boot.soundsOk,
      guisOk: boot.guisOk,
      machinesOk: boot.machinesOk,
      cropsOk: boot.cropsOk,
      fluidsOk: boot.fluidsOk,
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modFluidsClass,
      modFluidBlocksClass,
      fluidClass,
      fluidBlockClass,
      modItemsClass,
      clientClass,
      blockstate,
      blockModel,
      stillPng,
      stillMeta,
      flowPng,
      flowMeta,
      bucketModel,
      bucketTexture,
      clientSourceOk,
      serverSourceOk,
      assetsOk,
      langOk,
      entriesOk,
      cleanFluidLog,
      fluidEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      fluidLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage34-fluid-boot.json'), JSON.stringify(summary, null, 2) + '\n');
    console.log(JSON.stringify(summary, null, 2));
    const ok =
      bootRes.ok &&
      boot.doneSeen &&
      boot.modLoaded &&
      boot.registriesOk &&
      boot.recipeOk &&
      boot.componentsOk &&
      boot.mobsOk &&
      boot.worldgenOk &&
      boot.enchantmentsOk &&
      boot.effectsOk &&
      boot.soundsOk === true &&
      boot.guisOk === true &&
      boot.machinesOk === true &&
      boot.cropsOk === true &&
      boot.fluidsOk === true &&
      boot.cleanShutdown &&
      modFluidsClass && modFluidBlocksClass && fluidClass && fluidBlockClass && modItemsClass && clientClass &&
      blockstate && blockModel && stillPng && stillMeta && flowPng && flowMeta && bucketModel && bucketTexture &&
      clientSourceOk && serverSourceOk && assetsOk && langOk && entriesOk && cleanFluidLog;
    if (!ok) {
      console.error('fluid boot log tail:');
      console.error((boot.logLines ?? []).slice(-80).join('\n'));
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
