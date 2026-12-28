#!/usr/bin/env node
// Stage 38 gate: typed config keys, generated ModConfig/ConfigScreen, range/
// default edits+undo, Persian rejects, secret guard, create/delete flow.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4458;
const exportDir = '/tmp/blockia-config-export';
const GLOW = 'c9999999-9999-4999-8999-999999999991';
const HINTS = 'c9999999-9999-4999-8999-999999999994';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--config-demo'],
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
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const snap0 = await snapshot();
    const g0 = snap0.project.nodes[GLOW];
    const hints0 = snap0.project.nodes[HINTS];
    const pv0 = snap0.configPreview[GLOW];
    const fixtures = Object.values(snap0.project.nodes).filter((n) => n.kind === 'config_key');
    const fixtureOk =
      fixtures.length === 4 &&
      g0.key === 'ember_glow' &&
      g0.nameFa === 'درخشش اخگر' &&
      g0.nameEn === 'Ember Glow' &&
      g0.valueType === 'float' &&
      g0.defaultValue === '0.5' &&
      g0.minValue === 0 &&
      g0.maxValue === 1 &&
      g0.side === 'common' &&
      g0.requiresRestart === false &&
      hints0.key === 'show_hints' &&
      hints0.valueType === 'bool' &&
      hints0.side === 'client' &&
      snap0.validation.errors.length === 0 &&
      snap0.validation.warnings.length === 0 &&
      pv0.key === 'ember_glow' &&
      pv0.typeLabelFa === 'عدد اعشاری' &&
      pv0.defaultLabelFa === '0.5' &&
      pv0.rangeLabelFa === 'عدد 0 تا 1' &&
      pv0.sideLabelFa.includes('مشترک') &&
      pv0.restartLabelFa.includes('بدون نیاز') &&
      pv0.summary.includes('ember_glow|type:float|default:0.5|range:0..1|side:common|restart:false') &&
      pv0.jsonPreview.includes('"ember_glow": 0.5') &&
      pv0.defaultsJsonPreview.includes('"max_ember_blocks": 8') &&
      pv0.defaultsJsonPreview.includes('"show_hints": true') &&
      pv0.screenLines.some((l) => l.includes('درخشش اخگر')) &&
      pv0.labelKey.endsWith('ember_glow.label');

    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true });
    const exportOk = exp.ok === true;
    let exportFilesOk = false;
    if (exportOk) {
      const text = (p) => readFileSync(resolve(exportDir, p), 'utf8');
      try {
        const cfg = text('src/main/java/com/blockia/firecraft/config/ModConfig.java');
        const probe = text('src/main/java/com/blockia/firecraft/config/BlockiaConfigProbe.java');
        const screen = text('src/client/java/com/blockia/firecraft/client/ConfigScreen.java');
        const client = text('src/client/java/com/blockia/firecraft/client/FirecraftClient.java');
        const main = text('src/main/java/com/blockia/firecraft/FirecraftMod.java');
        const fa = JSON.parse(text('src/main/resources/assets/firecraft/lang/fa_ir.json'));
        const en = JSON.parse(text('src/main/resources/assets/firecraft/lang/en_us.json'));
        const apis = text('BLOCKIA-APIS.md');
        const codeOk =
          cfg.includes('public final class ModConfig') &&
          cfg.includes('DEFAULTS = { "0.5", "سلام از بلاکیا", "8", "true" }') &&
          cfg.includes('MINS = { 0, 0, 1, 0 }') &&
          cfg.includes('MAXS = { 1, 0, 64, 1 }') &&
          cfg.includes('Blockia config clamped') &&
          cfg.includes('Blockia config wrote defaults') &&
          cfg.includes('FabricLoader.getInstance().getConfigDir().resolve("firecraft.json")') &&
          probe.includes('blockia_config_probe') &&
          probe.includes('clamped values ') &&
          probe.includes('notabool') &&
          screen.includes('public class ConfigScreen extends Screen') &&
          screen.includes('ModConfig.keys()') &&
          client.includes('ClientCommandRegistrationCallback.EVENT.register') &&
          client.includes('ClientCommands.literal("blockia_config")') &&
          client.includes('new ConfigScreen()') &&
          main.includes('ModConfig.load();');
        const langOk =
          fa['config.firecraft.ember_glow.label'] === 'درخشش اخگر' &&
          fa['config.firecraft.ember_glow.comment'].includes('درخشش') &&
          fa['config.firecraft.title'] === 'تنظیمات' &&
          en['config.firecraft.show_hints.label'] === 'Show Hints' &&
          en['config.firecraft.title'] === 'Config' &&
          apis.includes('com.google.gson') &&
          apis.includes('FabricLoader') &&
          apis.includes('ClientCommandRegistrationCallback');
        exportFilesOk = codeOk && langOk;
        metrics.exportDetail = { codeOk, langOk };
      } catch (e) {
        metrics.exportDetail = { error: String(e) };
      }
    }

    // Page 1: 3D config panel scene telemetry.
    const previewContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const previewPage = await previewContext.newPage();
    await previewPage.addInitScript(() => localStorage.setItem('blockia.weakPc', '1'));
    await previewPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await previewPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await previewPage.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('ember_glow');
      window.__blockiaApp.openScreen('config');
    });
    await previewPage.waitForFunction(() => window.__blockiaPreview?.getConfigVisual, null, { timeout: 8000 });
    await previewPage.waitForTimeout(450);
    const cv = await previewPage.evaluate(() => window.__blockiaPreview.getConfigVisual());
    const preview3dOk =
      cv.active === true &&
      cv.key === 'ember_glow' &&
      cv.valueType === 'float' &&
      cv.side === 'common' &&
      cv.requiresRestart === false &&
      cv.range === 1 &&
      cv.parts >= 8;
    await previewContext.close();

    // Page 2: functional checks without WebGL.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => {
      localStorage.setItem('blockia.weakPc', '1');
      localStorage.setItem('blockia.skipPreview3d', '1');
    });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('ember_glow');
      window.__blockiaApp.openScreen('config');
    });
    await page.locator('[data-testid="config-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(250);
    const snap = () => snapshot();
    const node = async (uuid = GLOW) => (await snap()).project.nodes[uuid];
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
    const bumpUndo = async () => {
      await fillChange('config-name-fa', 'تنظیم موقت');
      await undoOne();
    };

    const sectionText = await page.locator('[data-testid="config-section"]').innerText();
    const syncText = await page.locator('[data-testid="config-sync-note"]').innerText();
    const exportText = await page.locator('[data-testid="config-export-section"]').innerText();
    const jsonText = await page.locator('[data-testid="config-json-preview"]').innerText();
    const defaultsText = await page.locator('[data-testid="config-defaults-json-preview"]').innerText();
    const screenText = await page.locator('[data-testid="config-screen-preview"]').innerText();
    const humanCopy =
      sectionText.includes('پیش‌نمایش فایل کانفیگ و صفحهٔ بازی') &&
      sectionText.includes('کلید و عنوان') &&
      sectionText.includes('نوع، مقدار پیش‌فرض و محدوده') &&
      sectionText.includes('فایل‌های خروجی تنظیمات') &&
      sectionText.includes('کلیدهای تنظیمات') &&
      syncText.includes('سرور') &&
      syncText.includes('بازیکن') &&
      syncText.includes('config/firecraft.json') &&
      syncText.includes('/blockia_config') &&
      syncText.includes('کلیدهای حساس') &&
      exportText.includes('ModConfig.java') &&
      exportText.includes('ConfigScreen.java') &&
      jsonText.includes('"ember_glow": 0.5') &&
      defaultsText.includes('"max_ember_blocks": 8') &&
      screenText.includes('درخشش اخگر') &&
      !sectionText.includes('undefined');
    const keyRows = await page.locator('[data-testid="config-key-row"]').evaluateAll((els) =>
      els.map((el) => el.getAttribute('data-key'))
    );
    const previewDomOk =
      keyRows.length === 4 &&
      keyRows.includes('ember_glow') &&
      keyRows.includes('show_hints') &&
      (await page.locator('[data-testid="config-json-preview"]').count()) === 1 &&
      screenText.includes('/blockia_config');

    // Select show_hints from key tabs: client side + restart-free labels.
    await page.locator('[data-testid="config-key-row"][data-key="show_hints"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="config-json-preview"]')?.textContent?.includes('"show_hints"'),
      null,
      { timeout: 3000 }
    );
    const switchOk =
      (await page.locator('[data-testid="config-preview-section"]').innerText()).includes('فقط سمت بازیکن') &&
      (await page.locator('[data-testid="config-screen-preview"]').innerText()).includes('نشون دادن راهنماها');
    await page.locator('[data-testid="config-key-row"][data-key="ember_glow"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="config-json-preview"]')?.textContent?.includes('"ember_glow"'),
      null,
      { timeout: 3000 }
    );

    // Edits + undo.
    await fillChange('config-name-fa', 'درخشش آزمون');
    const nameFaOk = (await node()).nameFa === 'درخشش آزمون' && (await page.locator('[data-testid="config-preview-section"]').innerText()).includes('درخشش آزمون');
    await undoOne();
    const nameFaUndoOk = (await node()).nameFa === 'درخشش اخگر';
    await fillChange('config-name-en', 'Test Glow');
    const nameEnOk = (await node()).nameEn === 'Test Glow';
    await undoOne();
    await fillChange('config-comment-fa', 'توضیح آزمون');
    const commentOk = (await node()).commentFa === 'توضیح آزمون';
    await undoOne();
    const commentUndoOk = (await node()).commentFa.includes('شدت نور');
    await fillChange('config-default', '0.7');
    const defaultOk =
      (await node()).defaultValue === '0.7' &&
      (await snapshot()).configPreview[GLOW].jsonPreview.includes('"ember_glow": 0.7') &&
      (await page.locator('[data-testid="config-preview-section"]').innerText()).includes('0.7');
    await undoOne();
    const defaultUndoOk = (await node()).defaultValue === '0.5';
    await fillChange('config-min', '0.1');
    const minOk = (await node()).minValue === 0.1 && (await snapshot()).configPreview[GLOW].rangeLabelFa === 'عدد 0.1 تا 1';
    await undoOne();
    const minUndoOk = (await node()).minValue === 0;
    await fillChange('config-max', '0.9');
    const maxOk = (await node()).maxValue === 0.9;
    await undoOne();
    const maxUndoOk = (await node()).maxValue === 1;
    await selectChange('config-side', 'client');
    const sideOk = (await node()).side === 'client' && (await snapshot()).configPreview[GLOW].sideLabelFa.includes('فقط سمت بازیکن');
    await undoOne();
    const sideUndoOk = (await node()).side === 'common';
    const beforeRestart = await rev();
    await page.locator('[data-testid="config-restart"]').click();
    await waitRev(beforeRestart);
    const restartOk =
      (await node()).requiresRestart === true &&
      (await snapshot()).configPreview[GLOW].restartLabelFa.includes('ری‌استارت') &&
      (await snapshot()).configPreview[GLOW].summary.includes('restart:true') &&
      (await page.locator('[data-testid="config-preview-section"]').innerText()).includes('ری‌استارت نیاز داره');
    await undoOne();
    const restartUndoOk = (await node()).requiresRestart === false;
    await fillChange('config-key', 'ember_glow_2');
    const keyOk = (await node()).key === 'ember_glow_2' && (await snapshot()).configPreview[GLOW].key === 'ember_glow_2';
    await undoOne();
    const keyUndoOk = (await node()).key === 'ember_glow';
    await page.locator('[data-testid="config-key-row"][data-key="show_hints"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="config-json-preview"]')?.textContent?.includes('"show_hints"'),
      null,
      { timeout: 3000 }
    );
    await selectChange('config-type', 'string');
    const typeOk =
      (await node(HINTS)).valueType === 'string' &&
      (await node(HINTS)).defaultValue === 'true' &&
      (await snapshot()).configPreview[HINTS].typeLabelFa === 'متن' &&
      (await snapshot()).configPreview[HINTS].summary.includes('show_hints|type:string|default:true');
    await undoOne();
    const typeUndoOk = (await node(HINTS)).valueType === 'bool';
    await page.locator('[data-testid="config-key-row"][data-key="ember_glow"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="config-json-preview"]')?.textContent?.includes('"ember_glow"'),
      null,
      { timeout: 3000 }
    );

    // UI rejected edits show Persian field errors and keep the fixture intact.
    await page.locator('[data-testid="config-key"]').fill('Bad Key');
    await page.locator('[data-testid="config-key"]').dispatchEvent('change');
    await page.locator('[data-testid="config-key-issue"]').waitFor({ timeout: 4000 });
    const uiKey = await page.locator('[data-testid="config-key-issue"]').innerText();
    const uiKeyOk = uiKey.includes('کلید تنظیم فقط') && (await node()).key === 'ember_glow';
    await fillChange('config-key', 'ember_glow_tmp');
    await undoOne();
    await page.locator('[data-testid="config-key"]').fill('api_token');
    await page.locator('[data-testid="config-key"]').dispatchEvent('change');
    await page.locator('[data-testid="config-key-issue"]').waitFor({ timeout: 4000 });
    const uiSecret = await page.locator('[data-testid="config-key-issue"]').innerText();
    const uiSecretOk = uiSecret.includes('کلیدهای حساس') && (await node()).key === 'ember_glow';
    await fillChange('config-key', 'ember_glow_tmp');
    await undoOne();
    await page.locator('[data-testid="config-default"]').fill('abc');
    await page.locator('[data-testid="config-default"]').dispatchEvent('change');
    await page.locator('[data-testid="config-default-issue"]').waitFor({ timeout: 4000 });
    const uiDefault = await page.locator('[data-testid="config-default-issue"]').innerText();
    const uiDefaultOk = uiDefault.includes('باید عدد باشه') && (await node()).defaultValue === '0.5';
    await fillChange('config-default', '0.7');
    await undoOne();
    await page.locator('[data-testid="config-min"]').fill('5');
    await page.locator('[data-testid="config-min"]').dispatchEvent('change');
    await page.locator('[data-testid="config-range-issue"]').waitFor({ timeout: 4000 });
    const uiRange = await page.locator('[data-testid="config-range-issue"]').innerText();
    const uiRangeOk = uiRange.includes('کمترین مقدار') && (await node()).minValue === 0;
    await fillChange('config-min', '0.2');
    await undoOne();

    // Create flow via UI: duplicate error, valid key, comment warning, delete + undo.
    await page.locator('[data-testid="config-new"]').click();
    await page.locator('[data-testid="config-create-card"]').waitFor({ timeout: 3000 });
    await page.locator('[data-testid="new-config-key-fa"]').fill('تنظیم تست');
    await page.locator('[data-testid="new-config-key-en"]').fill('Test Setting');
    await page.locator('[data-testid="new-config-key-key"]').fill('ember_glow');
    await page.locator('[data-testid="new-config-key-type"]').selectOption('int');
    await page.locator('[data-testid="create-config-key-submit"]').click();
    await page.locator('[data-testid="config-create-error"]').waitFor({ timeout: 3000 });
    const dupText = await page.locator('[data-testid="config-create-error"]').innerText();
    const dupUiOk = dupText.includes('از قبل') && Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'config_key').length === 4;
    await page.locator('[data-testid="new-config-key-key"]').fill('test_setting');
    await page.locator('[data-testid="create-config-key-submit"]').click();
    await page.waitForFunction(
      () =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'config_key' && n.key === 'test_setting'
        ),
      null,
      { timeout: 5000, polling: 60 }
    );
    const mini = Object.values((await snapshot()).project.nodes).find((n) => n.kind === 'config_key' && n.key === 'test_setting');
    const miniPv = (await snapshot()).configPreview[mini.uuid];
    const createOk =
      mini.nameFa === 'تنظیم تست' &&
      mini.nameEn === 'Test Setting' &&
      mini.valueType === 'int' &&
      mini.defaultValue === '5' &&
      mini.minValue === 1 &&
      mini.maxValue === 20 &&
      mini.side === 'common' &&
      mini.requiresRestart === false &&
      miniPv.rangeLabelFa === 'عدد صحیح 1 تا 20' &&
      miniPv.summary.includes('test_setting|type:int|default:5|range:1..20|side:common|restart:false');
    await fillChange('config-comment-fa', '');
    await fillChange('config-comment-en', '');
    const commentWarnOk =
      (await snapshot()).validation.warnings.some((w) => w.code === 'config.missing_comment' && w.nodeUuid === mini.uuid) &&
      (await page.locator('[data-testid="config-comment-issue"]').innerText()).includes('توضیح تنظیم خالیه');
    await undoOne();
    await undoOne();
    const commentWarnUndoOk = (await snapshot()).validation.warnings.length === 0;
    const beforeDel = await rev();
    await page.locator('[data-testid="config-delete"]').click();
    await waitRev(beforeDel);
    const deletedOk = !(await snapshot()).project.nodes[mini.uuid];
    await undoOne();
    const restoredOk = Boolean((await snapshot()).project.nodes[mini.uuid]);
    await undoOne();
    const createUndoOk = !Object.values((await snapshot()).project.nodes).some((n) => n.key === 'test_setting');
    const createFlowOk = dupUiOk && createOk && commentWarnOk && commentWarnUndoOk && deletedOk && restoredOk && createUndoOk;

    // API Persian rejects.
    const rejects = [];
    const expectReject = async (command, field, mustContain) => {
      const res = await cmd(command);
      const ok =
        !res.ok &&
        res.error?.field === field &&
        (!mustContain || res.error.messageFa.includes(mustContain)) &&
        /[\u0600-\u06FF]/.test(res.error?.messageFa ?? '');
      rejects.push({ cmd: command.cmd, field, ok, gotField: res.error?.field ?? null, msg: res.error?.messageFa ?? null });
      return ok;
    };
    const set = (update) => ({ cmd: 'SetConfigKeyField', uuid: GLOW, update });
    let rejectsOk = true;
    rejectsOk = (await expectReject(set({ field: 'key', value: 'Bad Key' }), 'key', 'کلید تنظیم فقط')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'key', value: 'api_token' }), 'key', 'کلیدهای حساس')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'key', value: 'show_hints' }), 'key', 'دو بار')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'defaultValue', value: 'abc' }), 'defaultValue', 'باید عدد باشه')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'defaultValue', value: '2.5' }), 'defaultValue', 'بین 0 تا 1')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'minValue', value: 5 }), 'minValue', 'نباید از بیشترین')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateConfigKey', key: 'ember_glow', nameFa: 'تکراری', nameEn: 'Dup', valueType: null }, 'key', 'از قبل')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateConfigKey', key: 'password', nameFa: 'بد', nameEn: 'Bad', valueType: 'string' }, 'key', 'کلیدهای حساس')) && rejectsOk;
    rejectsOk = (await expectReject({ cmd: 'CreateConfigKey', key: 'Bad Key', nameFa: 'بد', nameEn: 'Bad', valueType: 'int' }, 'key', 'کلید تنظیم فقط')) && rejectsOk;
    rejectsOk = (await expectReject(set({ field: 'valueType', value: 'bool' }), 'defaultValue', 'true یا false')) && rejectsOk;

    Object.assign(metrics, {
      fixtureOk,
      exportOk,
      exportFilesOk,
      preview3dOk,
      humanCopy,
      previewDomOk,
      switchOk,
      nameFaOk,
      nameFaUndoOk,
      nameEnOk,
      commentOk,
      commentUndoOk,
      defaultOk,
      defaultUndoOk,
      minOk,
      minUndoOk,
      maxOk,
      maxUndoOk,
      sideOk,
      sideUndoOk,
      restartOk,
      restartUndoOk,
      keyOk,
      keyUndoOk,
      typeOk,
      typeUndoOk,
      uiKeyOk,
      uiSecretOk,
      uiDefaultOk,
      uiRangeOk,
      createFlowOk,
      rejectsOk,
      rejects
    });
    const keys = [
      'fixtureOk', 'exportOk', 'exportFilesOk', 'preview3dOk', 'humanCopy', 'previewDomOk', 'switchOk',
      'nameFaOk', 'nameFaUndoOk', 'nameEnOk', 'commentOk', 'commentUndoOk', 'defaultOk', 'defaultUndoOk',
      'minOk', 'minUndoOk', 'maxOk', 'maxUndoOk', 'sideOk', 'sideUndoOk', 'restartOk', 'restartUndoOk',
      'keyOk', 'keyUndoOk', 'typeOk', 'typeUndoOk', 'uiKeyOk', 'uiSecretOk', 'uiDefaultOk', 'uiRangeOk',
      'createFlowOk', 'rejectsOk'
    ];
    metrics.ok = keys.every((k) => metrics[k] === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/config-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
