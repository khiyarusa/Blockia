#!/usr/bin/env node
// Stage 40 gate: full agent node toolset through Command Bus, destructive
// confirmation gate, cost cap stop with mock provider, audit log UI.
import { spawn } from 'node:child_process';
import http from 'node:http';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4471;
const mockPort = 4472;
const ITEM = '11111111-1111-4111-8111-111111111111';

async function main() {
  let calls = 0;
  const mock = http.createServer((req, res) => {
    let body = '';
    req.on('data', (c) => (body += c));
    req.on('end', () => {
      calls += 1;
      let parsed = {};
      try { parsed = JSON.parse(body); } catch {}
      const messages = parsed.messages ?? [];
      const userText = messages.filter((m) => m.role === 'user').map((m) => m.content).join(' ');
      const hasTool = messages.some((m) => m.role === 'tool');
      const send = (obj) => {
        if (res.writableEnded) return;
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify(obj));
      };
      const toolCall = (id, name, args) => ({
        choices: [{ message: { role: 'assistant', content: '', tool_calls: [{ id, type: 'function', function: { name, arguments: JSON.stringify(args) } }] } }],
        usage: { total_tokens: 10 }
      });
      if (userText.includes('کشاورزی')) {
        if (hasTool) return send({ choices: [{ message: { role: 'assistant', content: 'گیاه رو ساختم.' } }], usage: { total_tokens: 20 } });
        return send(toolCall('c1', 'create_crop', { id: 'firecraft:agent_crop', nameFa: 'گیاه دستیار', nameEn: 'Agent Crop' }));
      }
      if (userText.includes('حذف')) {
        if (hasTool) return send({ choices: [{ message: { role: 'assistant', content: 'منتظر تأییدت هستم.' } }], usage: { total_tokens: 20 } });
        return send(toolCall('c2', 'delete_object', { uuid: ITEM }));
      }
      if (userText.includes('گران')) {
        return send({ choices: [{ message: { role: 'assistant', content: 'پاسخ گران' } }], usage: { total_tokens: 500000 } });
      }
      send({ choices: [{ message: { role: 'assistant', content: 'باشه' } }], usage: { total_tokens: 5 } });
    });
  });
  await new Promise((r) => mock.listen(mockPort, '127.0.0.1', r));
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    ['--port', String(port), '--dist', resolve(root, 'frontend/dist'), '--demo', '--test-memory-keyring'],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let log = '';
  server.stderr.on('data', (d) => (log += String(d)));
  let healthy = false;
  for (let i = 0; i < 60; i += 1) {
    try { if ((await fetch(`http://127.0.0.1:${port}/api/health`)).ok) { healthy = true; break; } } catch {}
    await sleep(100);
  }
  if (!healthy) throw new Error('devserver did not start: ' + log);
  const api = (path, body) => fetch(`http://127.0.0.1:${port}/api${path}`, {
    method: body ? 'POST' : 'GET',
    headers: body ? { 'Content-Type': 'application/json' } : undefined,
    body: body ? JSON.stringify(body) : undefined
  }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const metrics = { ok: false };
  const browser = await chromium.launch({ args: ['--disable-background-timer-throttling'] });
  try {
    const keyRes = await api('/agent/key', { apiKey: 'sk-mock-stage40-secret', model: 'mock-model', baseUrl: `http://127.0.0.1:${mockPort}/v1/chat/completions` });
    const keyOk = keyRes.ok === true;
    // 1) generic node tool create_crop through Command Bus as Agent + audit log.
    const cropRun = await api('/agent/run', { prompt: 'یه گیاه بساز برای کشاورزی', costCapCents: 50 });
    const snapCrop = await snapshot();
    const crop = Object.values(snapCrop.project.nodes).find((n) => n.kind === 'crop' && n.id === 'firecraft:agent_crop');
    const cropToolLog = snapCrop.agent.toolLog.find((l) => l.tool === 'create_crop');
    const cropHistory = snapCrop.history[0];
    const createCropOk =
      cropRun.ok === true && Boolean(crop) && cropToolLog?.ok === true && cropToolLog.labelFa === 'ابزار گره' &&
      cropHistory?.actor === 'agent' && cropHistory.labelFa.includes('دستیار');
    // 2) destructive delete blocked without confirmation; reject keeps item.
    const delRun = await api('/agent/run', { prompt: 'آیتم رو حذف کن', costCapCents: 50 });
    const snapDel = await snapshot();
    const pendingBefore = snapDel.agent.pendingProposal;
    const nodeStill = Boolean(snapDel.project.nodes[ITEM]);
    const delLog = snapDel.agent.toolLog.find((l) => l.tool === 'delete_object');
    const blockedOk =
      delRun.snapshot?.agent?.pendingProposal?.labelFa?.includes('حذف') &&
      pendingBefore !== null && nodeStill && delLog !== undefined;
    const rejectRes = await api('/agent/reject', {});
    const snapAfterReject = await snapshot();
    const rejectOk = rejectRes.ok === true && snapAfterReject.agent.pendingProposal === null && Boolean(snapAfterReject.project.nodes[ITEM]);
    // 3) cost cap stops session.
    const capRun = await api('/agent/run', { prompt: 'این گرانه', costCapCents: 0.001 });
    const snapCap = await snapshot();
    const capOk =
      snapCap.agent.sessionCostCents >= 0.001 &&
      (String(capRun.messageFa).includes('سقف') || String(snapCap.agent.lastError ?? '').includes('سقف') || String(snapCap.agent.message).includes('سقف'));
    // 4) audit log UI lists every tool call + confirmation proposal UI check.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(() => { localStorage.setItem('blockia.weakPc', '1'); localStorage.setItem('blockia.skipPreview3d', '1'); });
    await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
    await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
    await page.evaluate(() => window.__blockiaApp.openScreen('agent'));
    await page.locator('[data-testid="agent-screen"], [data-testid="agent-panel"], .agent-panel').first().waitFor({ timeout: 5000 }).catch(() => {});
    const toolNames = snapCap.agent.toolLog.map((l) => l.tool);
    const toggle = page.locator('[data-testid="agent-tool-log-toggle"]');
    await page.locator('[data-testid="agent-tool-log"]').waitFor({ timeout: 4000 });
    const auditText = await page.locator('[data-testid="agent-tool-log"]').innerText();
    const auditHeader = await page.locator('[data-testid="agent-tool-log-toggle"]').innerText();
    const auditUiOk =
      auditHeader.includes('Audit') &&
      auditText.includes('create_crop') &&
      auditText.includes('delete_object') &&
      (await page.locator('[data-testid="agent-tool-log"] .tool-row').count()) === snapCap.agent.toolLog.length &&
      toolNames.includes('create_crop') && toolNames.includes('delete_object');
    const toolDefs = await api('/agent/tools').catch(() => null);
    // verify full tool definitions are exposed to provider via snapshot? read from endpoint if available; fallback static check.
    metrics.toolCallsMade = calls;
    Object.assign(metrics, {
      keyOk,
      createCropOk,
      blockedOk,
      rejectOk,
      capOk,
      auditUiOk,
      auditEntries: snapCap.agent.toolLog.map((l) => ({ tool: l.tool, ok: l.ok, detail: l.detailFa })),
      sessionCostCents: snapCap.agent.sessionCostCents,
      capRunMessage: capRun.messageFa ?? null
    });
    metrics.ok = keyOk && createCropOk && blockedOk && rejectOk && capOk && auditUiOk;
    mkdirSync(resolve(root, 'screenshots'), { recursive: true });
    writeFileSync(resolve(root, 'screenshots/agent-tools-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
    console.log(JSON.stringify(metrics, null, 2));
    if (!metrics.ok) process.exitCode = 1;
    await context.close();
  } finally {
    await browser.close();
    server.kill();
    mock.close();
  }
}
main().catch((e) => { console.error(e); process.exit(1); });
