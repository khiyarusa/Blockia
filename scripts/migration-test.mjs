#!/usr/bin/env node
// Stage 48 gate: old-pin project migration wizard — Persian breaking changes,
// backup before migrate, command-bus retarget + inverse/undo, restore backup,
// export pins updated to locked target, UI apply/restore flow.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4493;
const exportDir = '/tmp/blockia-migration-export';
const projectDir = '/tmp/blockia-migration-test-project';
const oldPins = {
  loader: '0.16.0',
  minecraft: '1.21.4',
  fabricApi: '0.119.0+1.21.4',
  loom: '1.7-SNAPSHOT',
  gradle: '8.10',
  java: 21
};
const currentPins = {
  loader: '0.20.1',
  minecraft: '26.4.1',
  fabricApi: '0.170.1+26.4.1',
  loom: '1.20.2',
  gradle: '9.9.4',
  java: 25
};
const samePins = (a, b) => Boolean(a && b) && ['loader','minecraft','fabricApi','loom','gradle','java'].every((k) => a[k] === b[k]);

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--migration-demo', '--project-dir', projectDir],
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
  const api = (path, body) =>
    fetch(`http://127.0.0.1:${port}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const command = (cmd) => api('/command', { command: cmd, actor: 'user', labels: null });
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  const metrics = { ok: false };
  try {
    const snap0 = await snapshot();
    const plan0 = snap0.migrationPlan;
    const planOk =
      plan0.needsRetarget === true && plan0.needsSchemaMigration === false &&
      plan0.schemaVersion === 1 && plan0.targetSchemaVersion === 1 &&
      plan0.backupRequired === true && plan0.canApply === true &&
      plan0.backupFileName === 'migration-backup.json' &&
      samePins(plan0.from, oldPins) && samePins(plan0.to, currentPins) &&
      plan0.presentKindCount >= 4 &&
      plan0.breakingChanges.length >= 3 &&
      plan0.breakingChanges.every((c) => c.severity === 'breaking' && c.titleFa.length > 5 && c.detailFa.includes('26.4.1') || c.detailFa.includes('26.4.1') || c.detailFa.includes('Gradle') || c.detailFa.includes('اسکیمای')) &&
      plan0.breakingChanges.some((c) => c.id === 'migration.data_schema') &&
      plan0.summaryFa.includes('پشتیبان') && samePins(snap0.project.meta.target, oldPins);

    const rejectPins = await command({
      cmd: 'RetargetProject',
      pins: { ...currentPins, minecraft: '1.20.1', java: 17 }
    });
    const rejectOk =
      rejectPins.ok === false &&
      rejectPins.error?.messageFa?.includes('26.4.1') &&
      (rejectPins.error?.field ?? '').startsWith('target.');
    const noBackup = await api('/migration/apply', { backup: false });
    const snapNoBackup = await snapshot();
    const noBackupOk =
      noBackup.ok === false && noBackup.messageFa.includes('پشتیبان') &&
      samePins(snapNoBackup.project.meta.target, oldPins);

    const applied = await api('/migration/apply', { backup: true });
    const snapApplied = await snapshot();
    const backupFile = resolve(projectDir, 'migration-backup.json');
    let backupOldPinsOk = false;
    if (existsSync(backupFile)) {
      const backup = JSON.parse(readFileSync(backupFile, 'utf8'));
      backupOldPinsOk = samePins(backup.meta.target, oldPins) && backup.meta.modId === 'firecraft';
    }
    const applyOk =
      applied.ok === true && applied.messageFa.includes('پشتیبان') &&
      applied.backupPath === backupFile && backupOldPinsOk &&
      samePins(snapApplied.project.meta.target, currentPins) &&
      snapApplied.migrationPlan.canApply === false &&
      snapApplied.migrationPlan.needsRetarget === false &&
      snapApplied.history.length >= 1 &&
      snapApplied.history[snapApplied.history.length - 1].actor === 'migration' &&
      snapApplied.history[snapApplied.history.length - 1].labelFa.includes('مهاجرت');

    // Undo command-bus retarget makes the old pins come back too.
    const undo = await api('/undo', {});
    const snapUndo = await snapshot();
    const undoOk = undo.ok === true && samePins(snapUndo.project.meta.target, oldPins);
    // Restore from the backup file also restores the old project.
    const restored = await api('/migration/restore', {});
    const snapRestored = await snapshot();
    const restoreOk =
      restored.ok === true && restored.messageFa.includes('پشتیبان') &&
      restored.backupPath === backupFile && samePins(snapRestored.project.meta.target, oldPins) &&
      snapRestored.migrationPlan.needsRetarget === true;

    // Migrate again and verify exported project pins/file schema.
    const applied2 = await api('/migration/apply', {});
    const exp = await api('/export', { dir: exportDir, build: false, confirmOverwrite: true, loader: 'fabric' });
    const text = (p) => readFileSync(resolve(exportDir, p), 'utf8');
    let exportOk = false;
    if (exp.ok === true) {
      const props = text('gradle.properties');
      const fmj = JSON.parse(text('src/main/resources/fabric.mod.json'));
      const build = text('build.gradle');
      exportOk =
        props.includes('minecraft_version=26.4.1') &&
        props.includes('loader_version=0.20.1') &&
        props.includes('loom_version=1.20.2') &&
        props.includes('gradle-9.9.4') === false &&
        build.includes('${loom_version}') &&
        fmj.depends.minecraft === '~26.4.1' &&
        fmj.depends.fabricloader === '>=0.20.1' &&
        fmj.depends.java === '>=25';
    }

    // UI: old project shows plan, apply button works, restore brings old pins back.
    await api('/migration/restore', {});
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('migration'));
    await page.locator('[data-testid="migration-section"]').waitFor({ timeout: 6000 });
    const sectionText = await page.locator('[data-testid="migration-section"]').innerText();
    const changesCount = await page.locator('[data-testid^="migration-change-"]').count();
    const pinText = await page.locator('[data-testid="migration-pin-minecraft"]').innerText();
    const backupNote = await page.locator('[data-testid="migration-backup-note"]').innerText();
    const applyBtn = page.locator('[data-testid="migration-apply"]');
    const applyEnabled = !(await applyBtn.isDisabled());
    await applyBtn.click();
    await page.waitForFunction(() => document.querySelector('[data-testid="migration-message"]')?.textContent?.includes('پشتیبان'), null, { timeout: 8000 });
    const pinnedAfter = await page.evaluate(() => window.__blockiaApp.getSnapshot().project.meta.target.minecraft);
    const messageAfter = await page.locator('[data-testid="migration-message"]').innerText();
    const backupPathText = await page.locator('[data-testid="migration-backup-path"]').innerText();
    await page.locator('[data-testid="migration-restore"]').click();
    await page.waitForFunction(() => window.__blockiaApp.getSnapshot().project.meta.target.minecraft === '1.21.4', null, { timeout: 8000 });
    const restoredUi = await page.evaluate(() => window.__blockiaApp.getSnapshot().project.meta.target.minecraft);
    await page.locator('[data-testid="migration-apply"]').click();
    await page.waitForFunction(() => window.__blockiaApp.getSnapshot().project.meta.target.minecraft === '26.4.1', null, { timeout: 8000 });
    const uiOk =
      sectionText.includes('مهاجرت نسخه و هدف خروجی') &&
      sectionText.includes('هدف قدیمیه — مهاجرت لازمه') &&
      sectionText.includes('شکستن سازگاری') &&
      changesCount >= 3 && pinText.includes('1.21.4') && pinText.includes('26.4.1') &&
      backupNote.includes('migration-backup.json') &&
      applyEnabled && pinnedAfter === '26.4.1' && messageAfter.includes('پشتیبان') &&
      backupPathText.endsWith('migration-backup.json') && restoredUi === '1.21.4';

    Object.assign(metrics, {
      planOk, rejectOk, noBackupOk, applyOk, undoOk, restoreOk, exportOk, uiOk,
      changes: plan0.breakingChanges.length,
      backupFile,
      ui: { changesCount, pinnedAfter, restoredUi }
    });
    metrics.ok = Object.entries(metrics).filter(([k]) => !['ok', 'changes', 'backupFile', 'ui'].includes(k)).every(([, v]) => v === true);
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/migration-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
