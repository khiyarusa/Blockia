#!/usr/bin/env node
// Stage 30 gate: OGG import (valid + Persian rejection), waveform/trim/fade
// preview, real playback state, music disc preset, block/mob sound wiring,
// license record, undo, exported sounds.json/jukebox_song/block_sound_set and
// 3D sound scene telemetry.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4426;
const exportDir = '/tmp/blockia-sound-export';
const CHIME = 'b3111111-1111-4111-8111-111111111111';
const WHOOSH = 'b3222222-2222-4222-8222-222222222222';
const BLOCK = '22222222-2222-4222-8222-222222222222';
const ITEM = '11111111-1111-4111-8111-111111111111';
const MOB = 'ac111111-1111-4111-8111-111111111111';
const FIXTURE_CHIME = resolve(root, 'fixtures/ember_chime.ogg');

function pngSize(buf) {
  if (buf.length < 24 || buf[0] !== 0x89 || buf[1] !== 0x50 || buf[2] !== 0x4e || buf[3] !== 0x47) return null;
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
}

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--sound-demo'],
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
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const cmd = (command) => api('/command', { command, actor: 'user', labels: null });

  const metrics = { ok: false };
  const browser = await chromium.launch({ args: ['--autoplay-policy=no-user-gesture-required', '--disable-background-timer-throttling'] });
  try {
    // Fixture + export checks before UI mutations.
    const snap0 = await snapshot();
    const chime0 = snap0.project.nodes[CHIME];
    const whoosh0 = snap0.project.nodes[WHOOSH];
    const pvChime = snap0.soundPreview[CHIME];
    const pvWhoosh = snap0.soundPreview[WHOOSH];
    const fixtureOk =
      chime0.kind === 'sound' &&
      chime0.id === 'firecraft:ember_chime' &&
      chime0.category === 'record' &&
      chime0.channels === 1 &&
      chime0.sampleRate === 44100 &&
      chime0.durationMs === 600 &&
      chime0.musicDisc === true &&
      chime0.discComparatorOutput === 11 &&
      chime0.volume === 1 &&
      chime0.pitch === 1 &&
      chime0.provenance.license === 'CC0-1.0' &&
      chime0.provenance.author === 'تیم بلاکیا' &&
      chime0.subtitleFa === 'صدای زنگ اخگر' &&
      whoosh0.category === 'block' &&
      whoosh0.trimStartMs === 40 &&
      whoosh0.trimEndMs === 420 &&
      whoosh0.fadeInMs === 20 &&
      whoosh0.fadeOutMs === 30 &&
      Math.abs(whoosh0.volume - 0.85) < 0.001 &&
      Math.abs(whoosh0.pitch - 0.9) < 0.001 &&
      whoosh0.wireBlockUuid === BLOCK &&
      snap0.project.nodes[MOB].ambientSound === 'firecraft:ember_whoosh' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      pvChime.waveform.length === 48 &&
      new Set(pvChime.waveform.map((v) => v.toFixed(3))).size > 4 &&
      pvChime.durationMs === 600 &&
      pvChime.trimmedMs === 600 &&
      pvChime.discItemId === 'firecraft:music_disc_ember_chime' &&
      pvChime.discIcon.length === 16 * 16 * 4 &&
      pvChime.wiredBlockId === null &&
      pvChime.wiredMobLabels.length === 0 &&
      pvWhoosh.trimmedMs === 380 &&
      pvWhoosh.wiredBlockId === 'firecraft:ember_block' &&
      pvWhoosh.wiredMobLabels.includes('firecraft:ember_golem');

    // Export fixture mod (no Gradle build; boot script covers the jar/boot).
    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const read = (p) => readFileSync(resolve(exportDir, p));
      const readText = (p) => read(p).toString('utf8');
      const soundsJson = JSON.parse(readText('src/main/resources/assets/firecraft/sounds.json'));
      const chimeEvent = soundsJson.ember_chime;
      const whooshEvent = soundsJson.ember_whoosh;
      const oggEqual =
        read('src/main/resources/assets/firecraft/sounds/ember_chime.ogg').equals(readFileSync(FIXTURE_CHIME)) &&
        read('src/main/resources/assets/firecraft/sounds/ember_whoosh.ogg').length > 1000;
      const song = JSON.parse(readText('src/main/resources/data/firecraft/jukebox_song/ember_chime.json'));
      const bss = JSON.parse(readText('src/main/resources/data/firecraft/block_sound_set/ember_whoosh.json'));
      const discModel = JSON.parse(readText('src/main/resources/assets/firecraft/models/item/music_disc_ember_chime.json'));
      const discPng = pngSize(read('src/main/resources/assets/firecraft/textures/item/music_disc_ember_chime.png'));
      const items = readText('src/main/java/com/blockia/firecraft/registry/ModItems.java');
      const modSounds = readText('src/main/java/com/blockia/firecraft/registry/ModSounds.java');
      const mainJava = readText('src/main/java/com/blockia/firecraft/FirecraftMod.java');
      const blockJava = readText('src/main/java/com/blockia/firecraft/block/EmberBlock.java');
      const mobJava = readText('src/main/java/com/blockia/firecraft/entity/EmberGolem.java');
      const fa = JSON.parse(readText('src/main/resources/assets/firecraft/lang/fa_ir.json'));
      const en = JSON.parse(readText('src/main/resources/assets/firecraft/lang/en_us.json'));
      const apis = readText('BLOCKIA-APIS.md');
      const soundsJsonSchemaOk =
        chimeEvent &&
        whooshEvent &&
        Object.keys(soundsJson).length === 2 &&
        chimeEvent.subtitle === 'subtitles.firecraft.ember_chime' &&
        Array.isArray(chimeEvent.sounds) &&
        chimeEvent.sounds.length === 1 &&
        chimeEvent.sounds[0].name === 'firecraft:ember_chime' &&
        chimeEvent.sounds[0].volume === 1 &&
        chimeEvent.sounds[0].pitch === 1 &&
        chimeEvent.sounds[0].stream === true &&
        !('category' in chimeEvent.sounds[0]) &&
        !('category' in chimeEvent) &&
        whooshEvent.subtitle === 'subtitles.firecraft.ember_whoosh' &&
        whooshEvent.sounds[0].volume === 0.85 &&
        whooshEvent.sounds[0].pitch === 0.9 &&
        whooshEvent.sounds[0].stream === false;
      const songOk =
        song.comparator_output === 11 &&
        song.sound_event === 'firecraft:ember_chime' &&
        song.description.translate === 'jukebox_song.firecraft.ember_chime' &&
        Math.abs(song.length_in_seconds - 0.6) < 0.001;
      const bssOk =
        bss.break_sound === 'firecraft:ember_whoosh' &&
        bss.place_sound === 'firecraft:ember_whoosh' &&
        bss.step_sound === 'firecraft:ember_whoosh' &&
        bss.hit_sound === 'firecraft:ember_whoosh' &&
        bss.fall_sound === 'firecraft:ember_whoosh' &&
        !existsSync(resolve(exportDir, 'src/main/resources/data/firecraft/block_sound_set/ember_chime.json'));
      const discFilesOk =
        discModel.parent === 'minecraft:item/generated' &&
        discModel.textures.layer0 === 'firecraft:item/music_disc_ember_chime' &&
        discPng?.width === 16 &&
        discPng?.height === 16 &&
        !existsSync(resolve(exportDir, 'src/main/resources/assets/firecraft/models/item/music_disc_ember_whoosh.json'));
      const javaOk =
        items.includes('MUSIC_DISC_EMBER_CHIME') &&
        items.includes('jukeboxPlayable(ResourceKey.create(Registries.JUKEBOX_SONG, FirecraftMod.id("ember_chime")))') &&
        modSounds.includes('Blockia sounds:') &&
        modSounds.includes('Registry.register(BuiltInRegistries.SOUND_EVENT, FirecraftMod.id("ember_chime")') &&
        modSounds.includes('firecraft:ember_chime|category:record') &&
        modSounds.includes('disc:firecraft:music_disc_ember_chime(cmp:11)') &&
        modSounds.includes('block:firecraft:ember_block') &&
        modSounds.includes('mobs:firecraft:ember_golem') &&
        mainJava.includes('ModSounds.register();') &&
        blockJava.includes('ResourceKey.create(Registries.BLOCK_SOUND_SET, FirecraftMod.id("ember_whoosh"))') &&
        mobJava.includes('SoundEvent.createVariableRangeEvent(Identifier.fromNamespaceAndPath("firecraft", "ember_whoosh"))');
      const langOk =
        fa['subtitles.firecraft.ember_chime'] === 'صدای زنگ اخگر' &&
        en['subtitles.firecraft.ember_chime'] === 'Ember chime rings' &&
        fa['jukebox_song.firecraft.ember_chime'] === 'دیسک موسیقی زنگ اخگر' &&
        en['item.firecraft.music_disc_ember_chime'] === 'Ember Chime Disc' &&
        fa['subtitles.firecraft.ember_whoosh'] === 'بلوک اخگر صدا می‌ده';
      const apisOk = apis.includes('jukebox_song') && apis.includes('sounds.json') && apis.includes('block_sound_set');
      exportFilesOk = oggEqual && soundsJsonSchemaOk && songOk && bssOk && discFilesOk && javaOk && langOk && apisOk;
      metrics.exportDetail = { oggEqual, soundsJsonSchemaOk, songOk, bssOk, discFilesOk, javaOk, langOk, apisOk };
    }

    // Page 1: real 3D sound scene telemetry (no skip flag; weak-PC mode).
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_chime');
      window.__blockiaApp.openScreen('sounds');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getSoundVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const sv1 = await previewPage.evaluate(() => window.__blockiaPreview.getSoundVisual());
    await previewPage.evaluate(() => window.__blockiaApp.selectByRegistryId('firecraft:ember_whoosh'));
    await previewPage.waitForTimeout(300);
    const sv2 = await previewPage.evaluate(() => window.__blockiaPreview.getSoundVisual());
    const preview3dOk =
      sv1.active === true &&
      sv1.category === 'record' &&
      sv1.bars === 18 &&
      sv2.active === true &&
      sv2.category === 'block' &&
      sv2.bars === 18;
    await previewContext.close();

    // Page 2: fast functional checks without WebGL.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    const selectSound = async (id) => {
      await page.evaluate((rid) => {
        window.__blockiaApp.selectByRegistryId(rid);
        window.__blockiaApp.openScreen('sounds');
      }, id);
      await page.waitForFunction(
        (rid) => {
          const header = document.querySelector('[data-testid="sound-section"] .sound-head .ltr.mono');
          return Boolean(header && (header.textContent ?? '').trim() === rid);
        },
        id,
        { timeout: 5000, polling: 60 }
      );
      await page.waitForTimeout(120);
    };
    const node = async (uuid) => (await snapshot()).project.nodes[uuid];
    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 60 });
    const undoOne = async () => {
      const before = await rev();
      await page.locator('[data-testid="undo"]').evaluate((el) => el.click());
      await waitRev(before);
    };
    const fillChange = async (testId, value) => {
      const before = await rev();
      const loc = page.locator(`[data-testid="${testId}"]`);
      await loc.fill(String(value));
      await loc.dispatchEvent('change');
      await waitRev(before);
    };
    const selectChange = async (testId, value) => {
      const before = await rev();
      await page.locator(`[data-testid="${testId}"]`).selectOption(value);
      await waitRev(before);
    };

    await selectSound('firecraft:ember_chime');
    const barsLoc = page.locator('[data-testid="sound-wave-bar"]');
    const barCount = await barsLoc.count();
    const heights = await barsLoc.evaluateAll((els) => els.map((e) => e.style.height));
    // Wait for native Vorbis decode to provide real sample peaks.
    let decodedOk = false;
    for (let i = 0; i < 40; i += 1) {
      const hs = await barsLoc.evaluateAll((els) => els.map((e) => e.style.height));
      if (new Set(hs).size > 8 && hs.some((h) => parseInt(h, 10) > 70) && hs.some((h) => parseInt(h, 10) < 55)) {
        decodedOk = true;
        break;
      }
      await page.waitForTimeout(100);
    }
    const sectionText = await page.locator('[data-testid="sound-section"]').innerText();
    const trimNote0 = await page.locator('[data-testid="sound-trim-note"]').innerText();
    const discText = await page.locator('[data-testid="sound-disc-preview"]').innerText();
    const provText = await page.locator('[data-testid="sound-provenance-section"]').innerText();
    const provLicenseValue = await page.locator('[data-testid="sound-prov-license"]').inputValue();
    const provAuthorValue = await page.locator('[data-testid="sound-prov-author"]').inputValue();
    const exportText = await page.locator('[data-testid="sound-export-section"]').innerText();
    const humanCopy =
      sectionText.includes('شکل موج، برش و محو تدریجی') &&
      sectionText.includes('دیسک موسیقی (پیش‌تغییر آماده)') &&
      sectionText.includes('اتصال به بلوک و موجود') &&
      sectionText.includes('مجوز و سازندهٔ فایل صدا') &&
      sectionText.includes('فایل OGG بدون تغییر صادر می‌شه') &&
      trimNote0.includes('بخش پخش‌شده از') &&
      trimNote0.includes('۶۰۰ میلی‌ثانیه') &&
      discText.includes('دیسک موسیقی زنگ اخگر') &&
      discText.includes('firecraft:music_disc_ember_chime') &&
      provLicenseValue === 'CC0-1.0' &&
      provAuthorValue === 'تیم بلاکیا' &&
      provText.includes('منبع: synthesized') &&
      exportText.includes('assets/firecraft/sounds/ember_chime.ogg') &&
      exportText.includes('data/firecraft/jukebox_song/ember_chime.json') &&
      !sectionText.includes('undefined');

    await selectSound('firecraft:ember_whoosh');
    const whooshBars = await barsLoc.evaluateAll((els) => els.map((e) => e.className));
    const trimmedBars0 = whooshBars.filter((c) => c.includes('trimmed')).length;
    const fadeBars0 = whooshBars.filter((c) => c.includes('fade')).length;
    const whooshNote = await page.locator('[data-testid="sound-trim-note"]').innerText();
    const whooshWireText = await page.locator('[data-testid="sound-wiring-note"]').innerText();
    const whooshTrimOk =
      trimmedBars0 > 30 && trimmedBars0 < 48 && fadeBars0 > 0 &&
      whooshNote.includes('۳۸۰ میلی‌ثانیه') &&
      whooshNote.includes('محو شدن اول ۲۰ و محو شدن آخر ۳۰ میلی‌ثانیه') &&
      whooshWireText.includes('firecraft:ember_block') &&
      (await page.locator('[data-testid="sound-wire-mob-ambient-firecraft:ember_golem"]').getAttribute('class'))?.includes('active') === true;

    // Trim + fade UI edit, waveform region updates, preview playback.
    await selectSound('firecraft:ember_chime');
    await fillChange('sound-trim-start', 50);
    await fillChange('sound-trim-end', 250);
    await fillChange('sound-fade-in', 20);
    await fillChange('sound-fade-out', 30);
    const editedChime = await node(CHIME);
    const trimDom = await page.locator('[data-testid="sound-waveform"]').evaluate((el) => ({
      trimmed: Number(el.getAttribute('data-trimmed-ms')),
      bars: el.querySelectorAll('[data-testid="sound-wave-bar"].trimmed').length,
      fade: el.querySelectorAll('[data-testid="sound-wave-bar"].fade').length
    }));
    const trimEditOk =
      editedChime.trimStartMs === 50 &&
      editedChime.trimEndMs === 250 &&
      editedChime.fadeInMs === 20 &&
      editedChime.fadeOutMs === 30 &&
      trimDom.trimmed === 200 &&
      trimDom.bars > 8 &&
      trimDom.bars < 30 &&
      trimDom.fade > 0;
    for (let i = 0; i < 4; i += 1) await undoOne();
    const restoredChime = await node(CHIME);
    const trimUndoOk =
      restoredChime.trimStartMs === 0 &&
      restoredChime.trimEndMs === 600 &&
      restoredChime.fadeInMs === 0 &&
      restoredChime.fadeOutMs === 0;

    // Playback with a short trimmed window to observe real preview playback.
    await fillChange('sound-trim-start', 100);
    await fillChange('sound-trim-end', 260);
    const playBtn = page.locator('[data-testid="sound-play"]');
    await playBtn.click();
    await page.waitForTimeout(60);
    const playMid = await page.evaluate(() => {
      const b = document.querySelector('[data-testid="sound-play"]');
      const w = document.querySelector('[data-testid="sound-waveform"]');
      return {
        playing: b?.getAttribute('data-playing'),
        count: Number(b?.getAttribute('data-play-count')),
        mode: b?.getAttribute('data-play-mode'),
        head: Number(w?.getAttribute('data-playhead-ms'))
      };
    });
    await page.waitForFunction(
      () => document.querySelector('[data-testid="sound-play"]')?.getAttribute('data-playing') === 'false',
      null,
      { timeout: 5000, polling: 40 }
    );
    const playEnd = await page.evaluate(() => {
      const b = document.querySelector('[data-testid="sound-play"]');
      const w = document.querySelector('[data-testid="sound-waveform"]');
      return {
        playing: b?.getAttribute('data-playing'),
        count: Number(b?.getAttribute('data-play-count')),
        head: Number(w?.getAttribute('data-playhead-ms'))
      };
    });
    const playbackOk =
      playMid.playing === 'true' &&
      playMid.count === 1 &&
      (playMid.mode === 'webaudio' || playMid.mode === 'audio') &&
      playMid.head >= 100 &&
      playEnd.playing === 'false' &&
      playEnd.count === 1 &&
      playEnd.head === 260;
    await undoOne();
    await undoOne();

    // Field edits + undo.
    await fillChange('sound-volume', 0.5);
    const volOk = Math.abs((await node(CHIME)).volume - 0.5) < 0.001;
    await undoOne();
    const volUndoOk = (await node(CHIME)).volume === 1;
    await fillChange('sound-pitch', 1.2);
    const pitchOk = Math.abs((await node(CHIME)).pitch - 1.2) < 0.001;
    await undoOne();
    const pitchUndoOk = (await node(CHIME)).pitch === 1;
    await selectChange('sound-category', 'music');
    const catOk = (await node(CHIME)).category === 'music';
    await undoOne();
    const catUndoOk = (await node(CHIME)).category === 'record';
    await fillChange('sound-subtitle-fa', 'صدای تست زنگ');
    const subOk = (await node(CHIME)).subtitleFa === 'صدای تست زنگ';
    await undoOne();
    const subUndoOk = (await node(CHIME)).subtitleFa === 'صدای زنگ اخگر';
    await fillChange('sound-disc-comparator', 13);
    const cmpOk = (await node(CHIME)).discComparatorOutput === 13;
    await undoOne();
    const cmpUndoOk = (await node(CHIME)).discComparatorOutput === 11;
    // Music disc preset toggle off/on.
    await page.locator('[data-testid="sound-music-disc"]').click();
    await page.waitForFunction(() => window.__blockiaApp.getSnapshot().revision > 0 && !document.querySelector('[data-testid="sound-disc-preview"]'));
    const discOff = (await node(CHIME)).musicDisc === false && (await snapshot()).soundPreview[CHIME].discItemId === null;
    await page.locator('[data-testid="sound-music-disc"]').click();
    await page.waitForFunction(() => document.querySelector('[data-testid="sound-disc-preview"]'));
    const discOn = (await node(CHIME)).musicDisc === true && (await snapshot()).soundPreview[CHIME].discItemId === 'firecraft:music_disc_ember_chime';
    const discToggleOk = discOff && discOn;
    // Duplicate wiring warning + undo.
    await selectChange('sound-wire-block', BLOCK);
    const dupSnap = await snapshot();
    const dupWarn = dupSnap.validation.warnings.some((w) => w.code === 'sound.block_wiring_duplicate' && w.nodeUuid === CHIME);
    const dupUi = (await page.locator('[data-testid="sound-wiring-issue"]').innerText()).includes('چند صدا');
    await undoOne();
    const dupUndoOk = (await snapshot()).validation.warnings.length === 0;
    const dupWiringOk = dupWarn && dupUi && dupUndoOk;
    // Unwire whoosh block then undo.
    await selectSound('firecraft:ember_whoosh');
    await selectChange('sound-wire-block', '');
    const unwired = (await node(WHOOSH)).wireBlockUuid === null && (await page.locator('[data-testid="sound-wiring-note"]').innerText()).includes('هیچ بلوکی');
    await undoOne();
    const rewired = (await node(WHOOSH)).wireBlockUuid === BLOCK;
    const blockWireOk = unwired && rewired;
    // Mob sound wiring (hurt slot) then undo.
    const beforeMob = await rev();
    await page.locator('[data-testid="sound-wire-mob-hurt-firecraft:ember_golem"]').click();
    await waitRev(beforeMob);
    const mobWired = (await node(MOB)).hurtSound === 'firecraft:ember_whoosh';
    await undoOne();
    const mobUndoOk = (await node(MOB)).hurtSound === 'minecraft:entity.generic.hurt';
    const mobWireOk = mobWired && mobUndoOk;
    // Provenance edit + undo.
    await selectSound('firecraft:ember_chime');
    await selectChange('sound-prov-license', 'CC-BY-4.0');
    const licOk = (await node(CHIME)).provenance.license === 'CC-BY-4.0';
    await fillChange('sound-prov-author', 'امین');
    const authorOk = (await node(CHIME)).provenance.author === 'امین';
    await undoOne();
    const authorUndoOk = (await node(CHIME)).provenance.author === 'تیم بلاکیا';
    await undoOne();
    const licUndoOk = (await node(CHIME)).provenance.license === 'CC0-1.0';
    const provenanceEditOk = licOk && authorOk && authorUndoOk && licUndoOk;

    // UI Persian rejection: volume > 1 shows exact field error, no change committed.
    const revBeforeBad = await rev();
    await page.locator('[data-testid="sound-volume"]').fill('2');
    await page.locator('[data-testid="sound-volume"]').dispatchEvent('change');
    await page.locator('[data-testid="sound-volume-issue"]').waitFor({ timeout: 3000 });
    const volErr = await page.locator('[data-testid="sound-volume-issue"]').innerText();
    const uiRejectOk =
      (await rev()) === revBeforeBad &&
      volErr.includes('بین ۰ تا ۱') &&
      (await node(CHIME)).volume === 1;
    await page.locator('[data-testid="sound-volume"]').fill('1');
    await page.locator('[data-testid="sound-volume"]').dispatchEvent('change');

    // API Persian rejects for every range/reference family.
    const rejects = [];
    const expectReject = async (command, field, mustContain) => {
      const res = await cmd(command);
      const ok = !res.ok && res.error?.field === field && (!mustContain || res.error.messageFa.includes(mustContain)) && /[\u0600-\u06FF]/.test(res.error?.messageFa ?? '');
      rejects.push({ cmd: command.cmd, field, ok, gotField: res.error?.field ?? null, msg: res.error?.messageFa ?? null });
      return ok;
    };
    let rejectsOk = true;
    rejectsOk = (await expectReject({ cmd: 'TrimSound', uuid: CHIME, trimStartMs: 500, trimEndMs: 100, fadeInMs: 0, fadeOutMs: 0 }, 'trimEndMs', 'پایان')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'TrimSound', uuid: CHIME, trimStartMs: 0, trimEndMs: 400, fadeInMs: 250, fadeOutMs: 200 }, 'fadeInMs', 'محو')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetSoundField', uuid: CHIME, update: { field: 'volume', value: 2 } }, 'volume')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetSoundField', uuid: CHIME, update: { field: 'pitch', value: 0.1 } }, 'pitch')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetSoundField', uuid: CHIME, update: { field: 'discComparatorOutput', value: 0 } }, 'discComparatorOutput')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetSoundField', uuid: CHIME, update: { field: 'wireBlockUuid', value: ITEM } }, 'wireBlockUuid')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'SetSoundField', uuid: CHIME, update: { field: 'wireBlockUuid', value: 'missing-uuid' } }, 'wireBlockUuid')) && rejectsOk;

    // Import flow: bad WAV rejected in Persian, valid OGG imported with license,
    // subtitle warning appears, delete + undo and import undo restore state.
    await page.locator('[data-testid="sound-import-toggle"]').click();
    await page.locator('[data-testid="sound-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="sound-import-license"]').selectOption('CC-BY-4.0');
    await page.locator('[data-testid="sound-import-author"]').fill('آزمون');
    await page.locator('[data-testid="sound-import-file"]').setInputFiles({
      name: 'bad.wav',
      mimeType: 'audio/wav',
      buffer: Buffer.from('RIFF\u0000\u0000\u0000\u0000WAVEfmt ')
    });
    await page.locator('[data-testid="sound-import-error"]').waitFor({ timeout: 3000 });
    const importErrText = await page.locator('[data-testid="sound-import-error"]').innerText();
    const badImportOk =
      importErrText.includes('OGG') &&
      importErrText.includes('WAV') &&
      Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'sound').length === 2;
    const revBeforeImport = await rev();
    await page.locator('[data-testid="sound-import-file"]').setInputFiles(FIXTURE_CHIME);
    await waitRev(revBeforeImport);
    await page.waitForFunction(
      () => Object.values(window.__blockiaApp.getSnapshot().project.nodes).some((n) => n.id === 'firecraft:ember_chime_2'),
      null,
      { timeout: 5000, polling: 60 }
    );
    const snapImp = await snapshot();
    const imported = Object.values(snapImp.project.nodes).find((n) => n.kind === 'sound' && n.id === 'firecraft:ember_chime_2');
    const importedWarn = snapImp.validation.warnings.some((w) => w.code === 'sound.subtitle_missing' && w.nodeUuid === imported.uuid);
    await page.locator('[data-testid="sound-subtitle-issue"]').waitFor({ timeout: 3000 });
    const importOk =
      imported &&
      imported.durationMs === 600 &&
      imported.channels === 1 &&
      imported.sampleRate === 44100 &&
      imported.provenance.license === 'CC-BY-4.0' &&
      imported.provenance.author === 'آزمون' &&
      imported.oggBase64.length === readFileSync(FIXTURE_CHIME).toString('base64').length &&
      importedWarn;
    const deleteBefore = await rev();
    await page.locator('[data-testid="sound-delete"]').click();
    await waitRev(deleteBefore);
    const deleted = !(await snapshot()).project.nodes[imported.uuid];
    await undoOne();
    const restored = Boolean((await snapshot()).project.nodes[imported.uuid]);
    await undoOne();
    const importUndo = !Object.values((await snapshot()).project.nodes).some((n) => n.id === 'firecraft:ember_chime_2');
    const importUndoOk = deleted && restored && importUndo;

    // Final clone flow check via API: duplicate import id rejected.
    const dupImport = await cmd({
      cmd: 'ImportSound',
      id: 'firecraft:ember_chime',
      nameFa: 'تکراری',
      nameEn: 'Dup',
      sourceBase64: readFileSync(FIXTURE_CHIME).toString('base64'),
      fileName: 'ember_chime.ogg',
      category: 'record',
      license: 'CC0-1.0',
      author: 'تیم بلاکیا',
      note: null
    });
    const dupImportOk = !dupImport.ok && dupImport.error?.field === 'id' && rejectsOk;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      barCount,
      decodedOk,
      humanCopy,
      whooshTrimOk,
      trimEditOk,
      trimUndoOk,
      playbackOk,
      playMid,
      playEnd,
      volOk,
      volUndoOk,
      pitchOk,
      pitchUndoOk,
      catOk,
      catUndoOk,
      subOk,
      subUndoOk,
      cmpOk,
      cmpUndoOk,
      discToggleOk,
      dupWiringOk,
      blockWireOk,
      mobWireOk,
      provenanceEditOk,
      uiRejectOk,
      rejectsOk,
      rejects,
      badImportOk,
      importOk,
      importUndoOk,
      dupImportOk
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'decodedOk', 'humanCopy', 'whooshTrimOk',
      'trimEditOk', 'trimUndoOk', 'playbackOk', 'volOk', 'volUndoOk', 'pitchOk', 'pitchUndoOk', 'catOk',
      'catUndoOk', 'subOk', 'subUndoOk', 'cmpOk', 'cmpUndoOk', 'discToggleOk', 'dupWiringOk', 'blockWireOk',
      'mobWireOk', 'provenanceEditOk', 'uiRejectOk', 'rejectsOk', 'badImportOk', 'importOk', 'importUndoOk',
      'dupImportOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true) && barCount === 48;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/sound-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
