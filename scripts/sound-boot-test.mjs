#!/usr/bin/env node
// Stage 30 gate: export + Gradle build sound demo mod, verify jar sound
// assets/classes/data, boot on fresh headless Fabric 26.4.1, assert logs,
// jukebox disc item harness and clean shutdown.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4427;
const exportDir = '/tmp/blockia-sound-boot-export';
const projectDir = '/tmp/blockia-sound-boot-project';
const EXPECTED = [
  'firecraft:ember_chime|category:record|ogg:ember_chime/ember_chime.ogg|rate:44100|ch:1|dur:600ms|trim:0-600|fade:0/0|vol:1.00|pitch:1.00|subtitle:firecraft/ember_chime/false|disc:firecraft:music_disc_ember_chime(cmp:11)|block:none|mobs:none',
  'firecraft:ember_whoosh|category:block|ogg:ember_whoosh/ember_whoosh.ogg|rate:44100|ch:1|dur:450ms|trim:40-420|fade:20/30|vol:0.85|pitch:0.90|subtitle:firecraft/ember_whoosh/false|disc:none|block:firecraft:ember_block|mobs:firecraft:ember_golem'
];

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--sound-demo', '--project-dir', projectDir],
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
      console.error('sound export/build failed:', exportRes.messageFa);
      console.error(JSON.stringify(exportRes.snapshot?.export ?? {}, null, 2));
      process.exitCode = 1;
      return;
    }
    const jarPath = exportRes.snapshot?.export?.jarPath ?? null;
    const bootRes = await fetch(`http://127.0.0.1:${port}/api/boot/run`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ dir: exportDir, jar: jarPath, timeoutSecs: 240 })
    }).then((r) => r.json());
    const boot = bootRes.snapshot?.boot ?? {};
    mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
    const logFile = boot.logPath && existsSync(boot.logPath) ? boot.logPath : null;
    if (logFile) copyFileSync(logFile, resolve(root, 'boot-logs/stage30-sound-boot.log'));
    const fullLog = logFile ? readFileSync(logFile, 'utf8') : (boot.logLines ?? []).join('\n');
    const line = fullLog.split(/\r?\n/).find((l) => l.includes('Blockia sounds:'));
    const entries = line
      ? line
          .slice(line.indexOf('Blockia sounds:') + 'Blockia sounds:'.length)
          .trim()
          .split(';')
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const entriesOk =
      entries.length === EXPECTED.length &&
      [...entries].sort().join('\n') === [...EXPECTED].sort().join('\n');
    const lower = fullLog.toLowerCase();
    const badSoundLog =
      (lower.includes('failed to parse') && (lower.includes('jukebox_song') || lower.includes('block_sound_set'))) ||
      lower.includes("couldn't parse") ||
      lower.includes('errors in registry minecraft:jukebox_song') ||
      lower.includes('errors in registry minecraft:block_sound_set') ||
      lower.includes('errors in registry minecraft:sound_event') ||
      lower.includes('failed to get element') ||
      lower.includes('unknown item') ||
      lower.includes('unknown sound');
    const cleanSoundLog = !badSoundLog;

    const list = spawnSync('jar', ['tf', jarPath], { encoding: 'utf8' });
    const jarFiles = new Set((list.stdout || '').split('\n').map((l) => l.trim()));
    const modSoundsClass = jarFiles.has('com/blockia/firecraft/registry/ModSounds.class');
    const modItemsClass = jarFiles.has('com/blockia/firecraft/registry/ModItems.class');
    const soundsJsonInJar = jarFiles.has('assets/firecraft/sounds.json');
    const oggChimeInJar = jarFiles.has('assets/firecraft/sounds/ember_chime.ogg');
    const oggWhooshInJar = jarFiles.has('assets/firecraft/sounds/ember_whoosh.ogg');
    const jukeboxInJar = jarFiles.has('data/firecraft/jukebox_song/ember_chime.json');
    const blockSetInJar = jarFiles.has('data/firecraft/block_sound_set/ember_whoosh.json');
    const noChimeBlockSet = !jarFiles.has('data/firecraft/block_sound_set/ember_chime.json');
    const discModelInJar = jarFiles.has('assets/firecraft/models/item/music_disc_ember_chime.json');
    const discPngInJar = jarFiles.has('assets/firecraft/textures/item/music_disc_ember_chime.png');
    const langFaInJar = jarFiles.has('assets/firecraft/lang/fa_ir.json');
    const langEnInJar = jarFiles.has('assets/firecraft/lang/en_us.json');

    const unzipText = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'utf8' }).stdout || '';
    const unzipBuf = (entry) => spawnSync('unzip', ['-p', jarPath, entry], { encoding: 'buffer' }).stdout;
    let jarDataOk = false;
    let jarDetail = {};
    if (soundsJsonInJar && jukeboxInJar && blockSetInJar) {
      const soundsJson = JSON.parse(unzipText('assets/firecraft/sounds.json'));
      const song = JSON.parse(unzipText('data/firecraft/jukebox_song/ember_chime.json'));
      const bss = JSON.parse(unzipText('data/firecraft/block_sound_set/ember_whoosh.json'));
      const fa = JSON.parse(unzipText('assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(unzipText('assets/firecraft/lang/en_us.json'));
      const oggChimeBytes = unzipBuf('assets/firecraft/sounds/ember_chime.ogg');
      const png = unzipBuf('assets/firecraft/textures/item/music_disc_ember_chime.png');
      const pngOk = png && png.length >= 24 && png.readUInt32BE(16) === 16 && png.readUInt32BE(20) === 16;
      const soundsJsonOk =
        soundsJson.ember_chime.sounds[0].name === 'firecraft:ember_chime' &&
        soundsJson.ember_chime.sounds[0].stream === true &&
        soundsJson.ember_whoosh.sounds[0].volume === 0.85 &&
        soundsJson.ember_whoosh.sounds[0].pitch === 0.9 &&
        !('category' in soundsJson.ember_chime);
      const songOk =
        song.sound_event === 'firecraft:ember_chime' &&
        song.comparator_output === 11 &&
        song.description.translate === 'jukebox_song.firecraft.ember_chime' &&
        Math.abs(song.length_in_seconds - 0.6) < 0.001;
      const bssOk =
        bss.break_sound === 'firecraft:ember_whoosh' &&
        bss.place_sound === 'firecraft:ember_whoosh' &&
        bss.step_sound === 'firecraft:ember_whoosh' &&
        bss.hit_sound === 'firecraft:ember_whoosh' &&
        bss.fall_sound === 'firecraft:ember_whoosh';
      const oggEqual = oggChimeBytes && oggChimeBytes.equals(readFileSync(resolve(root, 'fixtures/ember_chime.ogg')));
      const langOk =
        fa['subtitles.firecraft.ember_chime'] === 'صدای زنگ اخگر' &&
        en['jukebox_song.firecraft.ember_chime'] === 'Ember Chime Disc' &&
        fa['item.firecraft.music_disc_ember_chime'] === 'دیسک موسیقی زنگ اخگر';
      jarDataOk = soundsJsonOk && songOk && bssOk && oggEqual && pngOk && langOk;
      jarDetail = { soundsJsonOk, songOk, bssOk, oggEqual, pngOk, langOk };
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
      cleanShutdown: boot.cleanShutdown,
      durationMs: boot.durationMs,
      modSoundsClass,
      modItemsClass,
      soundsJsonInJar,
      oggChimeInJar,
      oggWhooshInJar,
      jukeboxInJar,
      blockSetInJar,
      noChimeBlockSet,
      discModelInJar,
      discPngInJar,
      langFaInJar,
      langEnInJar,
      jarDataOk,
      jarDetail,
      entriesOk,
      cleanSoundLog,
      soundEntries: entries,
      expectedEntries: EXPECTED,
      messageFa: boot.messageFa ?? null,
      soundLogLine: line ?? null
    };
    writeFileSync(resolve(root, 'boot-logs/stage30-sound-boot.json'), JSON.stringify(summary, null, 2) + '\n');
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
      boot.cleanShutdown &&
      modSoundsClass && modItemsClass &&
      soundsJsonInJar && oggChimeInJar && oggWhooshInJar && jukeboxInJar && blockSetInJar &&
      noChimeBlockSet && discModelInJar && discPngInJar && langFaInJar && langEnInJar &&
      jarDataOk && entriesOk && cleanSoundLog;
    if (!ok) {
      console.error('sound boot log tail:');
      console.error((boot.logLines ?? []).slice(-70).join('\n'));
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
