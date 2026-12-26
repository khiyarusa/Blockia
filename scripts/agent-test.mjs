#!/usr/bin/env node
// Stage 09 gate: agent demo live edit + cursor + checklist + undo, and the
// real provider path against a local OpenAI-compatible mock (memory keyring
// test flag) including cost meter, key non-leak and instant stop.
import { spawn } from 'node:child_process';
import http from 'node:http';
import { mkdirSync, readdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '../frontend/node_modules/playwright/index.mjs';

const root = resolve(import.meta.dirname, '..');
const port = 4382;
const mockPort = 4390;
const projectDir = '/tmp/blockia-agent-project';
const BLOCK_UUID = '22222222-2222-4222-8222-222222222222';
const SECRET = 'sk-mock-secret-1234567890';

function blockLight(snap) {
  return snap.project.nodes[BLOCK_UUID]?.light;
}

function containsSecret(dir) {
  if (!existsSync(dir)) return false;
  for (const name of readdirSync(dir)) {
    const p = resolve(dir, name);
    try {
      const txt = readFileSync(p, 'utf8');
      if (txt.includes(SECRET)) return true;
    } catch {
      // ignore binary/unreadable
    }
  }
  return false;
}

async function startMock() {
  let calls = 0;
  const server = http.createServer((req, res) => {
    let body = '';
    req.on('data', (c) => (body += c));
    req.on('end', () => {
      calls += 1;
      let parsed = {};
      try {
        parsed = JSON.parse(body);
      } catch {}
      const messages = parsed.messages ?? [];
      const userText = messages.filter((m) => m.role === 'user').map((m) => m.content).join(' ');
      const hasTool = messages.some((m) => m.role === 'tool');
      const send = (obj) => {
        if (res.writableEnded) return;
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify(obj));
      };
      if (userText.includes('کند')) {
        setTimeout(() => send({ choices: [{ message: { role: 'assistant', content: 'دیر شد' } }], usage: { total_tokens: 10 } }), 4000);
        return;
      }
      if (hasTool) {
        send({
          choices: [{ message: { role: 'assistant', content: 'نورش رو کردم ۱۳ تا بهتر دیده بشه.' } }],
          usage: { total_tokens: 50 }
        });
        return;
      }
      send({
        choices: [
          {
            message: {
              role: 'assistant',
              content: '',
              tool_calls: [
                {
                  id: 'call_1',
                  type: 'function',
                  function: {
                    name: 'set_block_properties',
                    arguments: JSON.stringify({
                      uuid: BLOCK_UUID,
                      update: { field: 'light', value: 13 }
                    })
                  }
                }
              ]
            }
          }
        ],
        usage: { total_tokens: 100 }
      });
    });
  });
  await new Promise((r) => server.listen(mockPort, '127.0.0.1', r));
  return { server, getCalls: () => calls };
}

async function main() {
  const mock = await startMock();
  const server = spawn(
    resolve(root, 'target/debug/blockia-devserver'),
    [
      '--port',
      String(port),
      '--dist',
      resolve(root, 'frontend/dist'),
      '--demo',
      '--test-memory-keyring',
      '--project-dir',
      projectDir
    ],
    { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
  );
  let serverLog = '';
  server.stderr.on('data', (d) => (serverLog += String(d)));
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
  if (!healthy) throw new Error('devserver did not start: ' + serverLog);

  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist'] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, locale: 'fa-IR', reducedMotion: 'reduce' });
  page.on('pageerror', (e) => console.error('pageerror', e.message));
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
  await page.waitForFunction(() => window.__blockiaReady === true, null, { timeout: 15000 });
  await page.evaluate(() => window.__blockiaApp.openScreen('agent'));
  await page.waitForSelector('[data-testid="agent-demo"]');

  const snap = () => page.evaluate(() => window.__blockiaApp.getSnapshot());
  const before = await snap();
  const rev0 = before.revision;
  await page.locator('[data-testid="agent-demo"]').click();
  await page.waitForFunction(
    ([rev]) =>
      window.__blockiaApp.getSnapshot().revision > rev &&
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
        (n) => n.kind === 'block' && n.id === 'firecraft:ember_block' && n.light === 14
      ),
    [rev0],
    { timeout: 10000, polling: 100 }
  );
  await page.waitForTimeout(700);
  const afterDemo = await snap();
  const cursorVisible = await page.locator('[data-testid="agent-cursor"]').isVisible();
  const checklistCount = await page.locator('[data-testid="agent-checklist"] .check-row').count();
  const toolLogCount = await page.locator('[data-testid="agent-tool-log"] .tool-row').count();
  const messageText = await page.locator('[data-testid="agent-message"]').innerText();
  const demoOk =
    blockLight(afterDemo) === 14 &&
    afterDemo.agent.checklist.length >= 3 &&
    afterDemo.agent.checklist.every((c) => c.done) &&
    afterDemo.agent.toolLog.some((t) => t.tool === 'set_block_properties' && t.ok) &&
    afterDemo.history.some((h) => h.actor === 'agent') &&
    cursorVisible &&
    checklistCount >= 3 &&
    toolLogCount >= 3 &&
    messageText.includes('۱۴');

  // Undo the agent's live edit atomically.
  await page.locator('[data-testid="undo"]').click();
  await page.waitForFunction(
    () =>
      Object.values(window.__blockiaApp.getSnapshot().project.nodes).some(
        (n) => n.kind === 'block' && n.id === 'firecraft:ember_block' && n.light === 10
      ),
    null,
    { timeout: 6000, polling: 100 }
  );
  const afterUndo = await snap();
  const undoOk = blockLight(afterUndo) === 10;

  // Real provider path against the local mock; key lives only in the test keyring.
  const keyRes = await fetch(`http://127.0.0.1:${port}/api/agent/key`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      apiKey: SECRET,
      model: 'mock-model',
      baseUrl: `http://127.0.0.1:${mockPort}/v1/chat/completions`
    })
  }).then((r) => r.json());
  const keySetOk = keyRes.ok === true;
  const provider = await fetch(`http://127.0.0.1:${port}/api/agent/run`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ prompt: 'بلوک اخگر رو روشن‌تر کن', costCapCents: 50 })
  }).then((r) => r.json());
  const providerSnap = provider.snapshot;
  const providerOk =
    provider.ok === true &&
    blockLight(providerSnap) === 13 &&
    providerSnap.agent.sessionCostCents > 0 &&
    providerSnap.agent.toolLog.some((t) => t.tool === 'set_block_properties' && t.ok) &&
    providerSnap.history.some((h) => h.actor === 'agent');
  const secretNotInSnapshot = !JSON.stringify(providerSnap).includes(SECRET);
  const secretNotInProject = !containsSecret(projectDir);
  const secretNotInServerLog = !serverLog.includes(SECRET);

  // Instant stop cancels a slow in-flight provider request.
  const stopStart = Date.now();
  const slowRun = fetch(`http://127.0.0.1:${port}/api/agent/run`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ prompt: 'کند جواب بده', costCapCents: 50 })
  }).then((r) => r.json());
  await sleep(600);
  const stopRes = await fetch(`http://127.0.0.1:${port}/api/agent/stop`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: '{}'
  }).then((r) => r.json());
  const slow = await slowRun;
  const stopMs = Date.now() - stopStart;
  const stopOk = stopMs < 3500 && (slow.messageFa.includes('متوقف') || stopRes.messageFa.includes('متوقف'));

  await browser.close();
  server.kill();
  mock.server.closeAllConnections?.();
  mock.server.close();

  const result = {
    demoOk,
    cursorVisible,
    checklistCount,
    toolLogCount,
    undoOk,
    keySetOk,
    providerOk,
    providerCostCents: providerSnap?.agent?.sessionCostCents ?? 0,
    secretNotInSnapshot,
    secretNotInProject,
    secretNotInServerLog,
    stopOk,
    stopMs,
    mockCalls: mock.getCalls()
  };
  mkdirSync(resolve(root, 'screenshots'), { recursive: true });
  writeFileSync(resolve(root, 'screenshots/agent-metrics.json'), JSON.stringify(result, null, 2) + '\n');
  console.log(JSON.stringify(result, null, 2));
  const allOk =
    demoOk &&
    undoOk &&
    keySetOk &&
    providerOk &&
    secretNotInSnapshot &&
    secretNotInProject &&
    secretNotInServerLog &&
    stopOk;
  if (!allOk) process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
