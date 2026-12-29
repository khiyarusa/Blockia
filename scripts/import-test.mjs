#!/usr/bin/env node
// Stage 42 gate: golden datapack analyzes to editable IR plan, applies via
// Command Bus with undo, malicious zips rejected, Java + Mojang assets reported.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4481;
const b64 = (p) => `data:application/zip;base64,${readFileSync(p).toString('base64')}`.replace(/^data:application\/zip;base64,/, '');
async function main() {
  rmSync('/tmp/blockia-import-project', { recursive: true, force: true });
  const server = spawn(resolve(root, 'target/debug/blockia-devserver'), ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--import-demo', '--project-dir', '/tmp/blockia-import-project'], { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] });
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 60; i += 1) { try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {} await sleep(100); }
  if (!healthy) throw new Error('devserver did not start: ' + log);
  const api = (path, body) => fetch(`http://127.0.0.1:${port}/api${path}`, { method: body ? 'POST' : 'GET', headers: body ? { 'Content-Type': 'application/json' } : undefined, body: body ? JSON.stringify(body) : undefined }).then((r) => r.json());
  const snap = () => api('/snapshot');
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const demo = await snap();
    const demoPlan = demo.importReport?.plan;
    const demoOk = Boolean(demoPlan && demoPlan.items.length === 3 && demoPlan.recipes.length === 1 && demoPlan.tags.length === 1 && demoPlan.lang.length === 3);
    const analyzed = await api('/import/analyze', { fileName: 'sample-datapack.zip', dataBase64: b64(resolve(root, 'fixtures/sample-datapack.zip')) });
    const plan = analyzed.report?.plan;
    const goldenOk = analyzed.ok === true && Boolean(plan) && plan.sourceKind === 'datapack' && plan.recipes.length === 1 && plan.recipes[0].id === 'firecraft:ember_bar' && plan.items.map((i) => i.id).sort().join(',') === 'firecraft:ash,firecraft:ember_bar,firecraft:ember_dust' && plan.tags[0].id === 'firecraft:embers' && plan.tags[0].members.length === 2 && plan.lang.some((l) => l.key === 'item.firecraft.ember_dust' && l.fa === 'گرد اخگر' && l.en === 'Ember Dust');
    const javaReported = plan && plan.unmapped.some((u) => u.path.endsWith('UnmappedThing.java') && u.reasonFa.includes('جاوا'));
    const mojangGuard = plan && plan.unmapped.some((u) => u.path.startsWith('assets/minecraft/') && u.reasonFa.includes('ماینکرفت'));
    const provenanceOk = plan && plan.provenance.includes('sample-datapack.zip') && plan.provenance.includes('ماینکرفت');
    const apply = await api('/command', { command: { cmd: 'ImportDatapack', plan }, actor: 'user', labels: null });
    const snapApplied = apply.snapshot ?? (await snap());
    if (!apply.ok) throw new Error('import apply failed: ' + JSON.stringify(apply.error));
    const nodes = Object.values(snapApplied.project.nodes);
    const itemIds = nodes.filter((n) => n.kind === 'item').map((n) => n.id);
    const recipe = nodes.find((n) => n.kind === 'recipe' && n.id === 'firecraft:ember_bar');
    const tag = nodes.find((n) => n.kind === 'tag_set' && n.id === 'firecraft:embers');
    const langEntry = nodes.find((n) => n.kind === 'lang_entry' && n.key === 'item.firecraft.ember_dust');
    const appliedOk = apply.ok === true && itemIds.includes('firecraft:ember_dust') && itemIds.includes('firecraft:ash') && itemIds.includes('firecraft:ember_bar') && Boolean(recipe) && recipe.grid.filter(Boolean).length === 4 && Boolean(tag) && tag.members.join(',') === 'firecraft:ash,firecraft:ember_dust' && Boolean(langEntry) && langEntry.fa === 'گرد اخگر' && langEntry.en === 'Ember Dust';
    const undo = await api('/undo', {});
    const snapUndo = undo.snapshot ?? (await snap());
    const undoOk = Object.values(snapUndo.project.nodes).every((n) => !(n.kind === 'item' && n.id === 'firecraft:ember_dust') && !(n.kind === 'recipe' && n.id === 'firecraft:ember_bar') && !(n.kind === 'tag_set' && n.id === 'firecraft:embers'));
    const slip = await api('/import/analyze', { fileName: 'malicious-slip.zip', dataBase64: b64(resolve(root, 'fixtures/malicious-slip.zip')) });
    const abs = await api('/import/analyze', { fileName: 'malicious-abs.zip', dataBase64: b64(resolve(root, 'fixtures/malicious-abs.zip')) });
    const maliciousOk = slip.ok === false && slip.report?.ok === false && slip.messageFa.includes('ناامن') && abs.ok === false && abs.messageFa.includes('ناامن');
    // UI report panel checks with the golden report loaded again.
    await api('/import/analyze', { fileName: 'sample-datapack.zip', dataBase64: b64(resolve(root, 'fixtures/sample-datapack.zip')) });
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('imports'));
    await page.locator('[data-testid="import-section"]').waitFor({ timeout: 5000 });
    const text = await page.locator('[data-testid="import-section"]').innerText();
    const reportText = await page.locator('[data-testid="import-report"]').innerText();
    const unmappedText = await page.locator('[data-testid="import-unmapped-list"]').innerText();
    const uiOk = text.includes('ورود آرشیو') && reportText.includes('گزارش ورود') && reportText.includes('sample-datapack.zip') && unmappedText.includes('UnmappedThing.java') && unmappedText.includes('ماینکرفت');
    Object.assign(metrics, { goldenOk, demoOk, appliedOk, undoOk, maliciousOk, javaReported, mojangGuard, provenanceOk, uiOk, planCounts: plan ? { items: plan.items.length, recipes: plan.recipes.length, tags: plan.tags.length, lang: plan.lang.length, unmapped: plan.unmapped.length } : null });
    metrics.ok = metrics.goldenOk && metrics.demoOk && metrics.appliedOk && metrics.undoOk && metrics.maliciousOk && metrics.javaReported && metrics.mojangGuard && metrics.provenanceOk && metrics.uiOk;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/import-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally { await browser.close(); server.kill(); }
}
main().catch((e) => { console.error(e); process.exit(1); });
