#!/usr/bin/env node
// Stage 41 gate: seeded broken direct-Java mod is fixed by the bounded
// export -> Gradle build -> headless Fabric boot -> log slice -> fix
// transaction loop; bounds (iterations + spend) stop with Persian summary
// and exact log lines; success requires real boot assertions.
import { spawn } from 'node:child_process';
import http from 'node:http';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const root = resolve(import.meta.dirname, '..');
const port = 4473;
const mockPort = 4474;
const projectDir = '/tmp/blockia-agent-loop-project';
const exportDir = '/tmp/blockia-agent-loop-export';

async function main() {
  rmSync(exportDir, { recursive: true, force: true });
  rmSync(projectDir, { recursive: true, force: true });
  let providerCalls = 0;
  const mock = http.createServer((req, res) => {
    let body = '';
    req.on('data', (c) => (body += c));
    req.on('end', () => {
      providerCalls += 1;
      let parsed = {};
      try { parsed = JSON.parse(body); } catch {}
      const messages = parsed.messages ?? [];
      const userText = messages.filter((m) => m.role === 'user').map((m) => m.content).join('\n');
      const send = (obj) => {
        if (res.writableEnded) return;
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify(obj));
      };
      const toolCall = (id, name, args, tokens = 10) => ({
        choices: [{ message: { role: 'assistant', content: '', tool_calls: [{ id, type: 'function', function: { name, arguments: JSON.stringify(args) } }] } }],
        usage: { total_tokens: tokens }
      });
      if (userText.includes('BOUND-TEST')) {
        return send({ choices: [{ message: { role: 'assistant', content: 'نمی‌تونم درستش کنم.' } }], usage: { total_tokens: 10 } });
      }
      if (userText.includes('COST-TEST')) {
        return send({ choices: [{ message: { role: 'assistant', content: 'پاسخ گران برای تست سقف هزینه' } }], usage: { total_tokens: 500000 } });
      }
      const marker = 'CURRENT_JAVA_JSON:\n';
      const idx = userText.indexOf(marker);
      let nodes = [];
      if (idx >= 0) {
        const rest = userText.slice(idx + marker.length);
        const line = rest.split('\n')[0];
        try { nodes = JSON.parse(line); } catch {}
      }
      const node = nodes.find((n) => n.className === 'EmberHelper') ?? nodes[0];
      if (!node) {
        return send({ choices: [{ message: { role: 'assistant', content: 'فایل جاوا پیدا نشد.' } }], usage: { total_tokens: 10 } });
      }
      const baseSource = node.source;
      const fixed = baseSource.replace(/return "EmberHelper";?/, 'return "EmberHelper";');
      return send(toolCall('fix1', 'write_direct_java', {
        uuid: node.uuid,
        source: fixed,
        baseSource
      }));
    });
  });
  await new Promise((r) => mock.listen(mockPort, '127.0.0.1', r));
  const startServer = async (srvPort, dir) => {
    rmSync(dir, { recursive: true, force: true });
    const proc = spawn(
      resolve(root, 'target/debug/blockia-devserver'),
      ['--port', String(srvPort), '--dist', resolve(root, 'frontend/dist'), '--fix-loop-demo', '--test-memory-keyring', '--project-dir', dir],
      { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }
    );
    let slog = '';
    proc.stderr.on('data', (d) => (slog += String(d)));
    let ok = false;
    for (let i = 0; i < 60; i += 1) {
      try { if ((await fetch(`http://127.0.0.1:${srvPort}/api/health`)).ok) { ok = true; break; } } catch {}
      await sleep(100);
    }
    if (!ok) throw new Error('devserver did not start: ' + slog);
    const call = (path, body) => fetch(`http://127.0.0.1:${srvPort}/api${path}`, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined
    }).then((r) => r.json());
    await call('/agent/key', {
      apiKey: 'sk-mock-stage41-secret',
      model: 'mock-fix-loop',
      baseUrl: `http://127.0.0.1:${mockPort}/v1/chat/completions`
    });
    return { proc, call, snapshot: () => call('/snapshot') };
  };
  const api = (path, body) => fetch(`http://127.0.0.1:${port}/api${path}`, {
    method: body ? 'POST' : 'GET',
    headers: body ? { 'Content-Type': 'application/json' } : undefined,
    body: body ? JSON.stringify(body) : undefined
  }).then((r) => r.json());
  const snapshot = () => api('/snapshot');
  const metrics = { ok: false };
  try {
    // 1) Seeded broken Java file -> provider proposes diff-gated fix -> build + real boot pass.
    const s1 = await startServer(4473, projectDir);
    try {
      const keyRes = await s1.call('/agent/key', {
        apiKey: 'sk-mock-stage41-secret',
        model: 'mock-fix-loop',
        baseUrl: `http://127.0.0.1:${mockPort}/v1/chat/completions`
      });
      globalThis.__keyOk = keyRes.ok === true;
      const run = await s1.call('/agent/fix-loop', {
        prompt: 'این مود خراب رو درست کن',
        maxIterations: 3,
        maxSpendCents: 60,
        exportDir,
        timeoutSecs: 300
      });
      const snap1 = run.snapshot ?? (await s1.snapshot());
      const loop1 = snap1.agent.fixLoop;
      const customPath = resolve(exportDir, 'src/main/java/com/blockia/firecraft/custom/EmberHelper.java');
      const exportedFixed = existsSync(customPath) && readFileSync(customPath, 'utf8').includes('return "EmberHelper";');
      const auditFix = snap1.agent.toolLog.find((l) => l.tool === 'write_direct_java' && l.ok === true);
      const historyFix = (snap1.history ?? []).find((h) => h.actor === 'agent' && String(h.labelFa).includes('دستیار'));
      const boot = snap1.boot ?? {};
      mkdirSync(resolve(root, 'boot-logs'), { recursive: true });
      const loopBootLog = copyFileSyncSafe(boot.logPath, resolve(root, 'boot-logs/stage41-agent-loop.log'));
      globalThis.__fixedOk =
        run.ok === true &&
        loop1.success === true &&
        loop1.stopReason === 'success' &&
        loop1.phase === 'success' &&
        loop1.iteration >= 2 &&
        loop1.maxIterations === 3 &&
        loop1.lastLogLines.length > 0 &&
        String(loop1.summaryFa).includes('درست شد') &&
        boot.state === 'passed' &&
        boot.doneSeen === true &&
        boot.modLoaded === true &&
        boot.cleanShutdown === true &&
        exportedFixed &&
        Boolean(auditFix) &&
        Boolean(historyFix) &&
        loopBootLog;
      globalThis.__successMsg = loop1.summaryFa ?? null;
      globalThis.__successIteration = loop1.iteration;
      globalThis.__bootState = boot.state;

      // 2) Iteration bound: unfixable error stops after exactly 2 iterations with Persian summary + log lines.
      const s2 = await startServer(4475, projectDir + '-bound');
      const bounded = await s2.call('/agent/fix-loop', {
        prompt: 'BOUND-TEST',
        maxIterations: 2,
        maxSpendCents: 60,
        exportDir: exportDir + '-bound',
        timeoutSecs: 300
      });
      const loop2 = bounded.snapshot.agent.fixLoop;
      const exactLineShown = loop2.lastLogLines.some((line) => String(bounded.messageFa).includes(line.trim().slice(0, 12)));
      globalThis.__boundsOk =
        bounded.ok === false &&
        loop2.success === false &&
        loop2.stopReason === 'iterations' &&
        loop2.iteration === 2 &&
        loop2.maxIterations === 2 &&
        loop2.lastLogLines.length > 0 &&
        exactLineShown &&
        String(bounded.messageFa).includes('سقف دورها') &&
        /[\u0600-\u06FF]/.test(String(bounded.messageFa));
      globalThis.__bounds = { iteration: loop2.iteration, max: loop2.maxIterations, stopReason: loop2.stopReason };
      globalThis.__boundsMsg = bounded.messageFa ?? null;
      s2.proc.kill();

      // 3) Spend cap: expensive provider response stops the loop with Persian cost summary.
      const s3 = await startServer(4477, projectDir + '-cost');
      const capped = await s3.call('/agent/fix-loop', {
        prompt: 'COST-TEST',
        maxIterations: 3,
        maxSpendCents: 0.01,
        exportDir: exportDir + '-cost',
        timeoutSecs: 300
      });
      const loop3 = capped.snapshot.agent.fixLoop;
      globalThis.__costOk =
        capped.ok === false &&
        loop3.success === false &&
        loop3.stopReason === 'cost' &&
        loop3.spendCents >= 0.01 &&
        String(capped.messageFa).includes('سقف هزینه') &&
        /[\u0600-\u06FF]/.test(String(capped.messageFa));
      globalThis.__cost = { spend: loop3.spendCents, max: loop3.maxSpendCents, stopReason: loop3.stopReason };
      globalThis.__costMsg = capped.messageFa ?? null;
      s3.proc.kill();

      Object.assign(metrics, {
        keyOk: globalThis.__keyOk === true,
        providerCalls,
        fixedOk: globalThis.__fixedOk,
        boundsOk: globalThis.__boundsOk,
        costOk: globalThis.__costOk,
        iterationSuccess: globalThis.__successIteration,
        bounds: globalThis.__bounds,
        cost: globalThis.__cost,
        bootState: globalThis.__bootState,
        successMessage: globalThis.__successMsg,
        boundsMessage: globalThis.__boundsMsg,
        costMessage: globalThis.__costMsg
      });
      metrics.ok = metrics.keyOk && metrics.fixedOk && metrics.boundsOk && metrics.costOk;
      writeFileSync(resolve(root, 'boot-logs/stage41-agent-loop-boot.json'), JSON.stringify(metrics, null, 2) + '\n');
      mkdirSync(resolve(root, 'screenshots'), { recursive: true });
      writeFileSync(resolve(root, 'screenshots/agent-loop-metrics.json'), JSON.stringify(metrics, null, 2) + '\n');
      console.log(JSON.stringify(metrics, null, 2));
      if (!metrics.ok) process.exitCode = 1;
    } finally {
      s1.proc.kill();
    }
  } finally {
    mock.close();
  }
}

function copyFileSyncSafe(src, target) {
  try {
    if (src && existsSync(src)) {
      copyFileSync(src, target);
      return true;
    }
  } catch {}
  return false;
}

main().catch((e) => { console.error(e); process.exit(1); });
