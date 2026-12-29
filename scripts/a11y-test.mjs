#!/usr/bin/env node
// Stage 52 gate: contrast audit, focus/keyboard accessibility, command palette
// keyboard navigation, keyboard-only slice flow (create item -> undo -> export
// sources), shortcuts panel, and English UI layout law (LTR, no overflow,
// no vertical text, canvas >= 90%).
import { spawn } from 'node:child_process';
import { readFileSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4500;
const projectDir = '/tmp/blockia-a11y-test-project';

function luminance(hex) {
  const c = hex.replace('#', '');
  const a = [0, 2, 4]
    .map((i) => parseInt(c.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)));
  return 0.2126 * a[0] + 0.7152 * a[1] + 0.0722 * a[2];
}
function ratio(a, b) {
  const x = luminance(a);
  const y = luminance(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

async function pressTabTo(page, testid, max = 180) {
  for (let i = 0; i < max; i += 1) {
    await page.keyboard.press('Tab');
    const active = await page.evaluate(() => document.activeElement?.getAttribute('data-testid') ?? null);
    if (active === testid) return true;
  }
  return false;
}

async function main() {
  rmSync(projectDir, { recursive: true, force: true });
  const css = readFileSync(resolve(root, 'frontend/src/app.css'), 'utf8');
  const vars = Object.fromEntries([...css.matchAll(/--([a-z0-9-]+):\s*(#[0-9a-fA-F]{6});/g)].map((m) => [m[1], m[2]]));
  const bg = vars['bg-0'];
  const pairs = [
    ['text', 'text'],
    ['text-soft', 'text-soft'],
    ['muted', 'muted'],
    ['faint', 'faint'],
    ['accent', 'accent'],
    ['ok', 'ok'],
    ['warn', 'warn'],
    ['danger', 'danger'],
    ['info', 'info']
  ];
  const contrastRows = pairs.map(([key, name]) => ({
    pair: `${name} on bg-0`,
    fg: vars[key],
    bg,
    ratio: Number(ratio(vars[key], bg).toFixed(2))
  }));
  contrastRows.push({
    pair: 'accent-ink on accent',
    fg: vars['accent-ink'],
    bg: vars['accent'],
    ratio: Number(ratio(vars['accent-ink'], vars['accent']).toFixed(2))
  });
  const contrastOk = contrastRows.every((r) => r.ratio >= 4.5) && vars['faint'] !== '#647286';

  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--project-dir', projectDir],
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
  const snapshot = () => fetch(`http://127.0.0.1:${port}/api/snapshot`).then((r) => r.json());
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });

    // Accessibility semantics + focus ring.
    const a11yDom = await page.evaluate(() => {
      const skip = document.querySelector('.skip-link');
      const nav = document.querySelector('nav.rail');
      const activeRail = document.querySelector('.rail-btn[aria-current="page"]');
      const firstRail = document.querySelector('.rail-btn');
      const toast = document.querySelector('.toast');
      const style = getComputedStyle(document.body);
      return {
        skip: Boolean(skip),
        navLabel: nav?.getAttribute('aria-label') ?? '',
        activeCurrent: Boolean(activeRail),
        railLabel: firstRail?.getAttribute('aria-label') ?? '',
        htmlLang: document.documentElement.lang,
        htmlDir: document.documentElement.dir,
        dirInherit: style.direction,
        toastRole: toast?.getAttribute('role') ?? null
      };
    });
    const a11yOk =
      a11yDom.skip && a11yDom.navLabel.length > 2 && a11yDom.activeCurrent &&
      a11yDom.railLabel.length > 2 && a11yDom.htmlLang === 'fa' && a11yDom.htmlDir === 'rtl';

    // Palette keyboard navigation (open/filter/arrows/Enter) and shortcuts panel.
    await page.keyboard.press('Control+k');
    await page.locator('[data-testid="palette-input"]').waitFor({ timeout: 4000 });
    const paletteFocused = await page.evaluate(() => document.activeElement?.getAttribute('data-testid') === 'palette-input');
    await page.keyboard.press('ArrowDown');
    const optionIndex = await page.evaluate(() =>
      [...document.querySelectorAll('[data-testid^="palette-option-"]')].findIndex((el) => el.getAttribute('aria-selected') === 'true')
    );
    await page.keyboard.press('Escape');
    const paletteClosed = await page.evaluate(() => !document.querySelector('[data-testid="palette-input"]'));

    // Keyboard-only slice flow: palette -> new item -> fill -> create -> undo -> export sources.
    await page.keyboard.press('Control+k');
    await page.waitForFunction(() => document.activeElement?.getAttribute('data-testid') === 'palette-input', null, { timeout: 4000 });
    await page.keyboard.insertText('ساخت آیتم');
    await page.waitForTimeout(200);
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => document.querySelector('.panel-title')?.textContent?.includes('ساخت آیتم'), null, { timeout: 6000 });
    const focusedNewItem = await pressTabTo(page, 'new-item');
    const flowDebug = { focusedNewItem };
    if (focusedNewItem) {
      await page.keyboard.press('Enter');
      await page.locator('[data-testid="item-create-card"]').waitFor({ timeout: 4000 });
      await pressTabTo(page, 'new-item-fa');
      await page.keyboard.insertText('آیتم کیبورد');
      await pressTabTo(page, 'new-item-en');
      await page.keyboard.insertText('Keyboard Item');
      await pressTabTo(page, 'new-item-id');
      await page.keyboard.press('Control+a');
      await page.keyboard.insertText('firecraft:keyboard_item');
      await pressTabTo(page, 'create-item-submit');
      await page.keyboard.press('Enter');
      let created = false;
      for (let i = 0; i < 40; i += 1) {
        const snap = await snapshot();
        created = Object.values(snap.project.nodes).some((n) => n.id === 'firecraft:keyboard_item');
        if (created) break;
        await sleep(120);
      }
      flowDebug.created = created;
      let undone = false;
      for (let attempt = 0; attempt < 3 && !undone; attempt += 1) {
        await page.keyboard.press('Control+z');
        for (let i = 0; i < 25; i += 1) {
          const snap = await snapshot();
          undone = !Object.values(snap.project.nodes).some((n) => n.id === 'firecraft:keyboard_item');
          if (undone) break;
          await sleep(100);
        }
      }
      flowDebug.undone = undone;
      await page.keyboard.press('Control+e');
      await page.locator('[data-testid="export-preview-card"]').waitFor({ timeout: 6000 });
      await page.waitForTimeout(600);
      const focusedSources = await pressTabTo(page, 'export-sources');
      flowDebug.focusedSources = focusedSources;
      if (focusedSources) {
        await page.keyboard.press('Enter');
        let exported = false;
        for (let i = 0; i < 60; i += 1) {
          const snap = await snapshot();
          exported = Boolean(snap.export?.lastExportDir) && snap.export?.buildStatus !== 'building';
          if (exported) break;
          await sleep(150);
        }
        flowDebug.exported = exported;
        var keyboardFlowOk = Boolean(created && undone && exported && focusedSources);
      } else {
        flowDebug.exported = false;
        var keyboardFlowOk = false;
      }
      const focusRing = await page.evaluate(() => {
        const sheet = [...document.styleSheets].flatMap((s) => {
          try { return [...s.cssRules].map((r) => r.cssText); } catch { return []; }
        });
        return sheet.some((rule) => rule.includes(':focus-visible') && rule.includes('outline'));
      });
      metrics.focusRingOk = focusRing;
      metrics.flowDebug = flowDebug;
    } else {
      var keyboardFlowOk = false;
      metrics.focusRingOk = false;
    }

    // Shortcuts panel render.
    await page.evaluate(() => window.__blockiaApp.openScreen('shortcuts'));
    await page.locator('[data-testid="shortcuts-panel"]').waitFor({ timeout: 4000 });
    const shortcutsText = await page.locator('[data-testid="shortcuts-panel"]').innerText();
    const shortcutsOk = shortcutsText.includes('میانبرهای صفحه‌کلید') && shortcutsText.includes('Ctrl + K') && shortcutsText.includes('Ctrl + Z');
    await context.close();

    // English UI layout law: LTR, translated shell/objects/export, no overflow, canvas >= 90%.
    const enContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'en-US', reducedMotion: 'reduce' });
    const enPage = await enContext.newPage();
    await enPage.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); localStorage.setItem('blockia.locale', 'en'); });
    await enPage.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await enPage.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await enPage.waitForTimeout(400);
    const enLayout = await enPage.evaluate(() => {
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      const stage = document.querySelector('.preview-stage');
      const rect = stage?.getBoundingClientRect();
      const canvasShare = rect ? (rect.width * rect.height) / (vw * vh) : 0;
      const vertical = [];
      const overflow = [];
      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      let node;
      while ((node = walker.nextNode())) {
        const text = (node.textContent || '').trim();
        if (text.length < 4) continue;
        const parent = node.parentElement;
        if (!parent) continue;
        const style = getComputedStyle(parent);
        if (style.display === 'none' || style.visibility === 'hidden' || style.opacity === '0') continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        const box = range.getBoundingClientRect();
        if (box.width > 0 && box.height > box.width * 1.8 && box.width < 22) vertical.push(text.slice(0, 30));
        if (box.width > 0 && box.right > vw + 2) overflow.push(text.slice(0, 30));
      }
      const bodyText = document.body.innerText;
      return {
        lang: document.documentElement.lang,
        dir: document.documentElement.dir,
        shellDir: document.querySelector('.shell')?.getAttribute('dir') ?? '',
        title: document.title,
        canvasShare: Number(canvasShare.toFixed(4)),
        vertical,
        overflow,
        fontLoaded: document.fonts.check('13px Vazirmatn'),
        hasObjects: bodyText.includes('Objects'),
        hasCreator: bodyText.includes('Built by Amin'),
        hasPersianCreator: bodyText.includes('ساختهٔ امین'),
        bodyText
      };
    });
    await enPage.evaluate(() => window.__blockiaApp.openScreen('export'));
    await enPage.waitForTimeout(500);
    const enExport = await enPage.evaluate(() => document.body.innerText);
    const enOk =
      enLayout.lang === 'en' && enLayout.dir === 'ltr' && enLayout.shellDir === 'ltr' &&
      enLayout.title === 'Blockia' && enLayout.canvasShare >= 0.9 &&
      enLayout.vertical.length === 0 && enLayout.overflow.length === 0 &&
      enLayout.fontLoaded && enLayout.hasObjects && enLayout.hasCreator &&
      enExport.includes('Mod export') && enExport.includes('Change summary') &&
      enExport.includes('Real server test');
    await enContext.close();

    Object.assign(metrics, {
      contrastOk, a11yOk, paletteOk: paletteFocused && optionIndex === 1 && paletteClosed,
      keyboardFlowOk: Boolean(keyboardFlowOk), shortcutsOk, enOk, enLayout: { ...enLayout, bodyText: undefined },
      contrastRows
    });
    metrics.ok = Object.entries(metrics)
      .filter(([k]) => !['ok', 'contrastRows', 'enLayout', 'focusRingOk', 'flowDebug'].includes(k))
      .every(([, v]) => v === true) && metrics.focusRingOk === true;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/a11y-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
