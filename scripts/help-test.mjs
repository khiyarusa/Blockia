#!/usr/bin/env node
// Stage 53 gate: offline help works with no network, searchable Persian topics,
// topic accordion, shortcuts link, no failed/attempted network requests.
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4503;

async function main() {
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 80; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + log);
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); localStorage.setItem('blockia.onboarded', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await context.setOffline(true);
    const failedRequests = [];
    page.on('requestfailed', (req) => failedRequests.push(req.url()));
    await page.locator('[data-testid="open-help"]').click();
    await page.locator('[data-testid="help-section"]').waitFor({ timeout: 6000 });
    const sectionText = await page.locator('[data-testid="help-section"]').innerText();
    const topicCount = await page.locator('[data-testid^="help-topic-"]').count();
    const offlineNote = await page.locator('[data-testid="help-offline-note"]').innerText();
    await page.locator('[data-testid="help-search"]').fill('خروجی');
    await page.waitForTimeout(200);
    const filteredCount = await page.locator('[data-testid^="help-topic-"]').count();
    const exportTopic = await page.locator('[data-testid="help-topic-export"]').innerText();
    await page.locator('[data-testid="help-search"]').fill('واژهٔ ناموجودxyz');
    await page.waitForTimeout(200);
    const emptyShown = await page.locator('[data-testid="help-empty"]').innerText();
    await page.locator('[data-testid="help-search"]').fill('');
    await page.waitForTimeout(200);
    const startTopic = page.locator('[data-testid="help-topic-start"]');
    const expandedBefore = await startTopic.locator('.topic-head').getAttribute('aria-expanded');
    const topicCountAfter = await page.locator('[data-testid^="help-topic-"]').count();
    await page.locator('[data-testid="help-shortcuts"]').click();
    await page.locator('[data-testid="shortcuts-panel"]').waitFor({ timeout: 4000 });
    const shortcutsOk = (await page.locator('[data-testid="shortcuts-panel"]').innerText()).includes('میانبرهای صفحه‌کلید');
    const helpOk =
      sectionText.includes('راهنمای داخل برنامه') &&
      topicCount >= 8 && topicCount === topicCountAfter && expandedBefore === 'true' &&
      offlineNote.includes('آفلاین') &&
      filteredCount >= 1 && filteredCount < topicCount &&
      exportTopic.includes('خروجی مود') && exportTopic.includes('تست سرور') &&
      emptyShown.includes('موضوعی پیدا نشد') &&
      failedRequests.length === 0 && shortcutsOk;
    Object.assign(metrics, { helpOk, topicCount, filteredCount, failedRequests, shortcutsOk });
    metrics.ok = helpOk;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/help-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
