#!/usr/bin/env node
// Stage 18 gate: bilingual meta editor, fa/en lang table, missing translation
// report + Persian warnings, tooltip color/lore editor, plural helpers.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4396;
const ITEM = '11111111-1111-4111-8111-111111111111';
const ITEM_KEY = 'item.firecraft.ember_shard';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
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
  if (!healthy) throw new Error('devserver did not start: ' + log);
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const cmd = (command) => api('/command', { command, actor: 'user', labels: null });

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_shard');
      window.__blockiaApp.openScreen('language');
    });
    await page.locator('[data-testid="lang-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(300);

    const snap0 = await snapshot();
    const entries = snap0.langReport?.entries ?? [];
    const reportComplete =
      snap0.langReport?.complete === true &&
      entries.some((e) => e.key === ITEM_KEY && e.fa.includes('خرده')) &&
      entries.some((e) => e.key === 'block.firecraft.ember_block' && e.en.includes('Ember')) &&
      entries.some((e) => e.key === 'item.firecraft.ember_shard.tooltip' && e.en.length > 0);
    const text = await page.locator('[data-testid="lang-section"]').innerText();
    const humanCopy =
      text.includes('مشخصات دو‌زبانهٔ مود') &&
      text.includes('ترجمه‌های ناقص') &&
      text.includes('جدول متن‌ها') &&
      text.includes('fa_ir') &&
      text.includes('en_us') &&
      text.includes('رنگ و توضیحات تولتیپ') &&
      text.includes('کمک‌کنندهٔ جمع و تعداد فارسی') &&
      text.includes('همه‌چیز کامله');
    const completePill = await page.locator('[data-testid="lang-complete"]').count();

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });

    // UI meta bilingual description edit + undo.
    let before = await rev();
    await page.locator('[data-testid="lang-meta-desc-fa"]').fill('توضیح فارسی تازه برای مود گرم.');
    await page.locator('[data-testid="lang-save-meta"]').click();
    await waitRev(before);
    const metaAfter = (await snapshot()).project.meta;
    const metaEditOk =
      metaAfter.descriptionFa === 'توضیح فارسی تازه برای مود گرم.' &&
      metaAfter.descriptionEn === 'Ember items and blocks for warming cold nights.';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const metaUndoOk = (await snapshot()).project.meta.descriptionFa.includes('اخگر');

    // Clearing fa name exposes the missing translation in report + validation + UI.
    const cleared = await page.evaluate(async (uuid) => {
      const outcome = await window.__blockiaApp.run({ cmd: 'SetItemField', uuid, update: { field: 'nameFa', value: '' } });
      return { ok: outcome !== null };
    }, ITEM);
    const snapMissing = await snapshot();
    const missingWarning = snapMissing.validation.warnings.some(
      (w) => w.code === 'lang.missing_fa' && w.field === `lang.${ITEM_KEY}` && w.messageFa.includes('فارسی')
    );
    const missingReport =
      snapMissing.langReport.complete === false && snapMissing.langReport.missingFa.includes(ITEM_KEY);
    await page.waitForTimeout(250);
    const missingUiOk =
      (await page.locator('[data-testid="lang-missing-list"]').innerText()).includes(ITEM_KEY) &&
      (await page.locator('[data-testid="lang-missing-count"]').innerText()).includes('۱');
    const missingOk = cleared.ok && missingWarning && missingReport && missingUiOk;

    // Fill the missing fa text as an explicit lang override through the table UI.
    before = await rev();
    await page.locator(`[data-testid="lang-fa-${ITEM_KEY}"]`).fill('خردهٔ اخگر');
    await page.locator(`[data-testid="lang-save-${ITEM_KEY}"]`).click();
    await waitRev(before);
    const snapFilled = await snapshot();
    const fillResolvesMissing =
      snapFilled.langReport.complete === true &&
      !snapFilled.validation.warnings.some((w) => w.code === 'lang.missing_fa') &&
      snapFilled.langReport.entries.find((e) => e.key === ITEM_KEY)?.fa === 'خردهٔ اخگر';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const undoEntry = await snapshot();
    const entryUndoOk =
      undoEntry.langReport.missingFa.includes(ITEM_KEY) &&
      undoEntry.validation.warnings.some((w) => w.code === 'lang.missing_fa');
    const restored = await page.evaluate(async (uuid) => {
      const outcome = await window.__blockiaApp.run({ cmd: 'SetItemField', uuid, update: { field: 'nameFa', value: 'خردهٔ اخگر' } });
      return { ok: outcome !== null };
    }, ITEM);
    const restoreOk = restored.ok && (await snapshot()).langReport.complete === true;

    // Tooltip color + lore editor through commands.
    await page.locator('[data-testid="lang-lore-input"]').fill('خط اول\nخط دوم');
    await page.locator('[data-testid="lang-save-tooltip"]').click();
    await page.waitForTimeout(350);
    const tooltipSnap = await snapshot();
    const tooltipItem = tooltipSnap.project.nodes[ITEM];
    const tooltipOk =
      tooltipItem?.lore?.join('|') === 'خط اول|خط دوم' &&
      typeof tooltipItem?.tooltipColor === 'string' &&
      tooltipItem.tooltipColor.startsWith('#');

    // Persian plural helper endpoint + UI preview.
    const prev = await api('/lang/preview', { word: 'shard', count: 3 });
    await page.locator('[data-testid="lang-plural-word"]').fill('خرده');
    await page.locator('[data-testid="lang-plural-count"]').fill('3');
    await page.locator('[data-testid="lang-plural-btn"]').click();
    await page.waitForTimeout(250);
    const pluralUi = await page.locator('[data-testid="lang-plural-preview"]').innerText();
    const pluralOk =
      prev.faPlural === 'shard\u200cها' &&
      prev.faCount === '۳ shard\u200cها' &&
      prev.enCount === '3 shards' &&
      prev.enPlural === 'shards' &&
      pluralUi.includes('۳ خرده\u200cها') &&
      pluralUi.includes('خرده\u200cها');

    // Transliteration suggestion helper.
    await page.locator('[data-testid="lang-suggest-name"]').fill('Ember Sword');
    await page.locator('[data-testid="lang-suggest-btn"]').click();
    await page.waitForTimeout(300);
    const suggestUi = await page.locator('[data-testid="lang-suggest-result"]').innerText();
    const suggestOk = suggestUi.includes('firecraft:ember_sword') && suggestUi.includes('شناسه');

    // Command validation errors in Persian at exact field.
    const badVersion = await cmd({ cmd: 'SetProjectMeta', update: { field: 'version', value: 'v1' } });
    const emptyLicense = await cmd({ cmd: 'SetProjectMeta', update: { field: 'license', value: ' ' } });
    const rejectsOk =
      !badVersion.ok && badVersion.error?.field === 'version' && badVersion.error.messageFa.includes('1.0.0') &&
      !emptyLicense.ok && emptyLicense.error?.field === 'license' && emptyLicense.error.messageFa.includes('مجوز');

    const metrics = {
      ok:
        reportComplete && humanCopy && completePill === 1 && metaEditOk && metaUndoOk && missingOk &&
        fillResolvesMissing && entryUndoOk && restoreOk && tooltipOk && pluralOk && suggestOk && rejectsOk,
      reportComplete,
      humanCopy,
      completePill,
      metaEditOk,
      metaUndoOk,
      missingOk,
      fillResolvesMissing,
      entryUndoOk,
      restoreOk,
      tooltipOk,
      pluralOk,
      suggestOk,
      rejectsOk
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/language-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    await browser.close();
    server.kill('SIGKILL');
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
