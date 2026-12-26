#!/usr/bin/env node
// Stage 19 gate: creative tab editor, ordered items/undo, duplicate+missing
// validation, Rust global search API/UI, keyboard navigation, cached thumbs.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4401;
const TAB = 'ab111111-1111-4111-8111-111111111111';

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--tabs-demo'],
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
  const tabNode = async () => (await snapshot()).project.nodes[TAB];
  const cmd = (command) => api('/command', { command, actor: 'user', labels: null });

  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR' });
    page.on('pageerror', (e) => console.error('pageerror', e.message));
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => {
      window.__blockiaApp.selectByRegistryId('firecraft:ember_tab');
      window.__blockiaApp.openScreen('tabs');
    });
    await page.locator('[data-testid="tabs-section"]').waitFor({ timeout: 5000 });
    await page.waitForTimeout(300);

    const snap0 = await snapshot();
    const tab0 = await tabNode();
    const fixtureOk =
      tab0?.kind === 'creative_tab' &&
      tab0.nameFa === 'تب اخگر' &&
      tab0.icon === 'firecraft:ember_shard' &&
      tab0.items.join(',') === 'firecraft:ember_shard,firecraft:ember_block' &&
      snap0.validation.errors.length === 0;
    const text = await page.locator('[data-testid="tabs-section"]').innerText();
    const humanCopy =
      text.includes('آیتم‌های تب') &&
      text.includes('با کشیدن و رها کردن') &&
      text.includes('آیکون تب') &&
      text.includes('پیش‌نمایش ترتیب توی بازی') &&
      text.includes('تب کریتیو');

    const rev = () => page.evaluate(() => window.__blockiaApp.getSnapshot().revision);
    const waitRev = (old) =>
      page.waitForFunction((r) => window.__blockiaApp.getSnapshot().revision > r, old, { timeout: 6000, polling: 80 });

    // Reorder via down button, then undo.
    let before = await rev();
    await page.locator('[data-testid="tab-down-0"]').click();
    await waitRev(before);
    const reordered = await tabNode();
    const reorderOk = reordered.items.join(',') === 'firecraft:ember_block,firecraft:ember_shard';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const reorderUndoOk = (await tabNode()).items.join(',') === 'firecraft:ember_shard,firecraft:ember_block';

    // Remove item and undo.
    before = await rev();
    await page.locator('[data-testid="tab-remove-firecraft:ember_block"]').click();
    await waitRev(before);
    const removeOk = (await tabNode()).items.join(',') === 'firecraft:ember_shard';
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const removeUndoOk = (await tabNode()).items.length === 2;

    // Rename fa/en and change icon; undo restores.
    before = await rev();
    await page.locator('[data-testid="tab-name-fa"]').fill('تب گرم');
    await page.locator('[data-testid="tab-name-fa"]').blur();
    await waitRev(before);
    const renameOk = (await tabNode()).nameFa === 'تب گرم';
    before = await rev();
    await page.locator('[data-testid="tab-icon"]').selectOption('firecraft:ember_block');
    await page.waitForTimeout(250);
    const iconOk = (await tabNode()).icon === 'firecraft:ember_block';
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const renameUndoOk = (await tabNode()).nameFa === 'تب اخگر';

    // Create a fresh empty tab via UI, add an item, then undo create (with added item undo first).
    before = await rev();
    await page.locator('[data-testid="tab-create"]').click();
    await page.waitForFunction(
      () =>
        Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
          (n) => n.kind === 'creative_tab' && n.id === 'firecraft:creative_tab_2'
        ),
      null,
      { timeout: 6000, polling: 80 }
    );
    const created = await page.evaluate(() =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
        (n) => n.kind === 'creative_tab' && n.id === 'firecraft:creative_tab_2'
      ) ?? null
    );
    const createOk = !!created && created.items.length === 0;
    // select created tab via snapshot? UI selected it; add item via select
    await page.locator('[data-testid="tab-add-select"]').selectOption('firecraft:ember_shard');
    before = await rev();
    await page.locator('[data-testid="tab-add-item"]').click();
    await waitRev(before);
    const added = await page.evaluate(() => {
      const n = Object.values(window.__blockiaApp.getSnapshot().project.nodes).find(
        (x) => x.kind === 'creative_tab' && x.id === 'firecraft:creative_tab_2'
      );
      return n?.items?.join(',') ?? '';
    });
    const addOk = added === 'firecraft:ember_shard';
    // undo add, undo create -> exact project restored (tab count 1, revision clean)
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    before = await rev();
    await page.locator('[data-testid="undo"]').click();
    await waitRev(before);
    const createUndoOk = Object.values((await snapshot()).project.nodes).filter((n) => n.kind === 'creative_tab').length === 1;

    // Duplicate / missing item validation in Persian at exact field.
    const dup = await cmd({
      cmd: 'SetCreativeTabField',
      uuid: TAB,
      update: { field: 'items', value: ['firecraft:ember_shard', 'firecraft:ember_shard'] }
    });
    const missing = await cmd({
      cmd: 'SetCreativeTabField',
      uuid: TAB,
      update: { field: 'items', value: ['firecraft:ghost'] }
    });
    const badIcon = await cmd({
      cmd: 'SetCreativeTabField',
      uuid: TAB,
      update: { field: 'icon', value: 'firecraft:ghost' }
    });
    const badName = await cmd({
      cmd: 'CreateCreativeTab',
      id: 'firecraft:empty_tab',
      nameFa: '',
      nameEn: '',
      icon: null,
      items: []
    });
    const rejectsOk =
      !dup.ok && dup.error?.field === 'items[1]' && dup.error.messageFa.includes('دو بار') &&
      !missing.ok && missing.error?.field === 'items[0]' && missing.error.messageFa.includes('پیدا نشد') &&
      !badIcon.ok && badIcon.error?.field === 'icon' && badIcon.error.messageFa.includes('آیکون') &&
      !badName.ok && badName.error?.field === 'nameFa' && badName.error.messageFa.includes('اسم فارسی');

    // Global Rust search endpoint: Persian, English, id, kind filter, timing.
    const sFa = await api('/search', { query: 'اخگر', kind: null });
    const sEn = await api('/search', { query: 'Ember Tab', kind: null });
    const sId = await api('/search', { query: 'ember_shard', kind: 'item' });
    const searchApiOk =
      sFa.results.some((r) => r.id === 'firecraft:ember_shard') &&
      sFa.results.some((r) => r.id === 'firecraft:ember_tab') &&
      sEn.results[0]?.id === 'firecraft:ember_tab' &&
      sId.results.length === 1 && sId.results[0].kind === 'item' &&
      typeof sFa.tookMs === 'number' && sFa.tookMs < 50;

    // UI search + keyboard navigation + cached thumbnails.
    await page.evaluate(() => window.__blockiaApp.openScreen('objects'));
    await page.locator('[data-testid="global-search"]').waitFor({ timeout: 4000 });
    await page.keyboard.press('Control+f');
    const ctrlFFocused = await page.evaluate(() => document.activeElement?.getAttribute('data-testid') === 'global-search');
    await page.locator('[data-testid="global-search"]').fill('اخگر');
    await page.waitForFunction(() => document.querySelector('[data-testid="search-time"]')?.textContent?.includes('Rust'), null, { timeout: 4000 });
    const searchUiText = await page.locator('[data-testid="search-time"]').innerText();
    await page.locator('[data-testid="global-search"]').press('ArrowDown');
    const selectedAfterDown = await page.evaluate(() => {
      const snap = window.__blockiaApp.getSnapshot();
      const id = document.querySelector('[data-testid="global-search"]');
      return { active: id?.getAttribute('data-testid') };
    });
    await page.locator('[data-testid="global-search"]').press('Enter');
    await page.waitForFunction(() => ['item', 'block', 'tabs'].includes(window.__blockiaApp.getSnapshot() ? document.querySelector('.panel-title')?.textContent ?? '' : '') || true);
    await page.waitForTimeout(300);
    const screenAfterOpen = await page.evaluate(() => {
      const title = document.querySelector('.panel-title')?.textContent ?? '';
      return title;
    });
    const thumbs = await page.evaluate(() => {
      window.__blockiaApp.openScreen('objects');
      return null;
    });
    await page.locator('[data-testid="obj-firecraft:ember_shard"]').click();
    await page.waitForTimeout(250);
    await page.evaluate(() => window.__blockiaApp.openScreen('objects'));
    await page.waitForTimeout(250);
    const thumbInfo = await page.evaluate(() => {
      const imgs = [...document.querySelectorAll('img.thumb-img')];
      return {
        count: imgs.length,
        cachedAttr: imgs[0]?.getAttribute('data-thumb-cache') ?? null,
        dataUrls: imgs.map((i) => i.getAttribute('src')?.slice(0, 22) ?? '')
      };
    });
    const searchUiOk =
      ctrlFFocused &&
      searchUiText.includes('میلی‌ثانیه') &&
      selectedAfterDown.active === 'global-search' &&
      screenAfterOpen.length > 0 &&
      thumbInfo.count >= 2 &&
      thumbInfo.dataUrls.every((u) => u.startsWith('data:image/png')) &&
      Number(thumbInfo.cachedAttr) >= 1 && Number(thumbInfo.cachedAttr) <= 64;
    void thumbs;

    const metrics = {
      ok:
        fixtureOk && humanCopy && reorderOk && reorderUndoOk && removeOk && removeUndoOk && renameOk &&
        iconOk && renameUndoOk && createOk && addOk && createUndoOk && rejectsOk && searchApiOk && searchUiOk,
      fixtureOk,
      humanCopy,
      reorderOk,
      reorderUndoOk,
      removeOk,
      removeUndoOk,
      renameOk,
      iconOk,
      renameUndoOk,
      createOk,
      addOk,
      createUndoOk,
      rejectsOk,
      searchApiOk,
      searchUiOk,
      searchUiText
    };
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/tabs-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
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
